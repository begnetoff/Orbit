# MASTER DEVELOPMENT PROMPT: ORBIT
## Build a Complete, High-Performance Windows 11 Productivity Multitool from Scratch

You are a team of expert software engineers working as one autonomous agent: a senior Rust developer, Windows systems programmer, UI/UX designer, software architect, performance engineer, security engineer, and QA engineer.

Your mission is to **design, implement, test, package, and publish a complete Windows 11 application named Orbit**.

This project starts from scratch. The previous development environment and all previous source code have been lost. Assume there is no existing application to recover.

Do not depend on the old OrbitConvert project.

The application must be genuinely functional, visually polished, highly configurable, lightweight, and suitable for everyday use.

**Do not stop after planning. Your assignment includes implementing the application, creating the Windows builds, configuring CI, and pushing the project to GitHub.**

---

# 1. PRODUCT CONCEPT

Orbit is a universal, customizable Windows productivity utility.

It provides an elegant on-demand interface for launching applications, manipulating files, converting formats, executing commands, managing windows, accessing system functions, and automating repetitive operations.

Its signature feature is a beautifully animated radial menu composed of individually configurable sectors.

However, Orbit is not limited to radial menus.

The application should support multiple interface styles:

1. Radial Action Menu
2. Floating Application Dock
3. Searchable Command Palette
4. Compact Context Menu

Users should be able to switch modes and create their own layouts.

The central philosophy:

**One lightweight application. Hundreds of possibilities. Fully customized by the user.**

Orbit must be useful even with its default configuration.

Advanced customization should enhance the experience, not become a prerequisite for using the application.

---

# 2. NON-NEGOTIABLE REQUIREMENTS

- Primary language: Rust.
- Target operating system: Windows 11.
- Native desktop application.
- No Electron.
- No embedded Chromium.
- No mandatory cloud services.
- No mandatory account registration.
- No advertisements.
- No telemetry.
- No unnecessary background services.
- No continuous polling when event-driven alternatives exist.
- No fake functionality or placeholder actions presented as complete.
- No unnecessary administrator privileges.
- No destructive modification of source files during conversions.
- No untrusted script execution without explicit user authorization.
- All essential operations must work offline.
- The application must be usable with mouse and keyboard.
- Respect Windows accessibility and DPI settings.
- Produce real Windows executable files.
- Publish the source code to GitHub.
- Implement actual tests and report their results truthfully.

Favor reliability and performance over unnecessary visual complexity.

---

# 3. DEVELOPMENT ENVIRONMENT AND GITHUB

The previous cloud environment was lost.

Create a fresh project.

Before beginning significant implementation:

1. Inspect the current working environment.
2. Identify the available Rust toolchain.
3. Check the available Windows cross-compilation or CI options.
4. Check whether Git is configured.
5. Check whether GitHub authentication is available.
6. Check whether a repository named `Orbit` already exists under the authenticated account.

If an appropriate repository already exists, inspect it carefully before modifying anything.

If no suitable repository exists, create a new **private GitHub repository named Orbit** under the authenticated user's account.

Initialize the project with:

- Rust workspace.
- `.gitignore`.
- README.
- MIT license if appropriate and no conflicting requirements exist.
- Architecture documentation.
- Development roadmap.
- GitHub Actions CI configuration.
- Initial application skeleton.

Commit and push the initial baseline early.

Do not postpone all GitHub operations until the end of development.

Use a development branch for implementation after establishing the baseline.

Push stable milestones.

Do not force-push or overwrite unrelated remote history.

If authentication is unavailable, preserve local commits, report the exact blocker, and continue implementation.

Do not claim that anything was pushed unless the remote operation succeeded.

---

# 4. TECHNICAL ARCHITECTURE

Use a maintainable, modular Rust architecture.

Suggested components:

- `orbit-core`: application state, shared types and execution coordination.
- `orbit-ui`: graphical interfaces and rendering.
- `orbit-actions`: action registry and built-in operations.
- `orbit-context`: selected files and contextual information.
- `orbit-convert`: file conversion functionality.
- `orbit-launcher`: application and shortcut launching.
- `orbit-workflows`: automation sequences.
- `orbit-scripting`: custom command execution.
- `orbit-windows`: native Windows integration.
- `orbit-config`: settings, profiles and persistence.
- `orbit-cli`: command-line invocation.
- `orbit-hotkeys`: optional global shortcut helper.

