use std::cell::RefCell;
use std::collections::HashMap;

use winforge::cli::{parse_args, Action};
use winforge::model::{ExecOutput, FocusCommand, RuleStatus, SystemTelemetry};
use winforge::rules::catalog_rules;
use winforge::system_ops::SystemOps;
use winforge::workflow::{audit_all_rules, execute_action, select_rules};

struct FakeOps {
    reg_values: RefCell<HashMap<(String, String), String>>,
    is_admin: bool,
    commands_run: RefCell<Vec<(String, Vec<String>)>>,
    telemetry: SystemTelemetry,
}

impl FakeOps {
    fn new(is_admin: bool, ram_total_mb: u64, storage_type: &str, gpu_name: &str) -> Self {
        let mut reg = HashMap::new();
        reg.insert(
            (r"HKLM\SYSTEM\CurrentControlSet\Services\BITS".into(), "Start".into()),
            "3".into(),
        );
        reg.insert(
            (r"HKLM\SYSTEM\CurrentControlSet\Services\Ndu".into(), "Start".into()),
            "2".into(),
        );
        Self {
            reg_values: RefCell::new(reg),
            is_admin,
            commands_run: RefCell::new(Vec::new()),
            telemetry: SystemTelemetry {
                os_caption: "Microsoft Windows 11 Pro".into(),
                cpu_name: "Generic x64 CPU".into(),
                gpu_name: gpu_name.into(),
                storage_type: storage_type.into(),
                form_factor: "Desktop".into(),
                ram_total_mb,
                ram_free_mb: ram_total_mb / 2,
                cpu_pct: 5,
                running_services: 62,
                memory_compression: true,
                sysmain_running: true,
                protected_active: 5,
                protected_summary: "SysMain, mpssvc, WlanSvc, Audiosrv".into(),
                is_admin,
            },
        }
    }
}

impl SystemOps for FakeOps {
    fn is_admin(&self) -> bool {
        self.is_admin
    }

    fn read_reg_value(&self, hive_path: &str, name: &str) -> Option<String> {
        self.reg_values
            .borrow()
            .get(&(hive_path.to_string(), name.to_string()))
            .cloned()
    }

    fn write_reg_value(&self, hive_path: &str, name: &str, _val_type: &str, value: &str) -> Result<(), String> {
        self.commands_run
            .borrow_mut()
            .push(("reg_write".into(), vec![hive_path.into(), name.into(), value.into()]));
        self.reg_values
            .borrow_mut()
            .insert((hive_path.to_string(), name.to_string()), value.to_string());
        Ok(())
    }

