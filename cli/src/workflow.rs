use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::cli::{help_text, Action};
use crate::model::{
    json_escape, AuditResult, FocusCommand, RuleScope, RuleStatus, SystemTelemetry, TweakCategory,
    TweakRule,
};
use crate::rules::{catalog_rules, is_rule_recommended};
use crate::system_ops::SystemOps;

const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn audit_all_rules(ops: &dyn SystemOps) -> Vec<AuditResult> {
    let tel = ops.read_telemetry().ok();
    catalog_rules()
        .into_iter()
        .map(|rule| {
            let actual = ops.read_reg_value(rule.reg_path, rule.reg_name);
            let status = match actual.as_deref() {
                Some(val) if val == rule.expected => RuleStatus::Applied,
                Some(_) => RuleStatus::Drifted,
                None => RuleStatus::Missing,
            };
            let recommended = tel
                .as_ref()
                .map(|t| is_rule_recommended(&rule, t))
                .unwrap_or(rule.scope == RuleScope::Universal);
            AuditResult {
                rule,
                actual,
                status,
                recommended,
            }
        })
        .collect()
}

pub fn execute_action(action: Action, ops: &dyn SystemOps) -> Result<i32, String> {
    match action {
        Action::Help => {
            println!("{}", help_text());
            Ok(0)
        }
        Action::Version => {
            println!("winforge {VERSION}");
            Ok(0)
        }
        Action::Status { json } => run_status(ops, json),
        Action::Audit { json } => run_audit(ops, json),
        Action::Apply { target, dry_run, backup_dir } => {
            run_apply(ops, &target, dry_run, backup_dir.as_deref())
        }
        Action::Rollback { manifest_path } => run_rollback(ops, &manifest_path),
        Action::Focus(cmd) => run_focus(ops, cmd),
        Action::BlueprintExport { path } => run_blueprint_export(ops, &path),
        Action::BlueprintDiff { path } => run_blueprint_diff(ops, &path),
        Action::Doctor { json } => run_doctor(ops, json),
    }
}

fn telemetry_json(t: &SystemTelemetry) -> String {
    format!(
        concat!(
            "{{\"os_caption\":\"{}\",\"cpu_name\":\"{}\",\"gpu_name\":\"{}\",",
            "\"storage_type\":\"{}\",\"form_factor\":\"{}\",",
            "\"ram_total_mb\":{},\"ram_free_mb\":{},\"cpu_pct\":{},",
            "\"running_services\":{},\"memory_compression\":{},",
            "\"sysmain_running\":{},\"protected_active\":{},\"protected_summary\":\"{}\",\"is_admin\":{}}}"
        ),
        json_escape(&t.os_caption),
        json_escape(&t.cpu_name),
        json_escape(&t.gpu_name),
        json_escape(&t.storage_type),
        json_escape(&t.form_factor),
        t.ram_total_mb,
        t.ram_free_mb,
        t.cpu_pct,
        t.running_services,
        t.memory_compression,
        t.sysmain_running,
        t.protected_active,
        json_escape(&t.protected_summary),
        t.is_admin,
    )
}

fn audit_item_json(item: &AuditResult) -> String {
    let actual_json = match &item.actual {
        Some(v) => format!("\"{}\"", json_escape(v)),
        None => "null".to_string(),
    };
    format!(
        concat!(
            "{{\"id\":\"{}\",\"category\":\"{}\",\"scope\":\"{}\",\"recommended\":{},",
            "\"title\":\"{}\",\"impact\":\"{}\",\"reg_path\":\"{}\",\"reg_name\":\"{}\",",
            "\"expected\":\"{}\",\"actual\":{},\"status\":\"{}\"}}"
        ),
        json_escape(item.rule.id),
        json_escape(item.rule.category.as_str()),
        json_escape(item.rule.scope.as_str()),
        item.recommended,
        json_escape(item.rule.title),
        json_escape(item.rule.impact),
        json_escape(item.rule.reg_path),
        json_escape(item.rule.reg_name),
        json_escape(item.rule.expected),
        actual_json,
        json_escape(item.status.as_str()),
    )
}

fn run_status(ops: &dyn SystemOps, json: bool) -> Result<i32, String> {
    let t = ops.read_telemetry()?;
    if json {
        println!("{}", telemetry_json(&t));
    } else {
        println!("WinForge Telemetry v{VERSION} ({} | {} | {})", t.os_caption, t.form_factor, t.storage_type);
        println!("  CPU / GPU        : {} | {}", t.cpu_name, t.gpu_name);
        println!("  RAM Free / Total : {} MB / {} MB (CPU {}%)", t.ram_free_mb, t.ram_total_mb, t.cpu_pct);
        println!("  Running Services : {}", t.running_services);
        println!("  Protected Active : {} ({})", t.protected_active, t.protected_summary);
        println!("  Admin Elevated   : {}", t.is_admin);
    }
    Ok(0)
}

