# Roadmap and milestone status

The original acceptance scope is in requirements.md. This alpha does not silently
replace that scope. Implemented items are not claims of verified Windows behavior.

| Milestone | Current result |
|---|---|
| Foundation | Independent Rust workspace, MIT, docs, local baseline commit; GitHub creation blocked by API network policy |
| Core engine | Shared registry/context/dispatcher, worker jobs, partial failure and cancellation reporting |
| Radial UI | Functional single ring, polar hit tests, gaps, opening/hover/closing motion, keyboard, submenus |
| Windows | Native adapter, optional hotkey helper, manifest, per-user Explorer/Start Menu installer; runtime verification outstanding |
| Built-ins | 57 concrete built-ins; extensive requested library still incomplete |
| Customization | Studio live sector editor, drag/drop, labels/colors/parameters, undo/redo, import/export, theme/geometry/motion settings |
| Other layouts | Dock, searchable fuzzy palette and compact list share actions; advanced dock behavior incomplete |
| Automation | Trusted direct commands, profiles, sequential workflows with output chaining/existence gates; general branches/variables incomplete |
| Quality | Core/UI tests, strict Linux and Windows cross-target lint, actual Xvfb interactions; Windows accessibility/performance outstanding |
| Release | Cross-built executable, NSIS/portable packaging and CI definitions; publication blocked, no stable release |

Next acceptance work: genuine Windows 11 integration testing and signing decision;
API access and private-repository publication; full requirements-gap closure listed
in validation.md; measured native startup/idle/frame-time/conversion benchmarks.
