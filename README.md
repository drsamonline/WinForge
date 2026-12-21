<div align="center">

<h1>WinForge Control Center</h1>

<p><strong>Universal Hardware-Adaptive Rust CLI + Zero-Console Windows 10/11 Flask GUI</strong><br />
Auto-detects CPU, GPU, SSD/HDD, RAM tier &amp; laptop/desktop profile on any PC to apply reversible tweaks, Focus Mode, Snapshot Rollback, and portable PC Blueprints.</p>

<p>
  <img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011-0078D7?style=for-the-badge&logo=windows&logoColor=white" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/Rust-CLI%20(0%20Crates)-CE422B?style=for-the-badge&logo=rust&logoColor=white" alt="Rust Zero Dependencies" />
  <img src="https://img.shields.io/badge/Python-Flask%203.x%20GUI-107C10?style=for-the-badge&logo=flask&logoColor=white" alt="Flask GUI" />
  <img src="https://img.shields.io/badge/Offline-Zero%20Telemetry-744DA9?style=for-the-badge" alt="100% Offline" />
  <img src="https://img.shields.io/badge/License-MIT-CA5010?style=for-the-badge" alt="MIT License" />
</p>

</div>

---

## Universal Hardware-Adaptive Architecture

- **Pure-`std` Rust CLI (`winforge.exe`):** Compiles with **0 external crates** and **0 `.unwrap()` calls** in production paths.
- **Zero-Console Desktop GUI (`WinForge_GUI.exe`):** Uses `#![windows_subsystem = "windows"]` + Chromium/Edge `--app` mode for a clean desktop interface without background console windows.
- **Automatic Hardware Profiling on Any Windows PC:** At runtime, WinForge detects OS edition, CPU, GPU vendor/model, `SSD` vs `HDD`, `Laptop` vs `Desktop`, RAM capacity, and essential running services.
- **26 Reversible Rules Tagged by Hardware Scope:**
  - `Universal` — Safe & beneficial across all Windows 10/11 laptops and desktops (NVMe SSDs, multi-core workstations, modern GPUs).
  - `Low-RAM / HDD` — Recommended only when physical RAM `<= 6 GB` or the OS volume is an `HDD` (shown as *Optional Here* on modern high-RAM SSD PCs).
  - `Integrated GPU` — Targets legacy integrated Intel GPUs cleanly while leaving dedicated NVIDIA/AMD graphics untouched.
- **Atomic Pre-Change Snapshots & Inspector:** Every elevated `apply` writes `rollback_manifest.json` (`%LOCALAPPDATA%\WinForge\Snapshots`) *before* editing any registry key, with GUI entry inspection before restore.
- **Dynamic Protected Essentials & Focus Mode:** Pauses only idle updaters (`DoSvc`, `UsoSvc`) while leaving installed system and licensing essentials (`SysMain`, firewall, Wi-Fi, audio, `EventLog`, `Everything`, Office, hardware DRM services) untouched.
- **Live SSE Telemetry & Blueprint Diff/Export:** Streams real measured RAM, CPU, hardware profile, and service counts every 3 seconds over `127.0.0.1`, exports portable PC Blueprint JSON (`blueprint export`), and flags post-update drift (`blueprint diff`).

---

## Architecture

```mermaid
flowchart LR
    User["User (CLI / Desktop)"] --> CLI["cli/winforge.exe (Pure Rust std)"]
    User --> Launcher["gui/WinForge_GUI.exe (No-Console Win32)"]
    Launcher -->|CREATE_NO_WINDOW| Flask["gui/app.py (Flask + SSE on 127.0.0.1)"]
    CLI -->|Hardware Probe| WMI["CPU / GPU / SSD-HDD / Battery"]
    Flask -->|Atomic Batch & Doctor JSON| CLI
    CLI -->|Snapshot + Allowlist Guard| Reg["reg.exe / sc.exe (HKLM / HKCU Only)"]
    CLI -->|Optional Inventory| WgPro["wgpro.exe / winget"]
```

---

## Quick Start

### 1. Build Locally
```powershell
# Compile release winforge.exe & WinForge_GUI.exe into dist/WinForge_Control_Center

<!-- visual:start -->
<p align="center">
  <img src="assets/readme/card.svg" alt="WinForge: Universal Hardware-Adaptive Rust CLI + Zero-Console Windows 10/11 Flask GUI Auto-detects CPU, GPU, SSD/HDD, RAM tier &amp; laptop/desktop profile on any PC to apply reversible tweaks, Focus Mode, Snapshot Rollback, and portable PC Blueprints." width="100%">
</p>
<!-- visual:end -->
.\scripts\build_release.ps1 -OutDir dist

# Set up Flask GUI virtualenv cleanly
python -m venv gui\.venv
.\gui\.venv\Scripts\pip.exe install -r gui\requirements.txt

# Launch Desktop GUI
.\dist\WinForge_Control_Center\gui\WinForge_GUI.exe
```

### 2. CLI Commands
```powershell
winforge status [--json]                             # Live OS, CPU/GPU, SSD/HDD & guard telemetry
winforge audit [--json]                              # Hardware-aware audit across all 26 rules
winforge apply --preset recommended --dry-run        # Preview tweaks fitted automatically to this PC
winforge apply --preset universal_safe --dry-run     # Preview rules safe for any Windows 10/11 PC
winforge apply mem.ndu_off,svc.bits_manual --dry-run # Multi-rule dry-run preview without admin
winforge rollback --snapshot rollback_manifest.json  # Restore exact pre-change registry values
winforge focus <on|off|status>                       # Pause idle DoSvc/UsoSvc safely
winforge blueprint export pc_blueprint.json          # Unified telemetry + rules + package inventory
winforge blueprint diff pc_blueprint.json            # Detect post-update drift vs saved blueprint
winforge doctor [--json]                             # Verify tools, elevation, hardware & protection
```

---

## Documentation & Policies
- [Exhaustive Enhancement Plan](docs/ENHANCEMENT_PLAN.md)
- [Privacy Policy](PRIVACY.md) — strict zero-network, localhost-only posture & local snapshot erasure
- [Security Policy](SECURITY.md) — HKLM/HKCU allowlists, dynamic service protection, input sanitization
- [Contributing Guide](CONTRIBUTING.md)
- [Changelog](CHANGELOG.md)
- [MIT License](LICENSE)