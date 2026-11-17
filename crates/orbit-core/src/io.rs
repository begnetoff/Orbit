use anyhow::{Context, Result, bail, ensure};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use tempfile::NamedTempFile;

#[derive(Clone, Default, Debug)]
pub struct Cancellation(Arc<AtomicBool>);
impl Cancellation {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
    pub fn check(&self) -> Result<()> {
        ensure!(!self.0.load(Ordering::Relaxed), "Operation cancelled");
        Ok(())
    }
}
pub fn output_path(source: &Path, suffix: &str, extension: &str) -> Result<PathBuf> {
    ensure!(
        !extension.contains(['/', '\\', ':']) && !suffix.contains(['/', '\\', ':']),
        "Invalid output name"
    );
    let stem = source
        .file_stem()
        .context("Missing filename")?
        .to_string_lossy();
    let base = source.parent().context("Missing parent")?;
    for n in 0..10000 {
        let number = if n == 0 {
            String::new()
        } else {
            format!(" ({n})")
        };
        let p = base.join(format!("{stem}{suffix}{number}.{extension}"));
        if !p.exists() && p != source {
            return Ok(p);
        }
    }
    bail!("Too many filename collisions")
}
/// Publish only complete output, never replace an existing path, even in a race.
pub fn atomic_output(
    path: &Path,
    cancel: &Cancellation,
    write: impl FnOnce(&mut File) -> Result<()>,
) -> Result<()> {
    cancel.check()?;
    let mut temp = NamedTempFile::new_in(path.parent().context("Missing output directory")?)?;
    write(temp.as_file_mut())?;
    temp.as_file_mut().flush()?;
    temp.as_file().sync_all()?;
    cancel.check()?;
    temp.persist_noclobber(path)
        .map_err(|e| anyhow::anyhow!("Cannot publish output: {}", e.error))?;
    Ok(())
}
pub fn copy(source: &Path, destination: &Path, cancel: &Cancellation) -> Result<()> {
    ensure!(source.is_file(), "Only regular files can be copied");
    atomic_output(destination, cancel, |out| {
        let mut input = File::open(source)?;
        let mut buf = [0u8; 64 * 1024];
        loop {
            cancel.check()?;
            let n = input.read(&mut buf)?;
            if n == 0 {
                break;
            }
            out.write_all(&buf[..n])?;
        }
        Ok(())
    })
}
pub fn read_text(path: &Path) -> Result<String> {
    ensure!(
        fs::metadata(path)?.len() <= 16 * 1024 * 1024,
        "Text input exceeds 16 MiB limit"
    );
    Ok(fs::read_to_string(path).context("Expected UTF-8 text")?)
}