    fn run_program(&self, program: &str, args: &[String]) -> Result<ExecOutput, String> {
        self.commands_run
            .borrow_mut()
            .push((program.to_string(), args.to_vec()));
        if program.ends_with("wgpro.exe") {
            return Ok(ExecOutput::ok(r#"[{"name":"7-Zip","id":"7zip.7zip","version":"24.09","available":"","source":"winget"}]"#));
        }
        Ok(ExecOutput::ok("SUCCESS"))
    }

    fn read_telemetry(&self) -> Result<SystemTelemetry, String> {
        Ok(self.telemetry.clone())
    }
}

#[test]
fn parses_all_winforge_subcommands_cleanly() {
    assert!(matches!(parse_args(&["status".into(), "--json".into()]).unwrap(), Action::Status { json: true }));
    assert!(matches!(parse_args(&["audit".into(), "--json".into()]).unwrap(), Action::Audit { json: true }));
    assert!(matches!(parse_args(&["doctor".into(), "--json".into()]).unwrap(), Action::Doctor { json: true }));
    assert!(matches!(
        parse_args(&["apply".into(), "mem.ndu_off,svc.bits_manual".into(), "--dry-run".into()]).unwrap(),
        Action::Apply { ref target, dry_run: true, .. } if target == "mem.ndu_off,svc.bits_manual"
    ));
    assert!(matches!(
        parse_args(&["apply".into(), "--preset".into(), "recommended".into(), "--dry-run".into()]).unwrap(),
        Action::Apply { ref target, dry_run: true, .. } if target == "preset:recommended"
    ));
    assert!(matches!(
        parse_args(&["rollback".into(), "--snapshot".into(), "snap.json".into()]).unwrap(),
        Action::Rollback { ref manifest_path } if manifest_path == "snap.json"
    ));
    assert!(matches!(
        parse_args(&["focus".into(), "on".into()]).unwrap(),
        Action::Focus(FocusCommand::On)
    ));
    assert!(matches!(
        parse_args(&["blueprint".into(), "diff".into(), "pc.json".into()]).unwrap(),
        Action::BlueprintDiff { ref path } if path == "pc.json"
    ));
    assert!(parse_args(&["apply".into(), "all\nrm".into()]).is_err());
}

#[test]
fn hardware_adaptive_preset_skips_hdd_and_igpu_tweaks_on_modern_nvme_rtx_desktop() {
    let modern_desktop = FakeOps::new(false, 32768, "SSD", "NVIDIA GeForce RTX 4070");
    let rec = select_rules(&modern_desktop, "preset:recommended").unwrap();
    assert!(rec.iter().any(|r| r.id == "mem.ndu_off"));
    assert!(!rec.iter().any(|r| r.id == "mem.prefetch_off"));
    assert!(!rec.iter().any(|r| r.id == "gpu.hags_off"));

    let lean_laptop = FakeOps::new(false, 4096, "HDD", "Intel(R) HD Graphics 5500");
    let rec_lean = select_rules(&lean_laptop, "preset:recommended").unwrap();
    assert!(rec_lean.iter().any(|r| r.id == "mem.prefetch_off"));
    assert!(rec_lean.iter().any(|r| r.id == "gpu.hags_off"));
}

#[test]
fn audit_detects_applied_drifted_and_missing_states() {
    let ops = FakeOps::new(false, 16384, "SSD", "AMD Radeon RX 7800");
    let results = audit_all_rules(&ops);
    assert!(results.len() >= 26);

    let bits = results.iter().find(|r| r.rule.id == "svc.bits_manual").unwrap();
    assert_eq!(bits.status, RuleStatus::Applied);

    let ndu = results.iter().find(|r| r.rule.id == "mem.ndu_off").unwrap();
    assert_eq!(ndu.status, RuleStatus::Drifted);
    assert_eq!(ndu.actual.as_deref(), Some("2"));
}

#[test]
fn protected_rules_exclude_critical_system_and_licensing_services() {
    let rules = catalog_rules();
    assert!(!rules.iter().any(|r| r.id.contains("sysmain") || r.id.contains("crypkey") || r.id.contains("audiosrv")));
}

#[test]
fn apply_requires_admin_unless_dry_run_and_creates_atomic_batch_snapshot() {
    let non_admin = FakeOps::new(false, 8192, "SSD", "Intel UHD");
    let err = execute_action(
        Action::Apply {
            target: "mem.ndu_off".into(),
            dry_run: false,
            backup_dir: None,
        },
        &non_admin,
    )
    .unwrap_err();
    assert!(err.to_lowercase().contains("administrator"));

    let bk_dir = std::env::temp_dir().join("winforge_tdd_bk_universal");
    let _ = std::fs::remove_dir_all(&bk_dir);
    let admin = FakeOps::new(true, 8192, "SSD", "Intel UHD");
    let code = execute_action(
        Action::Apply {
            target: "mem.ndu_off,svc.diagtrack_off".into(),
            dry_run: false,
            backup_dir: Some(bk_dir.to_string_lossy().into_owned()),
        },
        &admin,
    )
    .unwrap();
    assert_eq!(code, 0);
    assert_eq!(
        admin.read_reg_value(r"HKLM\SYSTEM\CurrentControlSet\Services\Ndu", "Start").as_deref(),
        Some("4")
    );

    let snap_file = bk_dir.join("rollback_manifest.json");
    let rb_code = execute_action(
        Action::Rollback {
            manifest_path: snap_file.to_string_lossy().into_owned(),
        },
        &admin,
    )
    .unwrap();
    assert_eq!(rb_code, 0);
    assert_eq!(
        admin.read_reg_value(r"HKLM\SYSTEM\CurrentControlSet\Services\Ndu", "Start").as_deref(),
        Some("2")
    );
    let _ = std::fs::remove_dir_all(&bk_dir);
}

#[test]
fn exports_and_diffs_unified_pc_blueprint_json() {
    let ops = FakeOps::new(true, 16384, "SSD", "NVIDIA RTX");
    let out_file = std::env::temp_dir().join("winforge_tdd_blueprint_v11.json");
    let _ = std::fs::remove_file(&out_file);
    let code = execute_action(
        Action::BlueprintExport {
            path: out_file.to_string_lossy().into_owned(),
        },
        &ops,
    )
    .unwrap();
    assert_eq!(code, 0);
    let content = std::fs::read_to_string(&out_file).unwrap();
    assert!(content.contains("\"storage_type\":\"SSD\""));
    assert!(content.contains("\"mem.ndu_off\""));
    assert!(content.contains("\"7zip.7zip\""));
    assert_eq!(
        execute_action(
            Action::BlueprintDiff {
                path: out_file.to_string_lossy().into_owned(),
            },
            &ops,
        )
        .unwrap(),
        0
    );
    let _ = std::fs::remove_file(&out_file);
}
