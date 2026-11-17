# Validation and acceptance status

**Status: experimental alpha, not a stable release and not full completion of the
master specification.** Source is independent of OrbitConvert in `/workspace/Orbit`.
The original selected checkout was left unchanged. Validation date: 2026-11-17.

## Implemented and tested in this Linux environment

- Shared action dispatch for built-ins, configured commands and workflows, CLI/UI.
- Versioned validated settings, six default profiles, profile switching, backups,
  schema-0 migration, future/missing-version rejection and import trust reset.
- Collision-safe exclusive output publication, Unicode filenames and spaces,
  source preservation, cancellation, partial-batch summaries and error handling.
- Real image encoding/decoding (PNG/JPEG/WebP/BMP), resize/gray/rotate/flip.
- UTF-8 text transformations, JSON, CSV, Markdown, Base64, random UUID/password.
- ZIP creation/extraction, traversal rejection, SHA-256 streaming, regular-file
  operations and rename collision refusal. ZIP folders are not supported.
- Radial mesh geometry, hub/gap hit testing, pure monitor/DPI placement calculations.
- UI layouts, Studio tabs, assignments, reorder, undo/redo, keyboard dispatch, themes,
  reduced-motion state, confirmation and close lifecycle in egui tests.
- Real native Linux window interaction under Xvfb: click library action, save and
  inspect JSON; drag action onto radial sector, save and inspect JSON; undo and save;
  keyboard UUID invocation; visible 36-character result; Escape exits with no Orbit
  process left behind. Screenshots are actual test captures, not mockups.

### Commands and outcomes

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Passed |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | Passed, Linux |
| Same Clippy command with `--target x86_64-pc-windows-gnu` | Passed |
| `cargo test --workspace --locked` | **25 passed, 0 failed, 0 ignored** (5 UI + 3 core unit + 17 integration) |
| `python3 scripts/cli-smoke.py` | Passed: real executable, conversions, paths, collisions, hashes, confirmations, errors, trusted command argument boundaries |
| `python3 scripts/gui-smoke.py target/debug/orbit docs/screenshots` | Passed: real pointer/keyboard interaction and saved configuration |
| `cargo test --workspace --target x86_64-pc-windows-gnu --no-run --locked` | Test executables compiled; **Windows tests not executed** |
| `cargo build --release --target x86_64-pc-windows-gnu --locked` | Passed; genuine PE32+ x64 GUI executable |
| `makensis -WX ... packaging/orbit.nsi` | Passed; warnings treated as errors |
| Portable ZIP CRC/inventory, extracted exe vs release exe and SHA-256 | Verified during packaging |
| `scripts/bootstrap-cloud.sh` on prepared instance | Passed without reinstalling tools or modifying source |

Doc-test targets and the platform crate contain zero tests; their zero-test runs are
not counted as behavioral coverage. One trusted-process/timeout test is Unix-only.
No ignored tests are being described as passed Windows tests.

## Implemented, Windows behavior not yet verified

- Shell launches, reveal-in-Explorer, Unicode argument paths, COM IFileOperation
  recycling with native permanent-delete warnings, clipboard read/write.
- Foreground-window capture and minimize/maximize/restore/center/topmost/close.
- Monitor work-area positioning, DPI manifest, Windows reduced-motion setting.
- RegisterHotKey optional helper, shortcut conflicts, helper exit shortcut.
- Start Menu `.lnk` discovery (manual refresh, bounded in-memory index).
- Windows file/folder dialogs, OpenGL renderer and Windows AccessKit integration.
- Per-user NSIS installation, optional classic Explorer entry, shortcut hotkey,
  upgrades, uninstall preserving settings and portable execution.
- Native Windows MSVC GitHub CI and prerelease workflow definitions exist, but no
  Actions run or downloaded GitHub artifact has been verified.

The host is Linux, not Windows 11. A supplementary Wine attempt failed in Wine's own
prefix/bootstrap with missing/unimplemented Windows DLL support before Orbit could
run. That is neither an Orbit test pass nor proof of an Orbit runtime defect. Genuine
Windows 11 testing, including installation/uninstallation, remains required.

## Not implemented / incomplete acceptance requirements

