# Security Policy

## Safety Boundaries Enforced in Code
1. **Reversibility Before Mutation:** Every elevated `apply` run writes `rollback_manifest.json` containing the pre-change registry value (`__MISSING__` if absent) before calling `reg.exe add`.
2. **Hardware-Adaptive Guard:** Storage-sensitive or legacy GPU rules (`Low-RAM / HDD`, `Integrated GPU`) are never forced into the `recommended` preset on modern high-RAM NVMe SSD or discrete GPU PCs.
3. **Registry Hive Allowlist:** Registry queries, writes, and deletes reject any hive path outside `HKLM\` and `HKCU\` and reject null bytes or newline control characters.
4. **Protected Essential Services:** Critical OS and optional installed services (`SysMain`, firewall, Wi-Fi, audio, `EventLog`, `Everything`, `ClickToRunSvc`, and hardware/software licensing services) are dynamically detected and untouched by tweak rules and Focus Mode.
5. **No Shell String Interpolation:** Rust executes child binaries directly via `std::process::Command::new` argv arrays without `cmd /c`. Flask validates rule IDs against `^[A-Za-z0-9_.\-]+$` and sets `Cache-Control: no-store` on `/api/*`.

## Reporting a Vulnerability
Open a private advisory via GitHub Security Advisories or document minimal reproduction details without posting live registry credentials.
