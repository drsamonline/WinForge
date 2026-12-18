use std::fmt;

use crate::model::FocusCommand;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Help,
    Version,
    Status { json: bool },
    Audit { json: bool },
    Apply { target: String, dry_run: bool, backup_dir: Option<String> },
    Rollback { manifest_path: String },
    Focus(FocusCommand),
    BlueprintExport { path: String },
    BlueprintDiff { path: String },
    Doctor { json: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliError {
    MissingOperand(String),
    InvalidFlag(String),
    UnknownCommand(String),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingOperand(m) => write!(f, "Missing operand: {m}"),
            Self::InvalidFlag(fl) => write!(f, "Unknown flag: {fl}"),
            Self::UnknownCommand(cmd) => write!(f, "Unknown command '{cmd}'. Run `winforge --help`."),
        }
    }
}

fn validate_token(raw: &str) -> Result<String, CliError> {
    let t = raw.trim();
    if t.is_empty() || t.contains(['\0', '\r', '\n']) {
        return Err(CliError::MissingOperand("empty or control-char argument".into()));
    }
    Ok(t.to_string())
}

pub fn parse_args(args: &[String]) -> Result<Action, CliError> {
    let Some(cmd) = args.first() else {
        return Ok(Action::Help);
    };
    let rest = &args[1..];
    match cmd.to_ascii_lowercase().as_str() {
        "-h" | "--help" | "help" => Ok(Action::Help),
        "-v" | "--version" | "version" => Ok(Action::Version),
        "status" => Ok(Action::Status { json: has_json_flag(rest)? }),
        "audit" => Ok(Action::Audit { json: has_json_flag(rest)? }),
        "apply" => parse_apply(rest),
        "rollback" => parse_rollback(rest),
        "focus" => parse_focus(rest),
        "blueprint" => parse_blueprint(rest),
        "doctor" => Ok(Action::Doctor { json: has_json_flag(rest)? }),
        other => Err(CliError::UnknownCommand(other.into())),
    }
}

fn has_json_flag(args: &[String]) -> Result<bool, CliError> {
    let mut json = false;
    for a in args {
        match a.as_str() {
            "--json" => json = true,
            other => return Err(CliError::InvalidFlag(other.into())),
        }
    }
    Ok(json)
}

fn parse_apply(args: &[String]) -> Result<Action, CliError> {
    let mut target: Option<String> = None;
    let mut dry_run = false;
    let mut backup_dir = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--dry-run" => dry_run = true,
            "--backup-dir" => {
                i += 1;
                let v = args.get(i).ok_or_else(|| CliError::MissingOperand("--backup-dir <dir>".into()))?;
                backup_dir = Some(validate_token(v)?);
            }
            "--preset" => {
                i += 1;
                let v = args.get(i).ok_or_else(|| CliError::MissingOperand("--preset <name>".into()))?;
                target = Some(format!("preset:{}", validate_token(v)?));
            }
            flag if flag.starts_with('-') => return Err(CliError::InvalidFlag(flag.into())),
            val => target = Some(validate_token(val)?),
        }
        i += 1;
    }
    Ok(Action::Apply {
        target: target.ok_or_else(|| CliError::MissingOperand("apply <rule_id|id1,id2|all>".into()))?,
        dry_run,
        backup_dir,
    })
}

fn parse_rollback(args: &[String]) -> Result<Action, CliError> {
    let mut path: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--snapshot" | "-s" => {
                i += 1;
                let v = args.get(i).ok_or_else(|| CliError::MissingOperand("--snapshot <manifest.json>".into()))?;
                path = Some(validate_token(v)?);
            }
            flag if flag.starts_with('-') => return Err(CliError::InvalidFlag(flag.into())),
            val => path = Some(validate_token(val)?),
        }
        i += 1;
    }
    Ok(Action::Rollback {
        manifest_path: path.ok_or_else(|| CliError::MissingOperand("rollback [--snapshot] <manifest.json>".into()))?,
    })
}

fn parse_focus(args: &[String]) -> Result<Action, CliError> {
    let mode = args.first().map(|s| s.to_ascii_lowercase()).unwrap_or_else(|| "status".into());
    match mode.as_str() {
        "on" => Ok(Action::Focus(FocusCommand::On)),
        "off" => Ok(Action::Focus(FocusCommand::Off)),
        "status" => Ok(Action::Focus(FocusCommand::Status)),
        other => Err(CliError::UnknownCommand(format!("focus {other}"))),
    }
}

fn parse_blueprint(args: &[String]) -> Result<Action, CliError> {
    let sub = args.first().map(|s| s.to_ascii_lowercase());
    let Some(path) = args.get(1) else {
        return Err(CliError::MissingOperand("blueprint <export|diff> <file.json>".into()));
    };
    let clean = validate_token(path)?;
    match sub.as_deref() {
        Some("export") => Ok(Action::BlueprintExport { path: clean }),
        Some("diff") => Ok(Action::BlueprintDiff { path: clean }),
        _ => Err(CliError::MissingOperand("blueprint <export|diff> <file.json>".into())),
    }
}

pub fn help_text() -> &'static str {
    "\
WinForge Control Center (winforge) v1.1.0 — Universal Windows 10/11 Optimizer & Blueprint CLI

USAGE:
  winforge status [--json]                            Live OS, hardware & protected essentials telemetry
  winforge audit [--json]                             Hardware-aware audit across all 26 rules
  winforge apply <id|id1,id2|all> [--dry-run]         Backup prior state & apply reversible rule(s)
  winforge apply --preset <recommended|universal_safe|low_ram_hdd|privacy_max|services_lean> [--dry-run]
  winforge rollback [--snapshot] <manifest.json>      Restore exact prior registry values
  winforge focus <on|off|status>                      Focus Mode (pauses idle updaters safely)
  winforge blueprint export <file.json>               Export unified system + WinGet package blueprint
  winforge blueprint diff <file.json>                 Compare live OS rules against a saved blueprint
  winforge doctor [--json]                            Verify tools, elevation, hardware & protected guard
"
}
