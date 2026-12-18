# Contributing to WinForge Control Center

## Development Setup
1. Rust toolchain (1.75+) with `clippy` and `rustfmt`.
2. Python 3.11+ with dependencies from `gui/requirements.txt`.
3. Node.js 20+ (optional, used to run `node --check gui/static/app.js`).

## Quality Gates Before Opening a PR
```powershell
cd cli
cargo test
cargo clippy --all-targets -- -D warnings
cd ..\gui
python -m pytest -v
cd ..
node --check gui\static\app.js
python docs\check_docs.py
```

## Engineering Rules
- Keep Rust CLI production code pure `std` (`0` external crates, `0` `.unwrap()` calls).
- Never mutate registry settings without writing a pre-change `rollback_manifest.json` first.
- Never add rules targeting `SysMain`, `Crypkey License`, `NetworkX`, `hasplms`, or core audio/network drivers.