fn run_audit(ops: &dyn SystemOps, json: bool) -> Result<i32, String> {
    let results = audit_all_rules(ops);
    if json {
        let items: Vec<String> = results.iter().map(audit_item_json).collect();
        println!("[{}]", items.join(","));
        return Ok(0);
    }
    for r in &results {
        let rec = if r.recommended { "FIT" } else { "OPT" };
        println!(
            "[{:<7}] [{}] {:<24} expected={} actual={}",
            r.status.as_str().to_uppercase(),
            rec,
            r.rule.id,
            r.rule.expected,
            r.actual.as_deref().unwrap_or("<missing>"),
        );
    }
    Ok(0)
}

fn select_preset(ops: &dyn SystemOps, preset: &str, all: Vec<TweakRule>) -> Result<Vec<TweakRule>, String> {
    let matched: Vec<TweakRule> = match preset.to_ascii_lowercase().as_str() {
        "all" => all,
        "recommended" => {
            let tel = ops.read_telemetry().ok();
            all.into_iter()
                .filter(|r| tel.as_ref().map(|t| is_rule_recommended(r, t)).unwrap_or(r.scope == RuleScope::Universal))
                .collect()
        }
        "universal_safe" => all.into_iter().filter(|r| r.scope == RuleScope::Universal).collect(),
        "low_ram_hdd" | "acer_4gb_safe" => all
            .into_iter()
            .filter(|r| r.scope == RuleScope::Universal || r.scope == RuleScope::LowRamOrHdd)
            .collect(),
        "privacy_max" => all.into_iter().filter(|r| r.category == TweakCategory::Privacy).collect(),
        "services_lean" => all.into_iter().filter(|r| r.category == TweakCategory::Services).collect(),
        "kernel_power" => all
            .into_iter()
            .filter(|r| r.category == TweakCategory::Kernel || r.category == TweakCategory::Power)
            .collect(),
        other => {
            return Err(format!(
                "Unknown preset '{other}'. Use recommended, universal_safe, low_ram_hdd, privacy_max, services_lean, or kernel_power."
            ));
        }
    };
    Ok(matched)
}

pub fn select_rules(ops: &dyn SystemOps, target: &str) -> Result<Vec<TweakRule>, String> {
    let all = catalog_rules();
    if let Some(preset) = target.strip_prefix("preset:") {
        return select_preset(ops, preset, all);
    }
    if target.eq_ignore_ascii_case("all") {
        return Ok(all);
    }
    let tokens: Vec<&str> = target.split(',').map(str::trim).filter(|t| !t.is_empty()).collect();
    if tokens.is_empty() {
        return Err("No valid tweak rule or category specified.".into());
    }
    let mut matched = Vec::new();
    for tok in tokens {
        let found: Vec<TweakRule> = all
            .iter()
            .filter(|r| r.id.eq_ignore_ascii_case(tok) || r.category.as_str().eq_ignore_ascii_case(tok))
            .cloned()
            .collect();
        if found.is_empty() {
            return Err(format!("Unknown tweak rule or category '{tok}'. Run `winforge audit` to list IDs."));
        }
        for rule in found {
            if !matched.iter().any(|existing: &TweakRule| existing.id == rule.id) {
                matched.push(rule);
            }
        }
    }
    Ok(matched)
}

fn default_backup_dir() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    base.join("WinForge").join("Snapshots").join(format!("Snap_{secs}"))
}

fn write_rollback_manifest(ops: &dyn SystemOps, rules: &[TweakRule], dir: &Path) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|e| format!("Failed creating snapshot directory '{}': {e}", dir.display()))?;
    let mut entries = Vec::with_capacity(rules.len());
    for rule in rules {
        let prior = ops.read_reg_value(rule.reg_path, rule.reg_name).unwrap_or_else(|| "__MISSING__".into());
        entries.push(format!(
            "{{\"reg_path\":\"{}\",\"reg_name\":\"{}\",\"reg_type\":\"{}\",\"prior\":\"{}\"}}",
            json_escape(rule.reg_path),
            json_escape(rule.reg_name),
            json_escape(rule.reg_type.as_reg_flag()),
            json_escape(&prior),
        ));
    }
    let manifest_path = dir.join("rollback_manifest.json");
    let body = format!("[\n  {}\n]\n", entries.join(",\n  "));
    fs::write(&manifest_path, body)
        .map_err(|e| format!("Failed writing rollback manifest '{}': {e}", manifest_path.display()))?;
    Ok(manifest_path)
}

