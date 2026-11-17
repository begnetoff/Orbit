# Architecture

Three crates: platform-independent core (configuration, registry, conversion,
workflows, geometry); native Windows adapter; native desktop UI/CLI.

GUI decision: egui/eframe with the Glow OpenGL renderer and AccessKit. Slint has
excellent retained rendering and animation but its licensing choices (GPLv3 or
commercial for desktop) conflict with the requested MIT distribution. Raw Win32/
Direct2D would require a separate accessibility and layout implementation for the
settings editor. Egui offers custom mesh geometry, transparent windows, physical/
logical DPI conversion, event-driven redraws, and accessible ordinary controls.
Radial wedges additionally expose keyboard-operable labeled buttons in list modes.
No Chromium, no embedded browser. Custom wedge screen-reader behavior requires
Windows verification. Native integration stays outside the UI.

Actions share one registry and dispatcher across CLI, all layouts and workflows.
Workers own long operations; the UI receives bounded results and cancellation.
Configuration is versioned JSON. Imports disable scripts. Outputs use same-directory
temporary files and exclusive publication; source data is never overwritten.
