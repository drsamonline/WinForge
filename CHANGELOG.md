# Changelog

## [1.1.0] - 2026-12-14
### Added
- **Universal PC Hardware Auto-Detection:** Runtime probing of OS caption, CPU, GPU, `SSD`/`HDD` media type, `Laptop`/`Desktop` battery form factor, and dynamic essential service watchlist (`SysMain`, `mpssvc`, `WlanSvc`, `Audiosrv`, `EventLog`, `Everything`, etc.).
- **Hardware-Adaptive Rule Scopes & Presets:** Tagged every rule as `Universal`, `Low-RAM / HDD`, or `Integrated GPU`; added dynamic `recommended` flag per rule and `--preset recommended` / `--preset universal_safe` / `--preset low_ram_hdd`.
- **Universal UI Polish:** Replaced system-specific headers with live detected hardware badges (`Laptop/Desktop | SSD/HDD`) and per-row `Auto-Fit` vs `Optional Here` indicators.

## [1.0.0] - 2026-12-14
### Added
- Atomic batch execution (`winforge apply id1,id2`), 26-rule catalog with `impact` rationale, `blueprint diff`, `doctor --json`, 3-second SSE stream `/api/stream`, Snapshot Inspector `/api/snapshots/inspect`, downloadable Blueprints (`/api/blueprint/download`), and full GitHub CI/Release workflows.

## [0.1.0] - 2026-12-14
- Initial MVP with pure `std` Rust CLI and Win10 Colourful Box Flask GUI.
