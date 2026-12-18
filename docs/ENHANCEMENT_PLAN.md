# WinForge Control Center — Universal Architecture & Enhancement Spec (`v1.1.0`)

**Target Suite:** `WinForge_Control_Center/` & GitHub Release Repo `WinForge-GitHub/`  
**Design Principles:** Universal across all Windows 10/11 PCs (hardware auto-detection), zero-dependency Rust `std` (`0` crates, `0` `.unwrap()` in production), Reversible Snapshots First (`rollback_manifest.json`), Dynamic Protected Service Guard, Compact `1366x768` Win10 Colourful Box UI, WCAG Keyboard/Focus Accessibility, Offline Privacy Guarantee.

---

## 1. Universal Hardware-Adaptive Engine (`cli/`)
1. **Runtime Hardware & Service Probing (`model.rs`, `system_ops.rs`):**
   - Automatically detects `os_caption`, `cpu_name`, `gpu_name`, `storage_type` (`SSD` / `HDD` / `Unknown`), `form_factor` (`Laptop` / `Desktop`), RAM tier, CPU %, running service count, and whichever essential services are actually installed & active (`SysMain`, `mpssvc`, `WlanSvc`, `Audiosrv`, `EventLog`, `Everything`, `ClickToRunSvc`, etc.).
2. **Scope-Tagged Rule Catalog & Presets (`rules.rs`, `workflow.rs`):**
   - 26 reversible rules categorized by `RuleScope`: `Universal`, `LowRamOrHdd` (`<= 6 GB` RAM or `HDD`), and `IntegratedGpu` (legacy integrated Intel GPU, excluding dedicated RTX/RX GPUs).
   - Presets: `recommended` (Auto-Fit for detected hardware), `universal_safe` (all Windows 10/11 PCs), `low_ram_hdd`, `privacy_max`, `services_lean`, `kernel_power`, and `all`.
3. **Atomic Batching, Rollback & Blueprint Drift:**
   - Comma-separated multi-rule `apply` in one `rollback_manifest.json`, `rollback [--snapshot] <manifest.json>`, `blueprint export`, `blueprint diff`, and `doctor --json`.
   - Strict `HKLM\`/`HKCU\` allowlist, exact `reg.exe query` token matching, and `CREATE_NO_WINDOW` subprocess suppression.

---

## 2. Flask Service & Desktop UI (`gui/`)
1. **Atomic Batch `/api/apply`, `/api/doctor`, `/api/stream` SSE, `/api/snapshots/inspect`, `/api/blueprint/download`:** Bind strictly to `127.0.0.1` with `Cache-Control: no-store` and strict regex/path guards.
2. **Win10 Colourful Box UI & Accessibility:** Live hardware header chip, per-rule `Auto-Fit` vs `Optional Here` badges, `100dvh`, `tabular-nums`, `prefers-reduced-motion`, modal focus restoration, and `Escape` / `/` keyboard shortcuts.

---

## 3. Repository Hygiene & GitHub Readiness (`WinForge-GitHub/`)
- Clean Git repository with zero committed `.exe`, `target/`, `.venv/`, or caches; CI (`ci.yml`), automated Windows release bundler (`release.yml`), `check_docs.py`, `LICENSE`, `PRIVACY.md`, `SECURITY.md`, `CONTRIBUTING.md`, `CHANGELOG.md`, and `scripts/build_release.ps1`.
