use crate::{context::Context, io::Cancellation};
use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    io::Read,
    path::PathBuf,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CommandSpec {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub directory: Option<PathBuf>,
    pub env: BTreeMap<String, String>,
    pub timeout_secs: u64,
    #[serde(default)]
    pub trusted: bool,
}
impl Default for CommandSpec {
    fn default() -> Self {
        Self {
            program: PathBuf::new(),
            args: vec![],
            directory: None,
            env: BTreeMap::new(),
            timeout_secs: 30,
            trusted: false,
        }
    }
}
impl CommandSpec {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            (1..=600).contains(&self.timeout_secs),
            "Timeout must be 1–600 seconds"
        );
        ensure!(self.args.len() <= 128, "Too many command arguments");
        Ok(())
    }
    pub fn expand(&self, ctx: &Context) -> Result<Vec<String>> {
        let mut out = vec![];
        for arg in &self.args {
            if arg == "{files}" {
                out.extend(ctx.files.iter().map(|p| p.to_string_lossy().into_owned()));
                continue;
            }
            let mut value = arg.clone();
            for (key, replacement) in [
                (
                    "{file}",
                    ctx.files.first().map(|p| p.to_string_lossy().into_owned()),
                ),
                (
                    "{directory}",
                    ctx.directory().map(|p| p.to_string_lossy().into_owned()),
                ),
                (
                    "{filename}",
                    ctx.files
                        .first()
                        .and_then(|p| p.file_name())
                        .map(|p| p.to_string_lossy().into_owned()),
                ),
                (
                    "{extension}",
                    ctx.files
                        .first()
                        .and_then(|p| p.extension())
                        .map(|p| p.to_string_lossy().into_owned()),
                ),
                ("{clipboard}", Some(ctx.text.clone())),
                (
                    "{timestamp}",
                    Some(
                        std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)?
                            .as_secs()
                            .to_string(),
                    ),
                ),
            ] {
                if value.contains(key) {
                    value = value.replace(
                        key,
                        &replacement.ok_or_else(|| anyhow::anyhow!("Missing context for {key}"))?,
                    );
                }
            }
            ensure!(
                !value.contains("{files}"),
                "{{files}} must be a whole argument"
            );
            out.push(value);
        }
        Ok(out)
    }
    pub fn execute(&self, ctx: &Context, cancel: &Cancellation, confirmed: bool) -> Result<String> {
        self.validate()?;
        ensure!(
            self.trusted && confirmed,
            "Custom command requires explicit trust and confirmation. It is not sandboxed."
        );
        cancel.check()?;
        let mut cmd = Command::new(&self.program);
        cmd.args(self.expand(ctx)?)
            .envs(&self.env)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(dir) = &self.directory {
            cmd.current_dir(dir);
        }
        let mut child = cmd.spawn()?;
        // Readers continue draining after the capture limit to avoid pipe deadlocks.
        fn capture(mut r: impl Read + Send + 'static) -> thread::JoinHandle<Vec<u8>> {
            thread::spawn(move || {
                let mut out = vec![];
                let mut buf = [0; 4096];
                while let Ok(n) = r.read(&mut buf) {
                    if n == 0 {
                        break;
                    }
                    let take = n.min(65536usize.saturating_sub(out.len()));
                    out.extend_from_slice(&buf[..take]);
                }
                out
            })
        }
        let stdout = capture(child.stdout.take().unwrap());
        let stderr = capture(child.stderr.take().unwrap());
        let start = Instant::now();
        let status = loop {
            if cancel.check().is_err() || start.elapsed() > Duration::from_secs(self.timeout_secs) {
                let _ = child.kill();
                let _ = child.wait();
                bail!("Command cancelled or timed out; child applications may need manual closure");
            }
            if let Some(s) = child.try_wait()? {
                break s;
            }
            thread::sleep(Duration::from_millis(25));
        };
        // Detached descendants could retain pipes. Never block the UI/job waiting for them.
        let deadline = Instant::now() + Duration::from_millis(200);
        while !(stdout.is_finished() && stderr.is_finished()) && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(5));
        }
        ensure!(
            stdout.is_finished() && stderr.is_finished(),
            "Command exited but descendants retained output pipes"
        );
        let output = String::from_utf8_lossy(&stdout.join().unwrap_or_default()).into_owned();
        let error = String::from_utf8_lossy(&stderr.join().unwrap_or_default()).into_owned();
        ensure!(status.success(), "Command failed ({status}): {error}");
        Ok(output)
    }
}
