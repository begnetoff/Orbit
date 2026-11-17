//! All native operations are explicit, on demand, and fail visibly on unsupported hosts.
use anyhow::Result;
#[cfg(not(windows))]
use anyhow::bail;
use orbit_core::{
    actions::{Outcome, Params, Platform},
    context::Context,
};
#[cfg(windows)]
mod windows;
#[derive(Clone, Default)]
pub struct Native {
    pub target: usize,
}
impl Native {
    pub fn capture() -> Self {
        #[cfg(windows)]
        {
            Self {
                target: windows::foreground(),
            }
        }
        #[cfg(not(windows))]
        {
            Self::default()
        }
    }
}
impl Platform for Native {
    fn execute(&self, id: &str, ctx: &Context, params: &Params) -> Result<Outcome> {
        #[cfg(windows)]
        {
            windows::execute(self, id, ctx, params)
        }
        #[cfg(not(windows))]
        {
            let _ = (ctx, params);
            bail!("{id} is only available on Windows");
        }
    }
}
pub fn clipboard(text: &str) -> Result<()> {
    #[cfg(windows)]
    {
        arboard::Clipboard::new()?.set_text(text)?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = text;
        bail!("Native clipboard is Windows-only")
    }
}
pub fn read_clipboard() -> Result<String> {
    #[cfg(windows)]
    {
        Ok(arboard::Clipboard::new()?.get_text()?)
    }
    #[cfg(not(windows))]
    {
        bail!("Native clipboard is Windows-only")
    }
}
pub fn position(size: [f32; 2]) -> Option<[f32; 2]> {
    #[cfg(windows)]
    {
        windows::position(size)
    }
    #[cfg(not(windows))]
    {
        let _ = size;
        None
    }
}
pub fn reduced_motion() -> bool {
    #[cfg(windows)]
    {
        windows::reduced_motion()
    }
    #[cfg(not(windows))]
    {
        false
    }
}
pub fn helper(modifiers: u32, key: u32) -> Result<()> {
    #[cfg(windows)]
    {
        windows::helper(modifiers, key)
    }
    #[cfg(not(windows))]
    {
        let _ = (modifiers, key);
        bail!("Global hotkeys require Windows")
    }
}
/// Bounded traversal of Start Menu directories only. Explicit refresh, never polling.
pub fn applications() -> Vec<(String, std::path::PathBuf)> {
    #[cfg(windows)]
    {
        windows::applications()
    }
    #[cfg(not(windows))]
    {
        vec![]
    }
}
