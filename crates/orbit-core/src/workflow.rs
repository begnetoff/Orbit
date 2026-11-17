use crate::{
    actions::{self, Outcome, Params, Platform},
    config::Config,
    context::Context,
    io::Cancellation,
};
use anyhow::{Context as _, Result, ensure};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Workflow {
    pub steps: Vec<Step>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Step {
    pub action: String,
    #[serde(default)]
    pub params: Params,
    #[serde(default)]
    pub continue_on_error: bool,
    #[serde(default)]
    pub use_outputs: bool,
    #[serde(default)]
    pub only_if_files_exist: bool,
}
impl Workflow {
    pub fn validate(&self) -> Result<()> {
        ensure!(self.steps.len() <= 64, "Workflow limit: 64 steps");
        for s in &self.steps {
            ensure!(
                !s.action.starts_with("workflow:"),
                "Recursive workflows are disabled"
            );
        }
        Ok(())
    }
    pub fn execute(
        &self,
        config: &Config,
        ctx: &Context,
        cancel: &Cancellation,
        confirmed: bool,
        platform: &dyn Platform,
        mut progress: impl FnMut(usize, usize),
    ) -> Result<Outcome> {
        self.validate()?;
        let mut current = ctx.clone();
        let mut result = Outcome::default();
        for (index, step) in self.steps.iter().enumerate() {
            if cancel.check().is_err() {
                result.cancelled = true;
                result.message = format!(
                    "Cancelled before step {}; completed outputs preserved",
                    index + 1
                );
                return Ok(result);
            }
            progress(index, self.steps.len());
            if step.only_if_files_exist
                && (current.files.is_empty() || current.files.iter().any(|p| !p.exists()))
            {
                continue;
            }
            let run = if let Some(id) = step.action.strip_prefix("command:") {
                config
                    .commands
                    .get(id)
                    .context("Workflow command not found")?
                    .execute(&current, cancel, confirmed)
                    .map(Outcome::text)
            } else {
                actions::execute(
                    &step.action,
                    &current,
                    &step.params,
                    cancel,
                    confirmed,
                    platform,
                )
            };
            match run {
                Ok(out) => {
                    if step.use_outputs {
                        ensure!(
                            !out.outputs.is_empty(),
                            "Step {} produced no files",
                            index + 1
                        );
                        current.files = out.outputs.clone();
                    }
                    result.outputs.extend(out.outputs);
                    result.failures.extend(out.failures);
                    result.clipboard = out.clipboard;
                }
                Err(e) => {
                    result.failures.push(format!("Step {}: {e:#}", index + 1));
                    if !step.continue_on_error {
                        result.message = format!("Stopped at step {}", index + 1);
                        return Ok(result);
                    }
                }
            }
            if !step.continue_on_error && !result.failures.is_empty() {
                result.message = format!("Stopped at step {} after partial failure", index + 1);
                return Ok(result);
            }
        }
        progress(self.steps.len(), self.steps.len());
        result.message = format!("Workflow finished; {} failure(s)", result.failures.len());
        Ok(result)
    }
}