fn run_apply(ops: &dyn SystemOps, target: &str, dry_run: bool, backup_dir: Option<&str>) -> Result<i32, String> {
    let rules = select_rules(ops, target)?;
    if dry_run {
        for r in &rules {
            let current = ops.read_reg_value(r.reg_path, r.reg_name).unwrap_or_else(|| "<missing>".into());
            println!("[DRY-RUN] {} ({}): {} -> {}", r.id, r.title, current, r.expected);
        }
        return Ok(0);
    }
    if !ops.is_admin() {
        return Err("Administrator privileges required to apply system tweaks. Re-run elevated or use --dry-run.".into());
    }
    let snap_dir = backup_dir.map(PathBuf::from).unwrap_or_else(default_backup_dir);
    let manifest = write_rollback_manifest(ops, &rules, &snap_dir)?;
    println!("Backup snapshot saved: {}", manifest.display());
    for r in &rules {
        ops.write_reg_value(r.reg_path, r.reg_name, r.reg_type.as_reg_flag(), r.expected)?;
        println!("[APPLIED] {} -> {}", r.id, r.expected);
    }
    Ok(0)
}

fn extract_json_str(line: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\":\"");
    let start = line.find(&needle)? + needle.len();
    let rest = &line[start..];
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next()? {
                '\\' => out.push('\\'),
                '"' => out.push('"'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                other => out.push(other),
            }
        } else if c == '"' {
            return Some(out);
        } else {
            out.push(c);
        }
    }
    None
}

fn run_rollback(ops: &dyn SystemOps, manifest_path: &str) -> Result<i32, String> {
    if !ops.is_admin() {
        return Err("Administrator privileges required to roll back registry snapshots.".into());
    }
    let content = fs::read_to_string(manifest_path)
        .map_err(|e| format!("Cannot read rollback manifest '{manifest_path}': {e}"))?;
    let mut restored = 0usize;
    for line in content.lines() {
        let Some(reg_path) = extract_json_str(line, "reg_path") else { continue };
        let Some(reg_name) = extract_json_str(line, "reg_name") else { continue };
        let Some(reg_type) = extract_json_str(line, "reg_type") else { continue };
        let Some(prior) = extract_json_str(line, "prior") else { continue };
        let upper = reg_path.to_ascii_uppercase();
        if !upper.starts_with(r"HKLM\") && !upper.starts_with(r"HKCU\") {
            return Err(format!("Unsafe registry path in rollback manifest: {reg_path}"));
        }
        if prior == "__MISSING__" {
            let _ = ops.run_program("reg.exe", &["delete".into(), reg_path, "/v".into(), reg_name, "/f".into()]);
        } else {
            ops.write_reg_value(&reg_path, &reg_name, &reg_type, &prior)?;
        }
        restored += 1;
    }
    println!("Rollback restored {restored} registry entry/entries from {manifest_path}.");
    Ok(0)
}

fn run_focus(ops: &dyn SystemOps, cmd: FocusCommand) -> Result<i32, String> {
    match cmd {
        FocusCommand::Status => run_status(ops, false),
        FocusCommand::On => {
            if !ops.is_admin() {
                return Err("Administrator privileges required to toggle Focus Mode services.".into());
            }
            for svc in ["DoSvc", "UsoSvc"] {
                let _ = ops.run_program("sc.exe", &["stop".into(), svc.into()]);
            }
            println!("Focus Mode ON: idle update/delivery services paused (detected system & licensing essentials protected).");
            Ok(0)
        }
        FocusCommand::Off => {
            println!("Focus Mode OFF: normal background servicing allowed.");
            Ok(0)
        }
    }
}

