#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod ui;
use anyhow::{Context as _, Result};
use clap::{Parser, Subcommand};
use orbit_core::{
    actions::{self, Params},
    config::{Config, Mode, config_path},
    context::Context,
    io::Cancellation,
};
use std::path::PathBuf;
#[derive(Parser)]
#[command(
    name = "orbit",
    version,
    about = "Native on-demand productivity toolkit"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
    #[arg(long)]
    settings: bool,
    #[arg(long)]
    profile: Option<String>,
    #[arg(long,value_parser=["radial","dock","palette","compact"])]
    mode: Option<String>,
    /// Files supplied by Explorer, shortcuts or the command line.
    #[arg(value_name = "FILE")]
    files: Vec<PathBuf>,
}
#[derive(Subcommand)]
enum Command {
    /// List implemented actions and their requirements.
    Actions,
    /// Run an action using the same dispatcher as all graphical layouts.
    Run {
        action: String,
        #[arg(long = "file")]
        files: Vec<PathBuf>,
        #[arg(long)]
        text: Option<String>,
        #[arg(long="param",value_parser=parse_param)]
        params: Vec<(String, String)>,
        #[arg(long)]
        confirm: bool,
    },
    /// Run a configured workflow (confirmation authorizes its listed steps).
    Workflow {
        name: String,
        #[arg(long = "file")]
        files: Vec<PathBuf>,
        #[arg(long)]
        confirm: bool,
    },
    /// Validate config without launching the UI.
    CheckConfig { path: Option<PathBuf> },
    /// Explicit opt-in resident RegisterHotKey helper. Ctrl+Alt+End exits it.
    Helper {
        #[arg(long, default_value_t = 6)]
        modifiers: u32,
        #[arg(long, default_value_t = 32)]
        key: u32,
    },
}
fn parse_param(s: &str) -> Result<(String, String), String> {
    s.split_once('=')
        .map(|(k, v)| (k.into(), v.into()))
        .ok_or_else(|| "Use key=value".into())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("Orbit: {e:#}");
        std::process::exit(1);
    }
}
fn run() -> Result<()> {
    let args = Cli::parse();
    let native = orbit_platform::Native::capture();
    let path = config_path();
    if let Some(command) = args.command {
        match command {
            Command::Actions => {
                for a in actions::registry() {
                    println!(
                        "{}\t{}\t{}{}",
                        a.id,
                        a.name,
                        a.description,
                        if a.confirmation {
                            " [confirmation]"
                        } else {
                            ""
                        }
                    );
                }
            }
            Command::Run {
                action,
                files,
                text,
                params,
                confirm,
            } => {
                let ctx = Context {
                    files,
                    text: text.unwrap_or_default(),
                };
                let config = if path.exists() {
                    Config::load(&path)?
                } else {
                    Config::default()
                };
                let out = actions::Engine {
                    config: &config,
                    platform: &native,
                }
                .run(
                    &action,
                    &ctx,
                    &params.into_iter().collect::<Params>(),
                    &Cancellation::default(),
                    confirm,
                    |_, _| {},
                )?;
                println!("{}", serde_json::to_string_pretty(&out)?);
                anyhow::ensure!(
                    out.failures.is_empty() && !out.cancelled,
                    "Some operations failed or were cancelled"
                );
            }
            Command::Workflow {
                name,
                files,
                confirm,
            } => {
                let c = Config::load(&path)?;
                let w = c.workflows.get(&name).context("Workflow not found")?;
                let out = w.execute(
                    &c,
                    &Context {
                        files,
                        ..Default::default()
                    },
                    &Default::default(),
                    confirm,
                    &native,
                    |_, _| {},
                )?;
                println!("{}", serde_json::to_string_pretty(&out)?);
                anyhow::ensure!(
                    out.failures.is_empty() && !out.cancelled,
                    "Workflow failed or was cancelled"
                );
            }
            Command::CheckConfig { path: other } => {
                let c = Config::load(&other.unwrap_or(path))?;
                println!("Valid schema {}; {} profiles", c.schema, c.profiles.len());
            }
            Command::Helper { modifiers, key } => orbit_platform::helper(modifiers, key)?,
        }
        return Ok(());
    }
    let (mut config, load_error) = if path.exists() {
        match Config::load(&path) {
            Ok(c) => (c, None),
            Err(e) => (
                Config::default(),
                Some(format!(
                    "Settings could not be loaded: {e:#}. Original file preserved. Save explicitly to replace it."
                )),
            ),
        }
    } else {
        (Config::default(), None)
    };
    if let Some(name) = args.profile {
        config.active = config
            .profiles
            .iter()
            .position(|p| p.name == name)
            .context("Profile not found")?;
    }
    if let Some(mode) = args.mode {
        config.profiles[config.active].mode = match mode.as_str() {
            "dock" => Mode::Dock,
            "palette" => Mode::Palette,
            "compact" => Mode::Compact,
            _ => Mode::Radial,
        };
    }
    let size = if args.settings {
        [1180., 800.]
    } else {
        [560., 630.]
    };
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_inner_size(size)
        .with_min_inner_size([500., 540.])
        .with_decorations(false)
        .with_transparent(true)
        .with_title("Orbit");
    if let Some(pos) = orbit_platform::position(size) {
        viewport = viewport.with_position(pos);
    }
    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Orbit",
        options,
        Box::new(move |cc| {
            Ok(Box::new(ui::Orbit::new(
                cc,
                config,
                path,
                Context {
                    files: args.files,
                    ..Default::default()
                },
                native,
                args.settings,
                load_error,
            )))
        }),
    )
    .map_err(|e| anyhow::anyhow!("GUI startup failed: {e}"))
}
