use crate::{context::Kind, geometry::Radial, scripts::CommandSpec, workflow::Workflow};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::{Path, PathBuf},
};
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Radial,
    Dock,
    Palette,
    Compact,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Sector {
    pub label: String,
    pub icon: String,
    pub tooltip: String,
    pub action: String,
    #[serde(default)]
    pub params: BTreeMap<String, String>,
    #[serde(default)]
    pub color: Option<[u8; 3]>,
    #[serde(default)]
    pub condition: Option<Kind>,
}
impl Sector {
    pub fn new(label: &str, icon: &str, action: &str) -> Self {
        Self {
            label: label.into(),
            icon: icon.into(),
            tooltip: label.into(),
            action: action.into(),
            params: BTreeMap::new(),
            color: None,
            condition: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub name: String,
    pub mode: Mode,
    pub sectors: Vec<Sector>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config {
    pub schema: u32,
    pub active: usize,
    pub profiles: Vec<Profile>,
    pub radial: Radial,
    pub theme: String,
    pub reduced_motion: bool,
    pub animation_ms: u32,
    pub hover_ms: u32,
    pub ui_scale: f32,
    pub opacity: f32,
    pub dock_vertical: bool,
    pub dock_size: f32,
    pub history: bool,
    pub recent: Vec<String>,
    pub favorites: Vec<String>,
    pub commands: BTreeMap<String, CommandSpec>,
    pub workflows: BTreeMap<String, Workflow>,
    pub menus: BTreeMap<String, Vec<Sector>>,
}
impl Default for Config {
    fn default() -> Self {
        let general = vec![
            Sector::new("Explorer", "F", "launch.explorer"),
            Sector::new("Terminal", ">_", "launch.terminal"),
            Sector::new("Settings", "S", "system.settings"),
            Sector::new("New UUID", "#", "text.uuid"),
            Sector::new("Copy paths", "P", "file.paths"),
            Sector::new("Customize", "+", "orbit.settings"),
        ];
        let file = vec![
            Sector::new("Open", "O", "file.open"),
            Sector::new("Duplicate", "D", "file.duplicate"),
            Sector::new("SHA-256", "#", "file.sha256"),
            Sector::new("ZIP", "Z", "file.zip"),
            Sector::new("To PNG", "P", "image.png"),
            Sector::new("To WebP", "W", "image.webp"),
        ];
        let dev = vec![
            Sector::new("Terminal", ">_", "launch.terminal"),
            Sector::new("VS Code", "C", "launch.code"),
            Sector::new("Format JSON", "{}", "text.json"),
            Sector::new("Validate JSON", "?", "text.validate-json"),
            Sector::new("UUID", "#", "text.uuid"),
            Sector::new("Hash", "#", "file.sha256"),
        ];
        Self {
            schema: 1,
            active: 0,
            profiles: vec![
                Profile {
                    name: "General".into(),
                    mode: Mode::Radial,
                    sectors: general.clone(),
                },
                Profile {
                    name: "File Tools".into(),
                    mode: Mode::Radial,
                    sectors: file.clone(),
                },
                Profile {
                    name: "Developer".into(),
                    mode: Mode::Palette,
                    sectors: dev,
                },
                Profile {
                    name: "Launcher".into(),
                    mode: Mode::Dock,
                    sectors: general,
                },
                Profile {
                    name: "Creative".into(),
                    mode: Mode::Radial,
                    sectors: file,
                },
                Profile {
                    name: "Custom".into(),
                    mode: Mode::Compact,
                    sectors: vec![Sector::new("Customize", "+", "orbit.settings")],
                },
            ],
            radial: Radial::default(),
            theme: "Orbit Dark".into(),
            reduced_motion: false,
            animation_ms: 150,
            hover_ms: 120,
            ui_scale: 1.,
            opacity: 0.98,
            dock_vertical: false,
            dock_size: 58.,
            history: false,
            recent: vec![],
            favorites: vec![],
            commands: BTreeMap::new(),
            workflows: BTreeMap::new(),
            menus: BTreeMap::new(),
        }
    }
}
impl Config {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.schema == 1,
            "Unsupported configuration version {}",
            self.schema
        );
        ensure!(
            !self.profiles.is_empty() && self.profiles.len() <= 64,
            "Expected 1–64 profiles"
        );
        ensure!(self.active < self.profiles.len(), "Invalid active profile");
        ensure!(self.radial.validate(), "Invalid radial geometry");
        ensure!(
            (0.75..=2.).contains(&self.ui_scale) && (0.3..=1.).contains(&self.opacity),
            "Invalid appearance values"
        );
        ensure!(
            (32. ..=100.).contains(&self.dock_size)
                && self.animation_ms <= 1000
                && self.hover_ms <= 1000,
            "Invalid animation/dock values"
        );
        ensure!(
            self.recent.len() <= 32
                && self.commands.len() <= 128
                && self.workflows.len() <= 128
                && self.menus.len() <= 128,
            "Configuration limits exceeded"
        );
        let mut names = HashSet::new();
        for p in &self.profiles {
            ensure!(
                !p.name.trim().is_empty() && names.insert(&p.name),
                "Profile names must be unique and nonempty"
            );
            Self::validate_sectors(&p.sectors)?;
        }
        for sectors in self.menus.values() {
            Self::validate_sectors(sectors)?;
        }
        for w in self.workflows.values() {
            w.validate()?;
        }
        for c in self.commands.values() {
            c.validate()?;
        }
        Ok(())
    }
    fn validate_sectors(sectors: &[Sector]) -> Result<()> {
        ensure!(
            !sectors.is_empty() && sectors.len() <= 12,
            "Menus must have 1–12 sectors; use submenus for larger collections"
        );
        for s in sectors {
            ensure!(
                !s.label.trim().is_empty() && s.label.len() <= 100 && s.action.len() <= 128,
                "Invalid sector"
            );
        }
        Ok(())
    }
    pub fn switch(&mut self, index: usize) -> Result<()> {
        ensure!(index < self.profiles.len(), "Unknown profile");
        self.active = index;
        Ok(())
    }
    pub fn remember(&mut self, id: &str) {
        if self.history {
            self.recent.retain(|r| r != id);
            self.recent.insert(0, id.into());
            self.recent.truncate(32);
        }
    }
    pub fn import(path: &Path) -> Result<Self> {
        let mut c = Self::load(path)?;
        for v in c.commands.values_mut() {
            v.trusted = false;
        }
        Ok(c)
    }
    pub fn load(path: &Path) -> Result<Self> {
        let bytes = crate::io::read_text(path)?;
        let mut value: serde_json::Value = serde_json::from_str(&bytes)?;
        ensure!(
            value.get("schema").and_then(|v| v.as_u64()).is_some(),
            "Missing or invalid configuration schema"
        );
        if value.get("schema").and_then(|v| v.as_u64()) == Some(0) {
            let backup = path.with_extension("v0.backup.json");
            if !backup.exists() {
                crate::io::copy(path, &backup, &Default::default())?;
            }
            value["schema"] = 1.into();
        }
        let c: Self = serde_json::from_value(value)?;
        c.validate()?;
        Ok(c)
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        self.validate()?;
        fs::create_dir_all(path.parent().context("Missing settings directory")?)?;
        let mut temp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
        use std::io::Write;
        temp.write_all(&serde_json::to_vec_pretty(self)?)?;
        temp.as_file().sync_all()?;
        // Keep last good settings; do not discard them during updates.
        if path.exists() {
            fs::copy(path, path.with_extension("backup.json"))?;
        }
        temp.persist(path).map_err(|e| e.error)?;
        Ok(())
    }
}
pub fn config_path() -> PathBuf {
    if let Some(p) = std::env::var_os("ORBIT_CONFIG") {
        return p.into();
    }
    if let Some(p) = std::env::var_os("APPDATA") {
        return PathBuf::from(p).join("Orbit/settings.json");
    }
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".config")
        })
        .join("orbit/settings.json")
}
#[derive(Default)]
pub struct History {
    undo: Vec<Config>,
    redo: Vec<Config>,
}
impl History {
    pub fn record(&mut self, c: &Config) {
        self.undo.push(c.clone());
        if self.undo.len() > 64 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }
    pub fn undo(&mut self, c: &mut Config) {
        if let Some(old) = self.undo.pop() {
            self.redo.push(c.clone());
            *c = old;
        }
    }
    pub fn redo(&mut self, c: &mut Config) {
        if let Some(new) = self.redo.pop() {
            self.undo.push(c.clone());
            *c = new;
        }
    }
}
