# Audit — WinForge Control Center

**Repository:** https://github.com/drsamonline/WinForge
**Audit date:** 2026-12-18
**Version audited:** 1.1.0
**Auditor:** static analysis + test execution where the toolchain allowed

## How this audit was run

| Check | Tool | Result |
| --- | --- | --- |
| Repository cloned from GitHub and compared with the delivered archive | `git clone` | matches |
| All JSON config and data files parsed | `python json.load` | all files parsed, 0 invalid |
| Python byte-compiled | `python -m py_compile` | no syntax errors |
| Python linted | `ruff check` (default rules) | clean after autofix |
| Python test suite | `pytest gui/tests` | 1 passed |
| Workflow YAML parsed | `yaml.safe_load` | all workflows valid |
| Repository's own doc guard | `docs/check_docs.py` | passes |
| Rust compiled / tested | `cargo test` | **not run** |
| .NET compiled / tested | `dotnet build` / `dotnet test` | **not run** |

### What could not be verified here, and why

The audit ran on Linux with no Rust toolchain, no .NET SDK and no C compiler, and the
sandbox cannot reach `static.rust-lang.org` or `dot.net`. So:

- **No `cargo build`, `cargo test`, `cargo clippy` or `dotnet build` was executed.** Any statement
  below about Rust or C# behaviour comes from reading the code, not from running it.
- **No Windows behaviour was observed.** WPF windows, `winpeshl.ini`, registry writes, WMI
  queries and `winget`/`officec2rclient` interactions are all outside what this environment can run.
- The first GitHub Actions run on `windows-latest` is the real proof for anything compiled.

Where a claim rests on reading code rather than running it, the finding says so.

## Verified findings

- `python -m pytest gui/tests` — **1 passed**.
- `python docs/check_docs.py` — 14 required files present, all links resolve.
- `ruff check` — 10 findings, all mechanical (import order). Autofixed; suite still green.
- `scripts/build_release.ps1` carried the hardcoded `G:\Users\Admin\.rustup` and
  `C:\Tools\llvm-mingw` paths. The `Test-Path` guard meant it degraded rather than crashed on
  another machine, but the PATH rewrite was dead code there. Replaced with `Get-Command`
  detection plus an `$env:LLVM_MINGW_BIN` override.
- The README's two strongest claims hold up under inspection: no `.unwrap()`/`.expect()`/`panic!`
  anywhere under `cli/`, and the GUI is `#![windows_subsystem = "windows"]` with an Edge `--app`
  launch, so there is no console window.

## Observations from reading the code

- **6 Rust test functions** for 26 reversible rules. The rule engine is data-driven
  (`rules.rs`), which is good, but a test per rule class rather than per rule means a new rule can
  ship unverified.
- **Reversibility is the core promise and the weakest evidence.** 26 rules that change the system
  need a snapshot/rollback test that applies every rule, rolls back, and compares a captured
  registry and service state before and after.
- Hardware profiling decides which rules apply. A wrong classification (SSD vs HDD, laptop vs
  desktop) silently changes what gets applied, with no visible "why this rule" explanation.

## Risks worth tracking

1. **A rule that cannot be rolled back is worse than a rule that was never applied.** The
   snapshot/rollback pair is the safety net; it needs the strongest tests.
2. **Hardware misclassification** changes behaviour silently. Surface the detected profile in the
   UI and in `--json` output so a user can see why a rule fired.
3. **Overlap with two other repos.** `ULTIMATE-WINDOWS-OPTIMIZER` is a documented, reversible
   Windows 10/11 debloat and performance toolkit; `trestle` and `savehorse` are Windows maintenance
   workspaces. Three implementations of "apply reversible Windows tweaks" is a maintenance tax.

## Changed in this pass

- Import order modernised across `gui/` (ruff autofix).
- `scripts/build_release.ps1`: hardcoded toolchain paths replaced with portable detection.
- Added `docs/AUDIT.md` and `docs/PLAN.md`.

## Not verified — test these on Windows

1. `cargo test` and `cargo clippy --all-targets -- -D warnings` on Windows.
2. Apply all 26 rules on a VM, snapshot, roll back, and diff the captured state.
3. Confirm no console window appears when launching `WinForge_GUI.exe` from Explorer.
4. Verify hardware detection on one SSD desktop, one HDD laptop and one VM.