- Full built-in library from the specification: 57 built-ins exist, not hundreds.
  Missing examples include batch rename preview, move/template/shortcut/favorite-folder
  operations, hash comparison, recursive folder ZIP, Open With/properties dialogs;
  crop/percent resize/vertical flip/metadata stripping; text/PDF/XLSX/XML/encoding engines;
  title case/URL encoding/date/time/snippets/notes/timers; screenshot/emoji/clipboard
  history shortcuts; resize/move-to-monitor window actions and native Store discovery.
- True configurable rounded wedge corners, multiple radial rings/pages, user-defined
  easing/hover scale/closing duration/selection feedback, marking/press-release mode,
  gesture controls and configurable mouse activation. Outside clicks within the menu
  surface cancel; clicks beyond the entire OS window do not yet dismiss via focus loss.
- Curved/persistent dock, per-item website/command icons, smooth hover magnification,
  pin management independent of sector profiles and persistent app discovery cache.
- General workflow branch graphs, workflow-variable expressions and a full action
  parameter/availability/cancellation metadata schema. File-existence gates and
  sequential output chaining are implemented, not arbitrary branching.
- Per-profile theme/shortcut/favorite/context-rule overrides, individual-profile
  import/export and editable submenu names/reorder. Layouts/actions are per-profile;
  theme/history/favorites are currently global. Context rules are sector-kind gates,
  not automatic foreground-application/profile inference.
- Full requested settings taxonomy/search, typography/shadows/high-contrast/system
  theme controls, icon picker/icon-file loading and action-specific key bindings.
  Studio offers the implemented categories and monogram icons; missing categories
  are not represented by nonfunctional placeholder buttons.
- Automatic reliable Explorer selection capture at arbitrary hotkey invocation.
  Paths are supplied explicitly; there are no silent input hooks or selection polling.
- Full Windows screen-reader/high-contrast/mixed-DPI/multi-monitor/elevated-window QA.
- Job Object process-tree containment, portable interpreter discovery and script
  sandboxing. Commands are explicitly **not sandboxed**, and cancellation kills only
  the direct child. Interpreter-based commands can be configured by the user.
- Native performance benchmarks, optional module lazy loading beyond normal Rust
  linking, optimized application discovery cache and a verified low-memory budget.
- Authenticode signing, official stable release, verified private GitHub repository,
  remote branches, PR, Actions runs and hosted build-artifact URLs.

These gaps are part of the remaining product work, not removed acceptance criteria.

## Performance evidence and targets

Release executable size is measured exactly in `dist/BUILD-INFO.json` (roughly
8.5 MiB on the first cross-build). PE import inspection found only Windows system
DLL dependencies, no MinGW DLL to bundle. Exact package checksums accompany artifacts.

The Linux debug/Xvfb software-rendering process was about 111 MiB RSS in one
observation. This is **not** a Windows release-memory benchmark. No native startup,
CPU-idle, frame-time or conversion-throughput numbers are claimed. Acceptance targets
for the next Windows run: mapped menu within 200 ms warm / 500 ms cold, settled idle
CPU below 0.1%, p95 animation frame under 16.7 ms on reference hardware, and memory
measured with a documented baseline. These are targets, not achieved results.

## GitHub and environment configuration

The initial foundation was committed on local `main`, then implementation continued
on `develop` in stable local commits. There is no remote origin for Orbit. Native Git
read access to the original OrbitConvert works. `gh api user` and `gh repo create
Orbit --private` fail; a credential-free HTTPS probe confirmed **proxy CONNECT 403**
for `api.github.com`. The request does not reach GitHub, so no conclusion about the
credential's validity or authenticated account can be made. `git ls-remote` for the
candidate Orbit path returned Repository not found; this is not proof the authenticated
account has no private Orbit repository.

The environment draft saves installation/start instructions and adds only
`api.github.com` to custom allowed domains, preserving package-manager presets.
Saving a draft does not apply network access or publish the environment. Review/save
those settings and publish when appropriate; after runtime access changes, recheck
`gh api user`, inspect any existing Orbit repo, then create the requested **private**
repository if absent, push without force, verify the remote branch and open a PR.
Do not push this project into OrbitConvert or overwrite unrelated history.

Local source, a Git bundle and source ZIP are retained. Local-only-commit restoration
into a fresh managed task is not verified; keep the downloadable source archive before
replacing the environment. No repository/PR/Actions link is fabricated here.