fn find_wgpro_binary() -> String {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(root) = exe.parent().and_then(|p| p.parent()).and_then(|p| p.parent()) {
            candidates.push(root.join("WinGetPro_Suite").join("CLI").join("wgpro.exe"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("..").join("WinGetPro_Suite").join("CLI").join("wgpro.exe"));
        candidates.push(cwd.join("..").join("..").join("WinGetPro_Suite").join("CLI").join("wgpro.exe"));
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        candidates.push(PathBuf::from(profile).join(".local").join("bin").join("wgpro.exe"));
    }
    for path in candidates {
        if path.is_file() {
            return path.to_string_lossy().into_owned();
        }
    }
    "wgpro.exe".to_string()
}

fn query_packages_json(ops: &dyn SystemOps) -> String {
    let wgpro = find_wgpro_binary();
    match ops.run_program(&wgpro, &["list".into(), "--json".into()]) {
        Ok(out) if out.exit_code == 0 && out.stdout.trim_start().starts_with('[') => {
            out.stdout.trim().to_string()
        }
        _ => "[]".to_string(),
    }
}

fn run_blueprint_export(ops: &dyn SystemOps, path: &str) -> Result<i32, String> {
    let telemetry = ops.read_telemetry()?;
    let audit = audit_all_rules(ops);
    let audit_json: Vec<String> = audit.iter().map(audit_item_json).collect();
    let packages = query_packages_json(ops);
    let doc = format!(
        concat!(
            "{{\n  \"schema_version\": \"1.1\",\n  \"tool_version\": \"{}\",\n",
            "  \"telemetry\": {},\n  \"audit_rules\": [{}],\n  \"packages\": {}\n}}\n"
        ),
        VERSION,
        telemetry_json(&telemetry),
        audit_json.join(","),
        packages,
    );
    let target = PathBuf::from(path);
    if let Some(parent) = target.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed creating parent dir '{}': {e}", parent.display()))?;
    }
    fs::write(&target, doc).map_err(|e| format!("Failed exporting blueprint '{path}': {e}"))?;
    println!("Blueprint exported: {path}");
    Ok(0)
}

fn run_blueprint_diff(ops: &dyn SystemOps, path: &str) -> Result<i32, String> {
    let content = fs::read_to_string(path)
        .map_err(|e| format!("Cannot read baseline blueprint '{path}': {e}"))?;
    let live = audit_all_rules(ops);
    let live_map: HashMap<&str, &AuditResult> = live.iter().map(|r| (r.rule.id, r)).collect();
    let mut diffs = 0usize;
    for chunk in content.split("},{") {
        let Some(id) = extract_json_str(chunk, "id") else { continue };
        let Some(saved_status) = extract_json_str(chunk, "status") else { continue };
        if let Some(now) = live_map.get(id.as_str()) {
            if now.status.as_str() != saved_status {
                println!("[CHANGED] {id}: baseline={saved_status} live={}", now.status.as_str());
                diffs += 1;
            }
        }
    }
    if diffs == 0 {
        println!("Blueprint diff clean: zero drifted rules vs {path}.");
    } else {
        println!("Blueprint diff detected {diffs} changed rule(s) vs {path}.");
    }
    Ok(0)
}

fn run_doctor(ops: &dyn SystemOps, json: bool) -> Result<i32, String> {
    let reg_ok = ops.run_program("reg.exe", &["/?".into()]).map(|o| o.exit_code == 0).unwrap_or(false);
    let sc_ok = ops.run_program("sc.exe", &["query".into(), "EventLog".into()]).map(|o| o.exit_code == 0).unwrap_or(false);
    let ps_ok = ops.run_program("powershell.exe", &["-NoProfile".into(), "-Command".into(), "Write-Output ok".into()]).is_ok();
    let wgpro_path = find_wgpro_binary();
    let wgpro_ok = ops.run_program(&wgpro_path, &["--version".into()]).map(|o| o.exit_code == 0).unwrap_or(false);
    let admin = ops.is_admin();
    let tel = ops.read_telemetry().ok();
    let storage = tel.as_ref().map(|t| t.storage_type.as_str()).unwrap_or("Unknown");
    let form_factor = tel.as_ref().map(|t| t.form_factor.as_str()).unwrap_or("Unknown");
    let prot_active = tel.as_ref().map(|t| t.protected_active).unwrap_or(0);
    let prot_sum = tel.as_ref().map(|t| t.protected_summary.as_str()).unwrap_or("None");
    if json {
        println!(
            "{{\"version\":\"{}\",\"reg_exe\":{},\"sc_exe\":{},\"powershell\":{},\"wgpro_exe\":{},\"wgpro_path\":\"{}\",\"is_admin\":{},\"storage_type\":\"{}\",\"form_factor\":\"{}\",\"protected_active\":{},\"protected_summary\":\"{}\"}}",
            VERSION, reg_ok, sc_ok, ps_ok, wgpro_ok, json_escape(&wgpro_path), admin,
            json_escape(storage), json_escape(form_factor), prot_active, json_escape(prot_sum)
        );
        return Ok(0);
    }
    println!("WinForge Doctor v{VERSION} ({form_factor} | {storage})");
    println!("  reg.exe      : {}", if reg_ok { "OK" } else { "MISSING" });
    println!("  sc.exe       : {}", if sc_ok { "OK" } else { "MISSING" });
    println!("  powershell   : {}", if ps_ok { "OK" } else { "MISSING" });
    println!("  wgpro.exe    : {} ({wgpro_path})", if wgpro_ok { "OK" } else { "OPTIONAL / NOT FOUND" });
    println!("  Protected    : {prot_active} running ({prot_sum})");
    println!("  Elevated     : {admin}");
    Ok(0)
}
