# Architecture and engineering decisions

## Boundaries

- **orbit-core**: validated versioned configuration, profiles, undo/redo, invocation
  context, radial geometry, action metadata/dispatcher, safe output I/O, conversions,
  typed command argument expansion and workflow coordination. No GUI dependencies.
- **orbit-platform**: Windows Shell operations, COM file recycling, clipboard,
  foreground-window actions, pointer/monitor placement, Start Menu shortcut discovery,
  reduced-motion query and opt-in `RegisterHotKey` message loop. Non-Windows hosts
  return explicit errors for these operations.
- **orbit**: egui/eframe UI and Clap CLI; every interface calls the same dispatcher.
  Workers own long operations and wake the UI via repaint requests / channel messages.
  The default application exits when closed; there is no tray loop or resident service.

## GUI selection

Slint was evaluated: strong retained rendering and animations, but GPLv3/commercial
licensing for desktop conflicts with the requested MIT distribution. Raw Win32/
Direct2D would need a separate layout, editing, accessibility and animation layer.
Egui/eframe with **Glow** provides transparent borderless native windows, custom mesh
geometry, logical DPI coordinates, native input, AccessKit for conventional controls,
and demand-driven redraws. Its MIT/Apache licensing fits this project.

The radial renderer uses indexed triangle strips for annular sectors (never an
incorrect convex fill of concave wedges). Hit testing uses polar coordinates,
per-radius pixel gaps and a hub dead zone. Highlighted sectors translate outward;
opening/closing transitions are short and can be disabled. The current visual wedges
have crisp rather than rounded corners. There is one ring. Nested menus are bounded
at eight levels. Keyboard and list layouts are accessibility alternatives; custom
wedges have not been validated with Windows screen readers.

Windows builds embed an asInvoker / PerMonitorV2 / longPathAware manifest. Monitor
placement converts physical work areas/cursor coordinates to logical coordinates.
Native multi-monitor/DPI behavior remains a required Windows validation item.

## Execution and safety

The registry contains stable ID, name, category, description, context/confirmation
requirements; icons, tooltips, colors, conditions and parameters live in reusable
sector bindings. Outputs carry filenames, optional text, failures and cancellation
state. Availability checks occur at invocation. Parameter types are validated by the
handler; a full machine-readable action parameter schema is not implemented.

Long-running UI jobs execute on workers. Channels carry workflow progress and results;
there is no periodic background render loop. Cancellation is cooperative. Image
codecs cannot interrupt every internal decode/encode step; publication still checks
cancellation and never replaces an existing output. Completed batch/workflow outputs
are retained in cancellation summaries. Errors and partial successes remain distinct.

File writes use same-directory temporary files, flush/sync, then exclusive
`persist_noclobber`; collision races fail without overwriting. Images validate encoded
dimensions before publication. ZIP extraction uses a temporary unique directory,
rejects traversal/ADS/backslash paths and symlinks, and caps entries and expansion.
ZIP input is regular files only, not recursive folder archives. Text uses UTF-8 with
an input size limit. Rename uses an exclusive hard-link then unlink (regular files,
same filesystem), refusing collisions. It does not claim transactional batch renaming.

Recycling uses IFileOperation with recycle-on-delete / undo / permanent-delete-warning
flags. Native prompts remain enabled for files that cannot be recycled. There is no
silent fallback implemented by Orbit. The installer writes HKCU only.

Commands use `Command::args`; `{files}` expands to separate arguments only when it is
an entire argument. No automatic shell interpolation. PowerShell/batch/Python support
uses an explicitly selected interpreter and arguments. Imported commands are disabled
until trusted; execution requires confirmation even after trust. Captured stdout and
stderr are limited to 64 KiB each and pipes continue draining. Timeout/cancel kills and
reaps the immediate child. **Descendants are not contained in a Job Object or sandbox**;
they may survive and may retain pipes, in which case the job returns a clear error.
No claim of sandboxing or process-tree termination is made.

Workflows are sequential, max 64 steps, with conditional file-existence gates,
output-file chaining and stop/continue policy. Recursive workflows are rejected.
The workflow confirmation displays the full step list and authorizes its destructive
steps; embedded custom commands still require prior trust. General branches and
workflow-variable expressions are not implemented.

## Storage, privacy and portability

Settings use schema-1 JSON under `%APPDATA%/Orbit/settings.json` (Linux development:
XDG config), with an `ORBIT_CONFIG` path override. Writes keep last-good backups.
Schema-0 migration creates a distinct pre-migration backup. Future/missing schemas
fail visibly; invalid existing settings are not overwritten unless the user explicitly
saves the default editor state. Imports are validated and previewed; command trust is
cleared. Reset/restore operate in the editor until Save.

History is opt-in and stores action IDs only, never parameters, clipboard contents or
filenames. Native clipboard reads/copies are explicit user actions. No telemetry,
network clients or cloud APIs are part of application runtime. Website launching is
explicit. Start Menu discovery is bounded to known directories and runs only when
requested, not a full-filesystem scan. Its current index is in memory, not persistent.

## Distribution and verification

NSIS creates a per-user installer/uninstaller, Start Menu entries, optional classic
Explorer keys and optional Windows-managed shortcut hotkey. It never enables the
resident helper. Settings survive upgrade/uninstall. Portable ZIP needs no install.
The release profile uses thin LTO and stripping. Exact dependency versions/checksums
are in Cargo.lock. Windows CI runs fmt, Clippy, tests, release build and NSIS/ZIP
packaging; manual release accepts prerelease tags only. Signing and native runtime
validation are separate from cross-compilation.
