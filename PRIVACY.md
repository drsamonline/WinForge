# Privacy Policy (`WinForge Control Center`)

WinForge Control Center (`winforge.exe` and `WinForge_GUI.exe`) is a 100% local, offline desktop engineering utility.

## Network Activity & External Services
- **Zero outbound telemetry:** Neither the Rust CLI nor the Flask desktop server opens external network sockets or sends data to third parties.
- **Localhost binding only:** The GUI HTTP and SSE endpoints (`127.0.0.1`) listen strictly on the local loopback interface.

## On-Device Files Stored
WinForge writes files only when you explicitly apply tweaks or export a blueprint:
- Registry pre-change rollback snapshots: `%LOCALAPPDATA%\WinForge\Snapshots\Snap_<timestamp>\rollback_manifest.json`
- Exported PC blueprints: `%LOCALAPPDATA%\WinForge\Blueprints\WinForge_Blueprint_<timestamp>.json` (or custom path supplied to `blueprint export`)

## Erasure
You can delete any stored snapshots or exported blueprint files at any time via Windows Explorer or PowerShell (`Remove-Item -Recurse "$env:LOCALAPPDATA\WinForge"`).