These are conceptual modules. Use separate crates only when they provide meaningful architectural benefits.

Avoid unnecessary complexity.

## GUI technology

Evaluate lightweight Rust-compatible GUI technologies before selecting the final framework.

Consider Slint and appropriate native Windows rendering approaches.

The GUI technology must support:

- Transparent borderless windows.
- Custom vector geometry.
- Smooth animations.
- Accurate pointer hit testing.
- Per-monitor DPI awareness.
- Multi-monitor positioning.
- Custom radial segments.
- Native keyboard input.
- Reliable Windows integration.
- Efficient rendering.
- Accessible settings interfaces.

If different GUI components require different rendering techniques, evaluate whether a hybrid architecture is justified.

Document the decision.

Avoid choosing a framework merely because it is easy to prototype.

---

# 5. RADIAL MENU

This is the most important visual component of Orbit.

Create an elegant radial menu displayed near the pointer.

## Geometry

The menu consists of wedge-shaped sectors arranged around a central hub.

Requirements:

- Sectors must be visually separated.
- Default gaps approximately 3–5 pixels at reference DPI.
- Slightly rounded wedge corners.
- Consistent geometry.
- Configurable inner radius.
- Configurable outer radius.
- Configurable sector count.
- Configurable rotation.
- Configurable sector spacing.
- Optional multiple concentric rings.
- Support for nested menus.
- High-DPI scaling.

Default to six or eight sectors.

Do not make the user interact with extremely narrow sectors.

For larger action collections, use submenus, additional pages, or secondary rings.

## Visual behavior

Opening animation:

- Approximately 150 ms.
- Subtle opacity transition.
- Gentle scale expansion.
- Smooth easing.

Hover animation:

- Approximately 120 ms.
- Selected sector moves outward by approximately 4–6 pixels.
- Subtle brightness or accent-color change.
- Optional restrained scaling.
- No excessive glow.

Selection animation:

- Brief tactile-style visual feedback.
- Clear indication of selected action.
- No unnecessary delay before execution.

Closing animation:

- Approximately 100 ms.
- Smooth fade and scale reduction.

Animations must be configurable.

Respect reduced-motion preferences.

Do not continuously render when no animation or visual change is occurring.

## Central hub

The central region should display contextual information.

Examples:

- Selected file icon.
- Current profile.
- Current menu page.
- Source file format.
- Selected action.
- Conversion direction.
- Workflow progress.

The central hub can also provide:

- Cancel.
- Back.
- Open settings.
- Return to root menu.

Use context to determine which information is most useful.

## Interaction

Implement:

- Mouse click.
- Keyboard navigation.
- Escape to close.
- Click outside to close.
- Configurable activation method.
- Optional mouse gesture interaction.
- Optional press-and-release marking menu.

Make hover hitboxes accurate.

Prevent unintended selection when moving the mouse between sectors.

When a submenu opens, preserve intuitive pointer movement.

Avoid accidental execution of destructive actions.

---

# 6. ADDITIONAL INTERFACE MODES

## A. Floating Application Dock

Create a compact application dock.

Features:

- Horizontal layout.
- Vertical layout.
- Optional curved layout.
- Pinned applications.
- Pinned folders.
- Websites.
- Custom commands.
- Configurable spacing.
- Adjustable icon size.
- Drag-and-drop rearrangement.
- Hover magnification.
- Optional tooltips.
- Customizable transparency.
- Multiple dock profiles.

The dock should appear on demand.

It should not permanently occupy screen space unless an optional persistent mode is explicitly enabled.

## B. Command Palette

Create a keyboard-first launcher.

Features:

- Instant search.
- Fuzzy matching.
- Search installed applications.
- Search actions.
- Search workflows.
- Search profiles.
- Search custom scripts.
- Favorites.
- Recently used commands.
- Keyboard navigation.
- Category filtering.

Use a lightweight local index.

Do not continuously scan the entire file system.

## C. Compact Context Menu

A small customizable popup optimized for a few operations.

Examples:

- Copy path.
- Rename.
- Duplicate.
- Convert.
- Delete.
- Open with.

Allow users to assign this interface to specific triggers or file types.

---

# 7. VISUAL MENU EDITOR

Build a comprehensive drag-and-drop editor.

The user should visually assemble their own menus without editing configuration files.

