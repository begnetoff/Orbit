# Orbit

A native, offline, on-demand Windows 11 productivity toolkit built in Rust.
**0.1.0-alpha.1 — experimental; not the complete product described in the specification.**
No Electron, webview, account, telemetry, or always-running helper by default.

## Try the Windows build

Download `Orbit-Setup-x64.exe` or unpack `Orbit-Portable-x64.zip` and run `orbit.exe`.
The build is **unsigned**; Windows may show SmartScreen warnings. No administrator
privileges are requested. Use the alpha on copies of important files until Windows
runtime validation is complete. See [verification and limitations](docs/validation.md).

The per-user installer creates Start Menu and Settings shortcuts. Explorer integration
and a Windows-managed Ctrl+Alt+O shortcut are **optional installer components**.
The classic Explorer entry may appear under **Show more options** on Windows 11.
Explorer's Document multiselect model may launch one instance per selected file;
for one batch invocation use drag/drop, the picker or the CLI with multiple paths.
The portable build does not change the registry. Uninstall through Windows Settings;
configuration and backups under `%APPDATA%\Orbit` are preserved.

## Use it

- Choose **General, File Tools, Developer, Launcher, Creative**, or **Custom**.
- Switch between **Radial, Dock, Palette**, and **Compact** layouts.
- Click a sector or use arrows and Enter / number keys. Escape closes or goes back.
- Supply files through Explorer invocation, `+ Files`, `+ Folder`, drag/drop or CLI.
  Orbit does not guess Explorer's current selection or read your clipboard silently.
- **Customize** opens Studio. Click a sector, then click or drag an action from the
  library. Edit labels, monograms, tooltips, colors, parameters and context conditions.
  Reorder by dragging; undo/redo edits; create submenus in Sector details.
- Save explicitly (**Ctrl+S**); configuration changes have a last-good backup.
- In **Commands**, specify an executable/interpreter and one argument per line.
  Trust it explicitly, then confirm each invocation. Commands are **not sandboxed**.
- In **Workflows**, create sequential steps, configure their parameters, use prior
  output files, gate steps on file existence, and choose stop/continue on failure.
- **Import / export** previews configuration; imported commands are disabled.
- Text results stay hidden until expanded and are copied only when you choose Copy.

### Implemented actions

Run `orbit.exe actions` for the authoritative registry (57 built-ins). It includes:

- Open/reveal paths, copy paths/names/directory, duplicate/copy/rename/create files,
  create folders, recycle/permanent deletion with confirmation, SHA-256, metadata,
  ZIP compression and bounded safe extraction.
- PNG, JPEG (quality), lossless WebP, BMP, resize-to-fit, grayscale, rotate and flip.
- JSON formatting/validation, Markdown → HTML, CSV ↔ flat JSON, Unicode case/trim,
  line-ending normalization, Base64, UUIDs and OS-CSPRNG passwords.
- Executables and Start Menu shortcuts, websites, PowerShell, Explorer and VS Code.
- Windows settings pages, Task Manager, workstation lock and previous-window
  minimize/maximize/restore/center/always-on-top/close.

Some actions require parameters: assign them to a sector/workflow in Studio, or pass
`--param key=value` through the CLI. A missing requirement yields an error, never a
pretend success. Non-Windows native actions report that Windows is required.

## CLI examples (PowerShell)

```powershell
.\orbit.exe --settings
.\orbit.exe --mode palette
.\orbit.exe --profile 'File Tools' 'C:\My files\image.png'
.\orbit.exe run image.webp --file 'C:\My files\image.png'
.\orbit.exe run image.resize --file 'C:\My files\image.png' --param width=1280 --param height=720
.\orbit.exe run text.json --file 'C:\My files\data.json'
.\orbit.exe run file.sha256 --file 'C:\My files\document.pdf'
.\orbit.exe run file.rename --file 'C:\My files\draft.txt' --param name=final.txt --confirm
.\orbit.exe workflow 'My workflow' --file 'C:\My files\image.png' --confirm
.\orbit.exe check-config
```

The GUI-subsystem executable writes CLI results to inherited/redirected stdout;
when needed use `| Out-String` or redirection in PowerShell to wait for/capture output.
Batch failures produce a nonzero exit status. Configuration can be overridden with
`ORBIT_CONFIG` (a JSON file path). Source files are preserved by transformations;
outputs are created beside them with `-orbit` / `-copy` and collision-safe numbering.
Text operations accept UTF-8, at most 16 MiB. Image decoding is bounded to 256 MiB;
ZIP extraction is bounded to 4096 entries / 1 GiB and rejects traversal and symlinks.
These limits are intentional safeguards, not support for every possible archive.

### Optional hotkey helper

`orbit.exe helper` explicitly starts an event-driven `RegisterHotKey` listener for
Ctrl+Alt+Space. Ctrl+Alt+End exits it. `--modifiers` uses Win32 modifier bits and
`--key` a virtual-key code. Conflicts return an error. It has no startup registration,
polling or input hooks. A nonresident Orbit cannot listen for arbitrary hotkeys.
Windows-managed shortcut hotkeys are an alternative with normal Windows limitations.

## Build and verify

Rust **1.91.1** is pinned. Windows 11 x64 needs the Rust MSVC toolchain, Visual Studio
C++ Build Tools and NSIS 3 for packaging. No cloud credentials are required to run.

```text
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --locked
cargo build --release --locked
pwsh -NoProfile -File scripts/package-windows.ps1
```

The packaging script creates `dist`, verifies both the portable ZIP and NSIS installer,
and writes SHA-256 checksums. It resolves inputs and outputs from the repository root,
even when invoked from another working directory or a checkout path containing spaces.
Use `-ExePath`, `-OutputDirectory`, or `-NsisPath` to override the defaults; executable
and output paths are resolved relative to the repository root unless absolute.
The standalone NSIS script requires an absolute `SOURCE_ROOT` define and accepts
absolute `EXE` and `OUTPUT` overrides (create the output directory first when
invoking NSIS directly).
Windows CI performs the complete sequence,
creates a portable ZIP and uploads artifacts. A separate manually triggered workflow
only accepts explicit prerelease tags. It does not publish a stable release or sign
binaries. No GitHub CI execution is claimed until the source can be pushed.

Managed Linux environment: run `scripts/bootstrap-cloud.sh`, source
`scripts/cloud-env.sh`, then use `scripts/package-cloud.sh` for a Windows GNU build.
The bootstrap installs tools in `/workspace/toolchains`, preserves TLS and APT
signature/checksum verification, and does not edit system repositories. Linux can run
the UI/core for development; the supported product target is Windows 11.

## Project

- [Architecture and security boundaries](docs/architecture.md)
- [Implemented, unverified and missing features](docs/validation.md)
- [Roadmap](docs/roadmap.md)
- [Original acceptance requirements](docs/requirements.md)

Three workspace crates: `orbit-core`, `orbit-platform`, and `orbit` (GUI + CLI).
MIT licensed. The repository was created independently of OrbitConvert.
