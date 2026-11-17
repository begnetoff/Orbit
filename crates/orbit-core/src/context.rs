use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Image,
    Text,
    Folder,
    File,
    Empty,
}
#[derive(Debug, Clone, Default)]
pub struct Context {
    pub files: Vec<PathBuf>,
    pub text: String,
}
impl Context {
    pub fn kind(&self) -> Kind {
        self.files.first().map(|p| kind(p)).unwrap_or(Kind::Empty)
    }
    pub fn directory(&self) -> Option<&Path> {
        self.files.first().and_then(|p| {
            if p.is_dir() {
                Some(p.as_path())
            } else {
                p.parent()
            }
        })
    }
    pub fn require_files(&self) -> anyhow::Result<()> {
        anyhow::ensure!(!self.files.is_empty(), "Select or drop at least one file");
        for p in &self.files {
            anyhow::ensure!(
                p.exists(),
                "Selected path no longer exists: {}",
                p.display()
            );
        }
        Ok(())
    }
}
pub fn kind(path: &Path) -> Kind {
    if path.is_dir() {
        return Kind::Folder;
    }
    match path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif" | "tif" | "tiff" | "ico" => Kind::Image,
        "txt" | "md" | "json" | "csv" | "xml" | "html" | "rs" | "toml" => Kind::Text,
        _ => Kind::File,
    }
}