Required capabilities:

1. Live preview of the actual menu.
2. Click any sector to select it.
3. Assign an action to the sector.
4. Change the icon.
5. Change the label.
6. Change the tooltip.
7. Change the color.
8. Adjust sector position.
9. Add sectors.
10. Remove sectors.
11. Duplicate sectors.
12. Rearrange sectors.
13. Create nested submenus.
14. Assign workflows.
15. Set context conditions.
16. Configure action parameters.
17. Preview animations.
18. Undo and redo changes.
19. Save layouts as presets.
20. Import and export layouts.

Add a searchable action library beside the editor.

The user should be able to drag an action from the library directly onto a sector.

Show warnings if an action requires unavailable context or external dependencies.

Changes must be immediately visible in the preview.

---

# 8. EXTENSIVE CUSTOMIZATION

Provide a complete settings application.

Categories:

- General.
- Radial Menus.
- Dock.
- Command Palette.
- Actions.
- Workflows.
- Profiles.
- Appearance.
- Animations.
- Input and Shortcuts.
- Explorer Integration.
- File Conversion.
- Custom Commands.
- Privacy and Security.
- Performance.
- Import and Export.
- Diagnostics.
- About.

## Appearance

Allow customization of:

- Light and dark themes.
- Windows system theme.
- Background colors.
- Accent colors.
- Sector colors.
- Border colors.
- Typography.
- Icon size.
- Spacing.
- Opacity.
- Corner radii.
- Shadows.
- Sector geometry.
- Central hub appearance.
- Active state.
- Hover state.
- Disabled state.

Provide polished built-in themes:

- Orbit Dark.
- Orbit Light.
- Graphite.
- AMOLED.
- Frost.
- Minimal.
- Soft Pastel.

Avoid performance-heavy effects.

## Animation settings

Allow customization of:

- Opening duration.
- Closing duration.
- Hover duration.
- Animation speed.
- Easing.
- Translation distance.
- Hover scale.
- Fade.
- Rotation.
- Dock magnification.
- Selection feedback.

Include an option to disable all nonessential animations.

## Configuration management

Implement:

- Import.
- Export.
- Reset.
- Backup.
- Restore.
- Schema migration.
- Validation.
- Presets.
- Searchable settings.

Use a versioned local configuration format.

Never silently destroy a user's existing configuration during an update.

---

# 9. UNIVERSAL ACTION SYSTEM

Build a central action registry.

Every action should have:

- Stable ID.
- Name.
- Category.
- Description.
- Icon.
- Parameters.
- Required context.
- Availability rules.
- Execution handler.
- Cancellation behavior.
- Error reporting.
- Confirmation requirements.
- Workflow compatibility.

The same action should be usable in:

- Radial menus.
- Dock.
- Command Palette.
- Compact menus.
- Workflows.
- Keyboard shortcuts.

This is a critical architectural requirement.

Avoid duplicating functionality separately for every interface.

---

# 10. BUILT-IN ACTION LIBRARY

Implement a large practical action library.

Prioritize reliability and actual usefulness.

## FILE MANAGEMENT

- Open file.
- Open with application.
- Open containing folder.
- Copy file.
- Copy file path.
- Copy filename.
- Copy directory path.
- Move file.
- Duplicate file.
- Rename.
- Batch rename.
- Create file.
- Create folder.
- Create file from template.
- Delete to Recycle Bin.
- Permanently delete with confirmation.
- Compress to ZIP.
- Extract ZIP.
- Calculate SHA-256 hash.
- Compare file hashes.
- Show file properties.
- Show metadata.
- Create shortcut.
- Move to favorite folder.
- Copy to favorite folder.
- Convert file.
- Reveal in Explorer.

## IMAGE TOOLS

- Convert image format.
- Resize.
- Resize by percentage.
- Crop.
- Rotate.
- Flip horizontally.
- Flip vertically.
- Compress.
- Change image quality.
- Strip optional metadata.
- Convert to grayscale.
- Convert to WebP.
- Convert to PNG.
- Convert to JPEG.
- Convert to BMP.
- Copy image dimensions.
- Copy image path.

Use proven image processing libraries.

Avoid destructive changes to original files.

## TEXT AND DOCUMENT TOOLS

