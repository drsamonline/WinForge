use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

use crate::model::{ExecOutput, SystemTelemetry};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub trait SystemOps {
    fn is_admin(&self) -> bool;
    fn read_reg_value(&self, hive_path: &str, name: &str) -> Option<String>;
    fn write_reg_value(&self, hive_path: &str, name: &str, val_type: &str, value: &str) -> Result<(), String>;
    fn run_program(&self, program: &str, args: &[String]) -> Result<ExecOutput, String>;
    fn read_telemetry(&self) -> Result<SystemTelemetry, String>;
}

pub struct WindowsOps;

fn is_allowed_hive(hive_path: &str) -> bool {
    let upper = hive_path.to_ascii_uppercase();
    (upper.starts_with(r"HKLM\") || upper.starts_with(r"HKCU\"))
        && !hive_path.contains(['\0', '\r', '\n'])
}

fn parse_reg_query_line(stdout: &str, name: &str) -> Option<String> {
    for line in stdout.lines() {
        let trimmed = line.trim();
        let mut cols = trimmed.split_whitespace();
        let Some(val_name) = cols.next() else { continue };
        let Some(val_type) = cols.next() else { continue };
        if !val_name.eq_ignore_ascii_case(name) || !val_type.starts_with("REG_") {
            continue;
        }
        let rest = cols.collect::<Vec<_>>().join(" ");
        if let Some(hex) = rest.strip_prefix("0x") {
            if let Ok(num) = u64::from_str_radix(hex, 16) {
                return Some(num.to_string());
            }
        }
        return Some(rest);
    }
    None
}

impl SystemOps for WindowsOps {
    fn is_admin(&self) -> bool {
        let out = self.run_program("net.exe", &["session".into()]);
        matches!(out, Ok(res) if res.exit_code == 0)
    }

    fn read_reg_value(&self, hive_path: &str, name: &str) -> Option<String> {
        if !is_allowed_hive(hive_path) {
            return None;
        }
        let res = self
            .run_program("reg.exe", &["query".into(), hive_path.into(), "/v".into(), name.into()])
            .ok()?;
        if res.exit_code != 0 {
            return None;
        }
        parse_reg_query_line(&res.stdout, name)
    }

    fn write_reg_value(&self, hive_path: &str, name: &str, val_type: &str, value: &str) -> Result<(), String> {
        if !is_allowed_hive(hive_path) {
            return Err(format!("Refusing registry write outside HKLM/HKCU: {hive_path}"));
        }
        let res = self.run_program(
            "reg.exe",
            &[
                "add".into(),
                hive_path.into(),
                "/v".into(),
                name.into(),
                "/t".into(),
                val_type.into(),
                "/d".into(),
                value.into(),
                "/f".into(),
            ],
        )?;
        if res.exit_code == 0 {
            Ok(())
        } else {
            Err(format!("reg add failed ({}): {}", res.exit_code, res.stderr.trim()))
        }
    }

    fn run_program(&self, program: &str, args: &[String]) -> Result<ExecOutput, String> {
        let mut cmd = Command::new(program);
        cmd.args(args);
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        let out = cmd.output().map_err(|e| format!("Failed to spawn {program}: {e}"))?;
        Ok(ExecOutput {
            exit_code: out.status.code().unwrap_or(1),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        })
    }

    fn read_telemetry(&self) -> Result<SystemTelemetry, String> {
        let ps = "\
          $os=Get-CimInstance Win32_OperatingSystem;\
          $cpu=(Get-CimInstance Win32_Processor | Select-Object -First 1);\
          $gpu=(Get-CimInstance Win32_VideoController | Select-Object -First 1).Name;\
          $bat=Get-CimInstance Win32_Battery -EA SilentlyContinue;\
          $ff=if($bat){'Laptop'}else{'Desktop'};\
          $sysDisk=(Get-Partition -DriveLetter ($env:SystemDrive.Substring(0,1)) -EA SilentlyContinue | Get-Disk -EA SilentlyContinue | Get-PhysicalDisk -EA SilentlyContinue).MediaType;\
          if(-not $sysDisk){$sysDisk='Unknown'};\
          $run=@(Get-Service | Where-Object {$_.Status -eq 'Running'}).Count;\
          $mc=(Get-MMAgent -EA SilentlyContinue).MemoryCompression;\
          $watch=@('SysMain','mpssvc','WlanSvc','Audiosrv','EventLog','Everything','ClickToRunSvc','Crypkey License','NetworkX','hasplms');\
          $active=@(Get-Service -Name $watch -EA SilentlyContinue | Where-Object {$_.Status -eq 'Running'} | Select-Object -ExpandProperty Name);\
          $sm=$active -contains 'SysMain';\
          $sum=if($active.Count -gt 0){($active | Select-Object -First 4) -join ', '}else{'None'};\
          \"{0}|{1}|{2}|{3}|{4}|{5}|{6}|{7}|{8}|{9}|{10}|{11}|{12}\" -f \
            ($os.Caption -replace '\\|',' '),\
            ($cpu.Name.Trim() -replace '\\|',' '),\
            ($gpu -replace '\\|',' '),\
            $sysDisk,\
            $ff,\
            [math]::Round($os.TotalVisibleMemorySize/1024,0),\
            [math]::Round($os.FreePhysicalMemory/1024,0),\
            [math]::Round($cpu.LoadPercentage,0),\
            $run,\
            [bool]$mc,\
            $sm,\
            $active.Count,\
            $sum";
        let res = self.run_program(
            "powershell.exe",
            &["-NoProfile".into(), "-NonInteractive".into(), "-Command".into(), ps.into()],
        )?;
        let line = res.stdout.trim();
        let p: Vec<&str> = line.split('|').collect();
        if p.len() < 13 {
            return Err(format!("Unexpected telemetry output: {line}"));
        }
        Ok(SystemTelemetry {
            os_caption: p[0].to_string(),
            cpu_name: p[1].to_string(),
            gpu_name: p[2].to_string(),
            storage_type: p[3].to_string(),
            form_factor: p[4].to_string(),
            ram_total_mb: p[5].parse().unwrap_or(0),
            ram_free_mb: p[6].parse().unwrap_or(0),
            cpu_pct: p[7].parse().unwrap_or(0),
            running_services: p[8].parse().unwrap_or(0),
            memory_compression: p[9].eq_ignore_ascii_case("true"),
            sysmain_running: p[10].eq_ignore_ascii_case("true"),
            protected_active: p[11].parse().unwrap_or(0),
            protected_summary: p[12].to_string(),
            is_admin: self.is_admin(),
        })
    }
}
