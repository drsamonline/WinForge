#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TweakCategory {
    Kernel,
    Power,
    Privacy,
    Services,
}

impl TweakCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Kernel => "Kernel",
            Self::Power => "Power",
            Self::Privacy => "Privacy",
            Self::Services => "Services",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleScope {
    Universal,
    LowRamOrHdd,
    IntegratedGpu,
}

impl RuleScope {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Universal => "Universal",
            Self::LowRamOrHdd => "Low-RAM / HDD",
            Self::IntegratedGpu => "Integrated GPU",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegType {
    Dword,
    String,
}

impl RegType {
    pub fn as_reg_flag(&self) -> &'static str {
        match self {
            Self::Dword => "REG_DWORD",
            Self::String => "REG_SZ",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TweakRule {
    pub id: &'static str,
    pub category: TweakCategory,
    pub scope: RuleScope,
    pub title: &'static str,
    pub impact: &'static str,
    pub reg_path: &'static str,
    pub reg_name: &'static str,
    pub reg_type: RegType,
    pub expected: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleStatus {
    Applied,
    Drifted,
    Missing,
}

impl RuleStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Applied => "Applied",
            Self::Drifted => "Drifted",
            Self::Missing => "Missing",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditResult {
    pub rule: TweakRule,
    pub actual: Option<String>,
    pub status: RuleStatus,
    pub recommended: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemTelemetry {
    pub os_caption: String,
    pub cpu_name: String,
    pub gpu_name: String,
    pub storage_type: String,
    pub form_factor: String,
    pub ram_total_mb: u64,
    pub ram_free_mb: u64,
    pub cpu_pct: u32,
    pub running_services: u32,
    pub memory_compression: bool,
    pub sysmain_running: bool,
    pub protected_active: u32,
    pub protected_summary: String,
    pub is_admin: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusCommand {
    On,
    Off,
    Status,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecOutput {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl ExecOutput {
    pub fn ok(stdout: impl Into<String>) -> Self {
        Self {
            exit_code: 0,
            stdout: stdout.into(),
            stderr: String::new(),
        }
    }
}

pub fn json_escape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}