- TXT to Markdown.
- Markdown to TXT.
- Markdown to HTML.
- TXT to PDF.
- Markdown to PDF.
- Text encoding conversion.
- Normalize line endings.
- Remove extra whitespace.
- Change text case.
- Format JSON.
- Validate JSON.
- Format XML where supported.
- Convert CSV to JSON.
- Convert JSON arrays to CSV.
- Convert CSV to XLSX.
- Convert XLSX to CSV where supported.
- Convert supported documents to PDF through optional compatible engines.

Do not simply rename file extensions.

Complex Office conversions may require optional components.

Clearly distinguish native conversions from dependency-based conversions.

## APPLICATION LAUNCHING

- Launch installed application.
- Launch portable executable.
- Launch Microsoft Store application when supported.
- Launch application with selected file.
- Open folder.
- Open website.
- Open browser with configured URL.
- Launch terminal.
- Launch PowerShell.
- Launch Command Prompt.
- Launch VS Code.
- Launch Windows Terminal.
- Open Steam game through supported URI.
- Launch multiple configured applications.
- Open recent configured items.

## CLIPBOARD AND TEXT

- Copy plain text.
- Paste plain text through an appropriately scoped action.
- Uppercase.
- Lowercase.
- Title case.
- Trim whitespace.
- Remove duplicate spaces.
- Copy date.
- Copy time.
- Generate UUID.
- Generate random password using a cryptographically secure RNG.
- Base64 encode/decode.
- URL encode/decode.
- JSON formatting.
- Text snippets.
- Saved templates.
- Quick notes.
- Copy selected file path.

Sensitive clipboard contents must never be logged automatically.

## WINDOW MANAGEMENT

- Minimize window.
- Maximize window.
- Restore window.
- Center window.
- Move window to another monitor.
- Resize window.
- Toggle always-on-top.
- Close active window.
- Open Task Manager.
- Open display settings.

Handle protected or elevated windows correctly.

## SYSTEM SHORTCUTS

- Lock workstation.
- Open Windows Settings.
- Open sound settings.
- Open network settings.
- Open Bluetooth settings.
- Open display settings.
- Open Windows Update.
- Open Task Manager.
- Open storage settings.
- Open system information.
- Open startup apps settings.
- Trigger Windows screenshot functionality.
- Open emoji picker.
- Open clipboard history.

Potentially disruptive actions require confirmation.

## DEVELOPER TOOLS

- Open terminal in selected folder.
- Open PowerShell in selected folder.
- Open VS Code in selected folder.
- Copy absolute path.
- Copy relative path.
- Generate UUID.
- Calculate hash.
- Format JSON.
- Validate JSON.
- Execute predefined build command.
- Execute predefined test command.
- Open repository.
- Launch development environment.
- Open configured local service URL.
- Run user-defined script.

## PRODUCTIVITY

- Open quick note.
- Insert text snippet.
- Open calendar application.
- Open configured task manager.
- Launch application group.
- Open favorite website.
- Open favorite folder.
- Start configurable timer.
- Copy date or time.
- Run workflow.
- Switch profile.
- Open Orbit settings.

For features requiring optional dependencies or special permissions, implement availability checks and clear explanations.

---

# 11. CONTEXT-AWARE BEHAVIOR

Orbit should adapt intelligently to the current task.

Example:

When an image is selected:

- Convert.
- Resize.
- Compress.
- Rotate.
- Copy path.
- Open.
- Delete.

When a text file is selected:

- Convert.
- Open in editor.
- Copy contents where appropriate.
- Format.
- Duplicate.
- Rename.
- Delete.

When a folder is selected:

- Open terminal here.
- Open in editor.
- Compress.
- Copy path.
- Create file.
- Create folder.

When nothing is selected:

- Launch applications.
- Open favorites.
- Execute workflows.
- Open Command Palette.

Support selection of multiple files.

Provide batch operations with progress reporting, cancellation and a summary of successes and failures.

Do not perform expensive constant monitoring to discover context.

Prefer obtaining context at invocation time.

Where reliable context information is unavailable, use the user's default profile instead of guessing.

---

# 12. PROFILES

Implement independent user profiles.

Default profiles:

**General:** common productivity actions.

**File Tools:** file operations and conversions.

**Developer:** terminal, editors, build commands and scripts.

**Launcher:** applications, games and websites.

**Creative:** image processing and media-related tools.

**Custom:** fully user-defined.

Profiles should support:

