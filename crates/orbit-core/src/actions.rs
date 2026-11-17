use crate::{
    context::Context,
    io::{self, Cancellation},
};
use anyhow::{Context as _, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
};
pub type Params = BTreeMap<String, String>;
#[derive(Debug, Clone)]
pub struct Action {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub files: bool,
    pub confirmation: bool,
}
macro_rules! action {
    ($id:literal,$name:literal,$category:literal,$desc:literal,$files:literal,$confirm:literal) => {
        Action {
            id: $id,
            name: $name,
            category: $category,
            description: $desc,
            files: $files,
            confirmation: $confirm,
        }
    };
}
pub fn registry() -> Vec<Action> {
    vec![
        action!(
            "orbit.settings",
            "Customize Orbit",
            "Orbit",
            "Open the visual editor",
            false,
            false
        ),
        action!(
            "file.open",
            "Open selected files",
            "Files",
            "Open with the default application",
            true,
            false
        ),
        action!(
            "file.reveal",
            "Reveal in Explorer",
            "Files",
            "Open the containing folder",
            true,
            false
        ),
        action!(
            "file.paths",
            "Copy file paths",
            "Files",
            "Unicode paths, one per line",
            true,
            false
        ),
        action!(
            "file.names",
            "Copy filenames",
            "Files",
            "Selected filenames",
            true,
            false
        ),
        action!(
            "file.directory",
            "Copy directory",
            "Files",
            "Parent directory path",
            true,
            false
        ),
        action!(
            "file.duplicate",
            "Duplicate files",
            "Files",
            "Safe new copies beside originals",
            true,
            false
        ),
        action!(
            "file.copy",
            "Copy to folder",
            "Files",
            "Parameter: destination (existing folder)",
            true,
            false
        ),
        action!(
            "file.rename",
            "Rename file",
            "Files",
            "Parameter: name (one selected file); no overwrite",
            true,
            true
        ),
        action!(
            "file.create",
            "Create empty file",
            "Files",
            "Parameter: destination; never replaces existing files",
            false,
            false
        ),
        action!(
            "file.mkdir",
            "Create folder",
            "Files",
            "Parameter: destination",
            false,
            false
        ),
        action!(
            "file.trash",
            "Recycle files",
            "Files",
            "Send files to Windows Recycle Bin",
            true,
            true
        ),
        action!(
            "file.delete",
            "Permanently delete",
            "Files",
            "Permanently delete regular files; confirmation required",
            true,
            true
        ),
        action!(
            "file.sha256",
            "SHA-256 hash",
            "Files",
            "Stream selected files in bounded memory",
            true,
            false
        ),
        action!(
            "file.metadata",
            "File metadata",
            "Files",
            "File size, type and modification time",
            true,
            false
        ),
        action!(
            "file.zip",
            "Compress to ZIP",
            "Files",
            "Archive selected regular files",
            true,
            false
        ),
        action!(
            "file.unzip",
            "Extract ZIP",
            "Files",
            "Safe extraction to a new unique directory",
            true,
            false
        ),
        action!(
            "image.png",
            "Convert to PNG",
            "Images",
            "Lossless PNG, preserve original",
            true,
            false
        ),
        action!(
            "image.jpeg",
            "Convert to JPEG",
            "Images",
            "Parameter: quality (1–100)",
            true,
            false
        ),
        action!(
            "image.webp",
            "Convert to WebP",
            "Images",
            "Lossless WebP",
            true,
            false
        ),
        action!(
            "image.bmp",
            "Convert to BMP",
            "Images",
            "Uncompressed BMP",
            true,
            false
        ),
        action!(
            "image.resize",
            "Resize image",
            "Images",
            "Parameters: width, height; fit aspect ratio",
            true,
            false
        ),
        action!(
            "image.gray",
            "Grayscale",
            "Images",
            "Write a grayscale PNG copy",
            true,
            false
        ),
        action!(
            "image.rotate",
            "Rotate 90 degrees",
            "Images",
            "Write a rotated PNG copy",
            true,
            false
        ),
        action!(
            "image.flip",
            "Flip horizontally",
            "Images",
            "Write a mirrored PNG copy",
            true,
            false
        ),
        action!(
            "text.json",
            "Format JSON",
            "Text",
            "UTF-8 selected file or supplied text",
            false,
            false
        ),
        action!(
            "text.validate-json",
            "Validate JSON",
            "Text",
            "Validate without changing input",
            false,
            false
        ),
        action!(
            "text.markdown-html",
            "Markdown to HTML",
            "Text",
            "Render Markdown; no browser or script execution",
            false,
            false
        ),
        action!(
            "text.upper",
            "Uppercase",
            "Text",
            "Unicode uppercase",
            false,
            false
        ),
        action!(
            "text.lower",
            "Lowercase",
            "Text",
            "Unicode lowercase",
            false,
            false
        ),
        action!(
            "text.trim",
            "Trim whitespace",
            "Text",
            "Trim leading and trailing whitespace",
            false,
            false
        ),
        action!(
            "text.lines",
            "Normalize line endings",
            "Text",
            "Normalize CRLF/CR to LF",
            false,
            false
        ),
        action!(
            "text.base64",
            "Base64 encode",
            "Text",
            "Encode UTF-8 text",
            false,
            false
        ),
        action!(
            "text.unbase64",
            "Base64 decode",
            "Text",
            "Decode to valid UTF-8",
            false,
            false
        ),
        action!(
            "text.csv-json",
            "CSV to JSON",
            "Text",
            "First row supplies object keys",
            false,
            false
        ),
        action!(
            "text.json-csv",
            "JSON to CSV",
            "Text",
            "Array of flat JSON objects",
            false,
            false
        ),
        action!(
            "text.uuid",
            "Generate UUID",
            "Text",
            "Random UUID v4",
            false,
            false
        ),
        action!(
            "text.password",
            "Generate password",
            "Text",
            "24 characters from the operating-system CSPRNG",
            false,
            false
        ),
        action!(
            "launch.explorer",
            "File Explorer",
            "Launch",
            "Open selected folder or home",
            false,
            false
        ),
        action!(
            "launch.terminal",
            "Terminal here",
            "Launch",
            "Open PowerShell in the selected folder",
            false,
            false
        ),
        action!(
            "launch.code",
            "VS Code here",
            "Launch",
            "Requires code.exe on PATH",
            false,
            false
        ),
        action!(
            "launch.url",
            "Open website",
            "Launch",
            "Parameter: url (https:// or http://)",
            false,
            false
        ),
        action!(
            "launch.app",
            "Launch executable",
            "Launch",
            "Parameter: program (full executable path)",
            false,
            false
        ),
        action!(
            "system.settings",
            "Windows Settings",
            "System",
            "Open Settings",
            false,
            false
        ),
        action!(
            "system.display",
            "Display settings",
            "System",
            "Open display settings",
            false,
            false
        ),
        action!(
            "system.sound",
            "Sound settings",
            "System",
            "Open sound settings",
            false,
            false
        ),
        action!(
            "system.network",
            "Network settings",
            "System",
            "Open network settings",
            false,
            false
        ),
        action!(
            "system.bluetooth",
            "Bluetooth settings",
            "System",
            "Open Bluetooth settings",
            false,
            false
        ),
        action!(
            "system.update",
            "Windows Update",
            "System",
            "Open update settings",
            false,
            false
        ),
        action!(
            "system.taskmgr",
            "Task Manager",
            "System",
            "Open Task Manager",
            false,
            false
        ),
        action!(
            "system.lock",
            "Lock workstation",
            "System",
            "Lock the current Windows session",
            false,
            true
        ),
        action!(
            "window.minimize",
            "Minimize previous window",
            "Windows",
            "Target captured at invocation, never the Orbit window",
            false,
            false
        ),
        action!(
            "window.maximize",
            "Maximize previous window",
            "Windows",
            "Target captured at invocation",
            false,
            false
        ),
        action!(
            "window.restore",
            "Restore previous window",
            "Windows",
            "Target captured at invocation",
            false,
            false
        ),
        action!(
            "window.center",
            "Center previous window",
            "Windows",
            "Center in current monitor work area",
            false,
            false
        ),
        action!(
            "window.topmost",
            "Toggle always on top",
            "Windows",
            "Target captured at invocation",
            false,
            false
        ),
        action!(
            "window.close",
            "Close previous window",
            "Windows",
            "Request normal window close",
            false,
            true
        ),
    ]
}
pub fn find(id: &str) -> Option<Action> {
    registry().into_iter().find(|a| a.id == id)
}
pub trait Platform: Send + Sync {
    fn execute(&self, id: &str, ctx: &Context, params: &Params) -> Result<Outcome>;
}
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Outcome {
    pub message: String,
    pub outputs: Vec<PathBuf>,
    pub clipboard: Option<String>,
    pub failures: Vec<String>,
    #[serde(default)]
    pub cancelled: bool,
}
impl Outcome {
    pub fn text(s: impl Into<String>) -> Self {
        Self {
            message: "Text ready".into(),
            clipboard: Some(s.into()),
            ..Self::default()
        }
    }
}
/// One entry point for built-ins, trusted commands and configured workflows.
pub struct Engine<'a> {
    pub config: &'a crate::config::Config,
    pub platform: &'a dyn Platform,
}
impl Engine<'_> {
    pub fn run(
        &self,
        id: &str,
        ctx: &Context,
        params: &Params,
        cancel: &Cancellation,
        confirmed: bool,
        progress: impl FnMut(usize, usize),
    ) -> Result<Outcome> {
        if let Some(name) = id.strip_prefix("command:") {
            return self
                .config
                .commands
                .get(name)
                .context("Command not found")?
                .execute(ctx, cancel, confirmed)
                .map(Outcome::text);
        }
        if let Some(name) = id.strip_prefix("workflow:") {
            return self
                .config
                .workflows
                .get(name)
                .context("Workflow not found")?
                .execute(self.config, ctx, cancel, confirmed, self.platform, progress);
        }
        execute(id, ctx, params, cancel, confirmed, self.platform)
    }
}
pub fn execute(
    id: &str,
    ctx: &Context,
    params: &Params,
    cancel: &Cancellation,
    confirmed: bool,
    platform: &dyn Platform,
) -> Result<Outcome> {
    cancel.check()?;
    let action = find(id).context("Unknown action")?;
    ensure!(
        !action.confirmation || confirmed,
        "Explicit confirmation required for {}",
        action.name
    );
    if action.files {
        ctx.require_files()?;
    }
    match id {
        "file.paths" => Ok(Outcome::text(
            ctx.files
                .iter()
                .map(|p| p.to_string_lossy())
                .collect::<Vec<_>>()
                .join("\n"),
        )),
        "file.names" => Ok(Outcome::text(
            ctx.files
                .iter()
                .filter_map(|p| p.file_name())
                .map(|p| p.to_string_lossy())
                .collect::<Vec<_>>()
                .join("\n"),
        )),
        "file.directory" => Ok(Outcome::text(
            ctx.directory().context("No directory")?.to_string_lossy(),
        )),
        "file.create" => {
            let p = PathBuf::from(required(params, "destination")?);
            io::atomic_output(&p, cancel, |_| Ok(()))?;
            Ok(Outcome {
                message: "File created".into(),
                outputs: vec![p],
                ..Default::default()
            })
        }
        "file.mkdir" => {
            let p = PathBuf::from(required(params, "destination")?);
            fs::create_dir(&p)?;
            Ok(Outcome {
                message: "Folder created".into(),
                outputs: vec![p],
                ..Default::default()
            })
        }
        "file.rename" => {
            ensure!(ctx.files.len() == 1, "Rename requires exactly one file");
            let name = required(params, "name")?;
            ensure!(
                !name.is_empty() && !name.contains(['/', '\\', ':']) && name != "." && name != "..",
                "Invalid filename"
            );
            let source = &ctx.files[0];
            ensure!(source.is_file(), "Rename supports regular files");
            let dest = source.with_file_name(name);
            // Hard-link then unlink is exclusive on Windows/Unix; never replace a collision.
            fs::hard_link(source, &dest)?;
            if let Err(e) = fs::remove_file(source) {
                let _ = fs::remove_file(&dest);
                return Err(e.into());
            }
            Ok(Outcome {
                message: "Renamed".into(),
                outputs: vec![dest],
                ..Default::default()
            })
        }
        "file.zip" => zip_files(ctx, cancel),
        id if id.starts_with("file.")
            && !["file.open", "file.reveal", "file.trash"].contains(&id) =>
        {
            batch(ctx, cancel, |p| file_operation(id, p, params, cancel))
        }
        id if id.starts_with("image.") => {
            batch(ctx, cancel, |p| image_operation(id, p, params, cancel))
        }
        id if id.starts_with("text.") => {
            if ctx.files.is_empty() {
                return Ok(Outcome::text(transform(id, &ctx.text)?));
            }
            batch(ctx, cancel, |p| {
                let text = io::read_text(p)?;
                let result = transform(id, &text)?;
                if id == "text.validate-json" {
                    return Ok((None, result));
                }
                let ext = match id {
                    "text.json" | "text.csv-json" => "json",
                    "text.json-csv" => "csv",
                    "text.markdown-html" => "html",
                    _ => "txt",
                };
                let out = io::output_path(p, "-orbit", ext)?;
                io::atomic_output(&out, cancel, |f| {
                    f.write_all(result.as_bytes())?;
                    Ok(())
                })?;
                Ok((Some(out), String::new()))
            })
        }
        _ => platform.execute(id, ctx, params),
    }
}
pub fn required<'a>(p: &'a Params, key: &str) -> Result<&'a str> {
    p.get(key)
        .map(String::as_str)
        .filter(|s| !s.trim().is_empty())
        .with_context(|| format!("Missing parameter: {key}"))
}
fn batch(
    ctx: &Context,
    cancel: &Cancellation,
    mut op: impl FnMut(&Path) -> Result<(Option<PathBuf>, String)>,
) -> Result<Outcome> {
    let mut result = Outcome::default();
    let mut messages = vec![];
    let mut ok = 0;
    for path in &ctx.files {
        if cancel.check().is_err() {
            result.cancelled = true;
            break;
        }
        match op(path) {
            Ok((out, msg)) => {
                ok += 1;
                if let Some(p) = out {
                    result.outputs.push(p);
                }
                if !msg.is_empty() {
                    messages.push(msg);
                }
            }
            Err(e) => result.failures.push(format!("{}: {e:#}", path.display())),
        }
    }
    result.message = format!("{ok} succeeded, {} failed", result.failures.len());
    if result.cancelled {
        result
            .message
            .push_str("; cancelled, completed outputs preserved");
    }
    if !messages.is_empty() {
        result.clipboard = Some(messages.join("\n"));
    }
    Ok(result)
}
fn file_operation(
    id: &str,
    path: &Path,
    params: &Params,
    cancel: &Cancellation,
) -> Result<(Option<PathBuf>, String)> {
    ensure!(path.is_file(), "Expected a regular file");
    match id {
        "file.duplicate" | "file.copy" => {
            let out = if id == "file.copy" {
                let dir = PathBuf::from(required(params, "destination")?);
                ensure!(dir.is_dir(), "Destination must be an existing directory");
                dir.join(path.file_name().context("No filename")?)
            } else {
                io::output_path(
                    path,
                    "-copy",
                    path.extension().and_then(|s| s.to_str()).unwrap_or("bin"),
                )?
            };
            io::copy(path, &out, cancel)?;
            Ok((Some(out), String::new()))
        }
        "file.delete" => {
            fs::remove_file(path)?;
            Ok((None, "Deleted".into()))
        }
        "file.sha256" => {
            use sha2::{Digest, Sha256};
            let mut hash = Sha256::new();
            let mut file = File::open(path)?;
            let mut buf = [0; 65536];
            loop {
                cancel.check()?;
                let n = file.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                hash.update(&buf[..n]);
            }
            Ok((None, format!("{:x}", hash.finalize())))
        }
        "file.metadata" => {
            let m = fs::metadata(path)?;
            Ok((
                None,
                format!("{} bytes; modified {:?}", m.len(), m.modified()?),
            ))
        }
        "file.unzip" => {
            let mut archive = zip::ZipArchive::new(File::open(path)?)?;
            ensure!(archive.len() <= 4096, "Archive has too many entries");
            let dir = tempfile::Builder::new()
                .prefix("orbit-extracted-")
                .tempdir_in(path.parent().unwrap())?;
            let mut total = 0u64;
            for i in 0..archive.len() {
                cancel.check()?;
                let mut entry = archive.by_index(i)?;
                let rel = entry
                    .enclosed_name()
                    .context("Archive contains unsafe path")?;
                ensure!(
                    !rel.components()
                        .any(|c| c.as_os_str().to_string_lossy().contains(['\\', ':'])),
                    "Unsafe archive path"
                );
                ensure!(
                    entry
                        .unix_mode()
                        .map(|m| m & 0o170000 != 0o120000)
                        .unwrap_or(true),
                    "Archive symlinks are forbidden"
                );
                total = total
                    .checked_add(entry.size())
                    .context("Archive size overflow")?;
                ensure!(
                    total <= 1024 * 1024 * 1024,
                    "Expanded archive exceeds 1 GiB"
                );
                let dest = dir.path().join(rel);
                if entry.is_dir() {
                    fs::create_dir_all(dest)?;
                } else {
                    fs::create_dir_all(dest.parent().unwrap())?;
                    io::atomic_output(&dest, cancel, |f| {
                        let mut buf = [0; 65536];
                        let mut bytes = 0u64;
                        loop {
                            cancel.check()?;
                            let n = entry.read(&mut buf)?;
                            if n == 0 {
                                break;
                            }
                            bytes += n as u64;
                            ensure!(bytes <= 1024 * 1024 * 1024, "Entry exceeds expansion limit");
                            f.write_all(&buf[..n])?;
                        }
                        Ok(())
                    })?;
                }
            }
            Ok((Some(dir.keep()), String::new()))
        }
        _ => bail!("Unsupported file operation"),
    }
}
fn zip_files(ctx: &Context, cancel: &Cancellation) -> Result<Outcome> {
    let out = io::output_path(&ctx.files[0], "-archive", "zip")?;
    io::atomic_output(&out, cancel, |f| {
        let mut zip = zip::ZipWriter::new(f);
        let mut names = std::collections::HashSet::new();
        for p in &ctx.files {
            ensure!(p.is_file(), "ZIP input must be regular files");
            let name = p.file_name().context("No filename")?.to_string_lossy();
            ensure!(
                names.insert(name.to_string()),
                "Duplicate filenames in archive"
            );
            zip.start_file(name, zip::write::SimpleFileOptions::default())?;
            let mut input = File::open(p)?;
            let mut buf = [0; 65536];
            loop {
                cancel.check()?;
                let n = input.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                zip.write_all(&buf[..n])?;
            }
        }
        zip.finish()?;
        Ok(())
    })?;
    Ok(Outcome {
        message: "Archive created".into(),
        outputs: vec![out],
        ..Default::default()
    })
}
fn image_operation(
    id: &str,
    path: &Path,
    params: &Params,
    cancel: &Cancellation,
) -> Result<(Option<PathBuf>, String)> {
    use image::{ImageFormat, ImageReader};
    let mut reader = ImageReader::open(path)?.with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(256 * 1024 * 1024);
    limits.max_image_width = Some(16384);
    limits.max_image_height = Some(16384);
    reader.limits(limits);
    let mut img = reader.decode()?;
    cancel.check()?;
    let (ext, format) = match id {
        "image.jpeg" => ("jpg", ImageFormat::Jpeg),
        "image.webp" => ("webp", ImageFormat::WebP),
        "image.bmp" => ("bmp", ImageFormat::Bmp),
        _ => ("png", ImageFormat::Png),
    };
    match id {
        "image.resize" => {
            let w: u32 = required(params, "width")?.parse()?;
            let h: u32 = required(params, "height")?.parse()?;
            ensure!(
                w > 0 && h > 0 && w <= 8192 && h <= 8192,
                "Dimensions must be 1–8192"
            );
            img = img.resize(w, h, image::imageops::FilterType::Lanczos3);
        }
        "image.gray" => img = img.grayscale(),
        "image.rotate" => img = img.rotate90(),
        "image.flip" => img = img.fliph(),
        _ => {}
    }
    let out = io::output_path(path, "-orbit", ext)?;
    io::atomic_output(&out, cancel, |f| {
        if format == ImageFormat::Jpeg {
            let quality: u8 = params
                .get("quality")
                .map(|s| s.parse())
                .transpose()?
                .unwrap_or(90);
            ensure!((1..=100).contains(&quality), "Quality must be 1–100");
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut *f, quality)
                .encode_image(&img.to_rgb8())?;
        } else {
            img.write_to(&mut *f, format)?;
        }
        use std::io::{Seek, SeekFrom};
        f.seek(SeekFrom::Start(0))?;
        // Validate encoded dimensions before publishing. Full re-decoding can be expensive.
        let dims =
            ImageReader::with_format(std::io::BufReader::new(f), format).into_dimensions()?;
        ensure!(
            dims == (img.width(), img.height()),
            "Output validation failed"
        );
        Ok(())
    })?;
    Ok((Some(out), String::new()))
}
pub fn transform(id: &str, text: &str) -> Result<String> {
    use base64::Engine;
    Ok(match id {
        "text.uuid" => uuid::Uuid::new_v4().to_string(),
        "text.password" => {
            use rand::{TryRngCore, rngs::OsRng};
            let chars = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789!@#$%+-_";
            let mut out = String::new();
            while out.len() < 24 {
                let b = OsRng
                    .try_next_u32()
                    .map_err(|e| anyhow::anyhow!("OS random source: {e}"))?;
                let bound = u32::MAX - (u32::MAX % chars.len() as u32);
                if b < bound {
                    out.push(chars[(b % chars.len() as u32) as usize] as char);
                }
            }
            out
        }
        "text.json" => {
            serde_json::to_string_pretty(&serde_json::from_str::<serde_json::Value>(text)?)?
        }
        "text.validate-json" => {
            serde_json::from_str::<serde_json::Value>(text)?;
            "Valid JSON".into()
        }
        "text.upper" => text.to_uppercase(),
        "text.lower" => text.to_lowercase(),
        "text.trim" => text.trim().into(),
        "text.lines" => text.replace("\r\n", "\n").replace('\r', "\n"),
        "text.base64" => base64::engine::general_purpose::STANDARD.encode(text),
        "text.unbase64" => {
            String::from_utf8(base64::engine::general_purpose::STANDARD.decode(text.trim())?)?
        }
        "text.markdown-html" => {
            let mut out = String::new();
            pulldown_cmark::html::push_html(&mut out, pulldown_cmark::Parser::new(text));
            out
        }
        "text.csv-json" => {
            let mut r = csv::Reader::from_reader(text.as_bytes());
            let headers = r.headers()?.clone();
            ensure!(
                headers
                    .iter()
                    .collect::<std::collections::HashSet<_>>()
                    .len()
                    == headers.len(),
                "Duplicate CSV headers"
            );
            let rows = r
                .records()
                .map(|row| {
                    Ok(headers
                        .iter()
                        .zip(row?.iter())
                        .map(|(k, v)| (k.to_string(), serde_json::Value::String(v.into())))
                        .collect::<serde_json::Map<_, _>>())
                })
                .collect::<Result<Vec<_>>>()?;
            serde_json::to_string_pretty(&rows)?
        }
        "text.json-csv" => {
            let rows: Vec<BTreeMap<String, serde_json::Value>> = serde_json::from_str(text)?;
            let keys: std::collections::BTreeSet<_> =
                rows.iter().flat_map(|r| r.keys().cloned()).collect();
            let mut w = csv::Writer::from_writer(vec![]);
            w.write_record(&keys)?;
            for row in rows {
                let mut values = vec![];
                for k in &keys {
                    let v = row.get(k).unwrap_or(&serde_json::Value::Null);
                    ensure!(!v.is_array() && !v.is_object(), "CSV expects flat objects");
                    values.push(v.as_str().map(String::from).unwrap_or_else(|| {
                        if v.is_null() {
                            String::new()
                        } else {
                            v.to_string()
                        }
                    }));
                }
                w.write_record(values)?;
            }
            String::from_utf8(w.into_inner()?)?
        }
        _ => bail!("Unsupported text transformation"),
    })
}
pub fn fuzzy_score(query: &str, label: &str) -> Option<i32> {
    let q = query.to_lowercase();
    let name = label.to_lowercase();
    let mut chars = name.chars();
    let mut score = 0;
    for wanted in q.chars() {
        let mut skipped = 0;
        loop {
            match chars.next() {
                Some(c) if c == wanted => {
                    score += 10 - skipped.min(9);
                    break;
                }
                Some(_) => skipped += 1,
                None => return None,
            }
        }
    }
    Some(score + if name.starts_with(&q) { 20 } else { 0 })
}

#[cfg(test)]
mod batch_tests {
    use super::*;
    #[test]
    fn cancel_keeps_completed_outputs_in_summary() {
        let ctx = Context {
            files: vec!["one".into(), "two".into()],
            ..Default::default()
        };
        let cancel = Cancellation::default();
        let out = batch(&ctx, &cancel, |p| {
            cancel.cancel();
            Ok((Some(p.to_path_buf()), String::new()))
        })
        .unwrap();
        assert!(out.cancelled);
        assert_eq!(out.outputs, vec![PathBuf::from("one")]);
        assert!(out.message.contains("1 succeeded"));
    }
}