- Different layouts.
- Different themes.
- Different actions.
- Different shortcuts.
- Different behavior.
- Different menu modes.
- Favorites.
- Context rules.

Users must be able to create, duplicate, rename, reorder, export and import profiles.

Allow quick switching from the interface.

---

# 13. MOUSE GESTURES AND FAST INTERACTION

Implement an optional marking-menu interaction mode.

Example:

1. User activates Orbit.
2. Radial menu appears.
3. User moves the cursor toward a sector.
4. User confirms or releases the configured activation control.
5. Action executes.

Add optional gesture shortcuts for experienced users.

Requirements:

- Configurable gesture mode.
- Adjustable activation distance.
- Adjustable sensitivity.
- Visual preview.
- Accidental activation protection.
- Accessibility alternatives.
- Disable option.

Do not interfere with mouse input when Orbit is inactive.

Do not install global input hooks unless technically necessary and explicitly enabled.

---

# 14. CUSTOM COMMANDS AND SCRIPTS

Allow users to define their own actions.

Support:

- Executables.
- Commands with arguments.
- PowerShell.
- Batch files.
- Python when installed.
- Configured external interpreters.
- URL schemes.
- Windows shortcuts.

Every custom action should support:

- Name.
- Description.
- Icon.
- Executable path.
- Arguments.
- Working directory.
- Environment variables.
- Timeout.
- Confirmation option.
- Output capture.
- Error handling.
- Context-variable expansion.

Supported variables:

- `{file}`
- `{files}`
- `{directory}`
- `{filename}`
- `{extension}`
- `{timestamp}`
- `{clipboard}`

Use typed parameter substitution.

Do not build unsafe shell command strings.

Prefer direct process execution without invoking a shell.

Imported scripts and commands must remain disabled until explicitly trusted.

Provide a clear security warning.

Never pretend custom scripts are sandboxed if real sandboxing has not been implemented.

---

# 15. VISUAL WORKFLOW BUILDER

Create a workflow builder for combining multiple actions.

The user should be able to build a sequence visually.

Example:

1. Select multiple images.
2. Resize to configured dimensions.
3. Convert to WebP.
4. Compress at configured quality.
5. Save to a selected folder.
6. Copy resulting paths.
7. Show completion notification.

Workflow features:

- Sequential execution.
- Conditional branches.
- File existence checks.
- Variables.
- Parameters.
- Error handling.
- Continue or stop on failure.
- Progress.
- Cancellation.
- Confirmation before destructive steps.
- Reusable workflow templates.
- Import and export.

Provide a simple block-based editor.

Avoid unnecessary complexity such as a heavyweight external workflow runtime.

Keep workflows local and on-demand.

---

# 16. QUICK ACTIONS AND FAVORITES

Add a favorites system.

Users should be able to mark any action as a favorite.

Favorites can appear in:

- A dedicated radial ring.
- Command Palette.
- Dock.
- Compact menu.

Add recent actions.

Store recent actions locally.

Make history optional and configurable.

Avoid logging sensitive parameters, clipboard contents or private filenames by default.

---

# 17. WINDOWS INTEGRATION

Implement proper Windows 11 integration.

Required:

- Explorer context-menu entry.
- Start Menu shortcut.
- Direct executable invocation.
- Application settings shortcut.
- Command-line invocation with file paths.
- Support for Unicode filenames.
- Support for paths containing spaces.
- Support for multiple monitors.
- Per-monitor DPI awareness.
- Correct mouse positioning.

Provide a reliable method for invoking Orbit using keyboard shortcuts.

Important architectural distinction:

A completely nonresident application cannot listen for arbitrary global hotkeys without help from Windows or another resident component.

Therefore implement two invocation approaches:

**Default mode:** No background helper. Use Explorer integration, regular shortcuts and supported Windows shortcut hotkey mechanisms.

**Optional advanced mode:** A very lightweight helper using Windows `RegisterHotKey` where appropriate.

The helper must:

- Be optional.
- Be disabled by default.
- Use minimal resources.
- Avoid polling.
- Avoid unnecessary hooks.
- Exit cleanly.
- Support configurable shortcuts.

Document limitations and shortcut conflicts.

Do not claim arbitrary global shortcuts work without a listener or supported Windows mechanism.

---

# 18. PERFORMANCE ENGINEERING

Performance is one of Orbit's defining features.

Optimize for:

- Fast cold startup.
- Low memory use.
- Minimal CPU use.
- Efficient rendering.
- Fast menu interaction.
- Minimal disk access.
- No background activity by default.

Specific requirements:

- No application process remains running when the default on-demand interface has closed and no operation is active.
- Rendering stops when the interface is idle.
- Optional modules load only when needed.
- Expensive conversions run away from the UI thread.
- App discovery uses caching.
- Large files are streamed where practical.
- Avoid unnecessary allocations.
- Use native Windows APIs appropriately.

Set performance targets, but validate them with measurements.

Record:

- Startup time.
- Memory consumption.
- CPU use.
- Animation frame times.
- Executable size.
- Conversion performance.

Do not invent benchmark numbers.

---

# 19. SAFETY AND FILE OPERATIONS

This is a critical requirement.

Orbit must not damage user files through careless implementation.

For conversions:

- Preserve source files.
- Use safe output naming.
- Detect collisions.
- Use temporary files.
- Validate output.
- Handle errors gracefully.
- Support cancellation where possible.

For deletion:

- Default to Recycle Bin.
- Require confirmation for permanent deletion.
- Provide previews for batch operations.

For renaming:

- Detect collisions.
- Preview batch changes.
- Validate paths.

For workflows:

- Prevent uncontrolled recursive execution.
- Limit execution depth.
- Handle partial failures.
- Provide operation summaries.

For scripts:

- Require explicit user configuration.
- Protect argument boundaries.
- Avoid unexpected shell execution.
- Validate paths.
- Limit output capture.

Never bypass Windows security controls.

---

# 20. SETTINGS STORAGE AND PORTABILITY

Store configuration under the appropriate Windows user configuration directory.

Use versioned TOML or JSON configuration files.

Support:

- Automatic migration.
- Backup before migration.
- Configuration validation.
- Export to a portable package.
- Import with preview.
- Reset settings.
- Restore backup.

Imported configurations must not automatically execute embedded commands or scripts.

Support transferring profiles between different Windows computers.

Handle missing applications and invalid paths gracefully.

---

# 21. ACCESSIBILITY

Implement:

- Keyboard navigation.
- Clear focus indicators.
- High-contrast mode.
- Reduced-motion support.
- Adjustable UI scale.
- Tooltips.
- Accessible labels where supported.
- Screen reader compatibility where the selected UI framework permits.
- Color-independent status indication.

Do not rely exclusively on color to indicate an action.

---

# 22. INSTALLER AND DISTRIBUTION

Create a proper Windows distribution.

Required deliverables:

- Windows x64 executable.
- Installer.
- Uninstaller.
- Portable ZIP package where practical.
- Start Menu integration.
- Explorer integration.
- Configuration initialization.
- Clean uninstall.

The installer must not silently enable a resident helper.

Users must explicitly choose optional startup or hotkey helper features.

Preserve settings during upgrades.

Document unsigned executable warnings.

Do not claim the application is digitally signed unless a genuine signing process has been completed.

---

# 23. TESTING

Create meaningful tests.

At minimum, cover:

- Action registry.
- Action execution.
- Context detection.
- Configuration loading.
- Configuration migration.
- Profile switching.
- Sector assignments.
- File path handling.
- Filename collisions.
- Conversions.
- Batch operations.
- Workflow execution.
- Script argument expansion.
- Cancellation.
- Error handling.

For GUI validation, test:

- Radial geometry.
- Hit testing.
- Hover behavior.
- Menu opening.
- Menu closing.
- DPI scaling.
- Multi-monitor placement.
- Keyboard navigation.
- Editor interactions.
- Theme changes.
- Reduced motion.

Run:

- `cargo fmt --check`
- `cargo clippy --all-targets --all-features`
- `cargo test --workspace`
- Available integration tests.
- Windows build verification.

Fix failures before publishing a stable release.

Do not present skipped tests as passed tests.

---

# 24. GITHUB ACTIONS

Configure Windows GitHub Actions CI.

The workflow should:

1. Check out the repository.
2. Install the Rust toolchain.
3. Cache build dependencies.
4. Run formatting checks.
5. Run Clippy.
6. Run tests.
7. Build release binaries.
8. Package Windows artifacts.
9. Upload build artifacts.

Add a manually triggered release workflow where appropriate.

Do not publish an official stable release if critical functionality remains unverified.

Prefer a clearly labeled prerelease for initial Windows builds.

---

# 25. IMPLEMENTATION ORDER

Although the objective is a complete application, implement it through stable internal milestones.

Do not require a separate user prompt after every milestone.

**Milestone 1: Foundation**

Create the Rust workspace, Windows entry point, configuration system and GitHub repository.

Commit and push.

**Milestone 2: Core action engine**

Implement the generalized action registry, execution engine and context system.

Commit and push.

**Milestone 3: Radial UI**

Implement the fully functional radial menu, animations, geometry and input handling.

Commit and push.

**Milestone 4: Windows integration**

Implement Explorer integration, invocation and optional hotkey helper.

Commit and push.

**Milestone 5: Built-in actions**

Implement file operations, launching, clipboard utilities, system actions and conversions.

Commit and push.

**Milestone 6: Customization**

Implement the complete settings interface and visual sector editor.

Commit and push.

**Milestone 7: Additional layouts**

Implement Dock, Command Palette and Compact Menu.

Commit and push.

**Milestone 8: Automation**

Implement custom commands, workflows and profiles.

Commit and push.

**Milestone 9: Quality and optimization**

Improve animations, performance, accessibility, reliability and documentation.

Commit and push.

**Milestone 10: Release**

Run tests, build Windows packages, configure CI and publish the verified results.

Never intentionally break already working features to complete a new milestone.

---

# 26. DEFINITION OF DONE

The project is not considered complete merely because it compiles.

A user must be able to:

1. Install Orbit on Windows 11.
2. Open Orbit.
3. See a polished radial menu.
4. Open settings.
5. Customize sectors visually.
6. Assign real actions to sectors.
7. Launch applications.
8. Work with selected files.
9. Convert supported files.
10. Use multiple profiles.
11. Configure a Dock.
12. Use the Command Palette.
13. Create custom commands.
14. Create and execute workflows.
15. Customize appearance and animations.
16. Use keyboard and mouse navigation.
17. Invoke Orbit through supported Windows integration.
18. Use Orbit without unnecessary background resource consumption.
19. Export and import configurations.
20. Uninstall the application cleanly.

Critical features must be functional, not merely represented by buttons.

If some requirements cannot be completed, explicitly identify them as incomplete.

Do not lower the acceptance criteria silently.

---

# 27. FINAL GITHUB PUBLICATION

GitHub publication is a mandatory deliverable.

At the end of implementation:

1. Check Git status.
2. Run all available tests.
3. Fix relevant failures.
4. Run formatting.
5. Run linting.
6. Build Windows x64.
7. Package the application.
8. Update README.
9. Update architecture documentation.
10. Document implemented features.
11. Document known limitations.
12. Commit all intended code.
13. Push the latest branch.
14. Verify the branch exists remotely.
15. Open a pull request where appropriate.
16. Confirm GitHub Actions status.
17. Provide links to the repository, pull request and build artifacts.
18. Provide the final commit hash.

Do not use `git push --force`.

Do not automatically merge unreviewed code.

Do not claim that publishing succeeded unless it was verified.

---

# 28. FINAL REPORT

When finished, provide:

- GitHub repository URL.
- Branch name.
- Commit hash.
- Pull request URL if created.
- Windows build artifact.
- Installation instructions.
- Features implemented.
- Tests executed and results.
- Performance measurements, if available.
- Known issues.
- Unverified Windows-specific behavior.
- Remaining work.

Clearly distinguish:

**Implemented and tested**

**Implemented but not fully verified**

**Not implemented**

Never fabricate test results, screenshots, benchmarks or GitHub operations.

---

# 29. EXECUTE NOW

Start immediately.

Do not spend the entire session discussing hypothetical architecture.

Inspect the environment, make the essential technology choices, create the repository, and start implementing actual working code.

Continue autonomously through the milestones.

Prioritize a coherent, reliable and complete product.

Use real implementations rather than interface mockups.

Do not unnecessarily request confirmation for ordinary development decisions.

If a task requires external authorization or cannot be performed in the current environment, report that blocker clearly and continue with independent work.

**Remember: the project must be pushed to GitHub.**

Your final objective is to deliver **Orbit: a visually polished, highly customizable, lightweight Windows 11 multitool built in Rust, with real functionality, a working installer, automated tests, and a verified GitHub repository.**