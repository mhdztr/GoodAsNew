#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use goodasnew_core::{CpuInfo, MemoryInfo};

#[derive(Debug, Default)]
pub struct SysctlInfo {
    pub hw_model: Option<String>,
    pub cpu: CpuInfo,
    pub memsize_bytes: u64,
    pub os_version: String,
    pub hostname: Option<String>,
}

#[cfg(target_os = "macos")]
pub fn probe_sysctl() -> SysctlInfo {
    use std::process::Command;

    let run = |cmd: &str, args: &[&str]| -> Option<String> {
        let out = Command::new(cmd).args(args).output().ok()?;
        if !out.status.success() {
            return None;
        }
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        (!s.is_empty()).then_some(s)
    };

    let sysctl_raw = run(
        "sysctl",
        &[
            "hw.model",
            "machdep.cpu.brand_string",
            "hw.physicalcpu",
            "hw.logicalcpu",
            "hw.memsize",
            "hw.l3cachesize",
        ],
    )
    .unwrap_or_default();

    let mut info = parse_sysctl_kv(&sysctl_raw);
    info.os_version = run("sw_vers", &["-productVersion"])
        .map(|v| format!("macOS {v}"))
        .unwrap_or_else(|| std::env::consts::OS.to_string());
    info.hostname = run("scutil", &["--get", "ComputerName"]);
    info
}

#[cfg(not(target_os = "macos"))]
pub fn probe_sysctl() -> SysctlInfo {
    SysctlInfo {
        os_version: std::env::consts::OS.to_string(),
        ..Default::default()
    }
}

pub fn parse_sysctl_kv(raw: &str) -> SysctlInfo {
    let mut info = SysctlInfo {
        os_version: std::env::consts::OS.to_string(),
        ..Default::default()
    };
    info.cpu.architecture = Some(std::env::consts::ARCH.to_string());
    info.cpu.virtualization_supported = Some(true);

    for line in raw.lines() {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        if val.is_empty() {
            continue;
        }
        match key {
            "hw.model" => info.hw_model = Some(val.to_string()),
            "machdep.cpu.brand_string" => {
                info.cpu.model = Some(val.to_string());
                if val.contains("Apple") {
                    info.cpu.vendor = Some("Apple".to_string());
                } else if val.contains("Intel") {
                    info.cpu.vendor = Some("GenuineIntel".to_string());
                }
            }
            "hw.physicalcpu" => info.cpu.physical_cores = val.parse().ok(),
            "hw.logicalcpu" => info.cpu.logical_threads = val.parse().ok(),
            "hw.memsize" => info.memsize_bytes = val.parse().unwrap_or(0),
            "hw.l3cachesize" => {
                if let Ok(bytes) = val.parse::<u64>() {
                    info.cpu.l3_cache_kb = u32::try_from(bytes / 1024).ok();
                }
            }
            _ => {}
        }
    }

    info
}

pub fn apply_apple_silicon_memory_defaults(
    mem: &mut MemoryInfo,
    memsize: u64,
    cpu_model: Option<&str>,
) {
    if mem.total_bytes == 0 {
        mem.total_bytes = memsize;
        mem.usable_bytes = (memsize > 0).then_some(memsize);
    }
    let is_apple_silicon =
        std::env::consts::ARCH == "aarch64" || cpu_model.is_some_and(|m| m.contains("Apple M"));
    if is_apple_silicon && mem.total_bytes > 0 {
        mem.channel_mode = Some("Unified".to_string());
        mem.is_soldered_only = Some(true);
        mem.total_slots = Some(0);
        mem.occupied_slots = Some(0);
        mem.free_slots = Some(0);
        mem.max_capacity_bytes = Some(mem.total_bytes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sysctl_output_cleanly() {
        let sample = "\
hw.model: Mac14,2
machdep.cpu.brand_string: Apple M2
hw.physicalcpu: 8
hw.logicalcpu: 8
hw.memsize: 8589934592
";
        let parsed = parse_sysctl_kv(sample);
        assert_eq!(parsed.hw_model.as_deref(), Some("Mac14,2"));
        assert_eq!(parsed.cpu.model.as_deref(), Some("Apple M2"));
        assert_eq!(parsed.cpu.physical_cores, Some(8));
        assert_eq!(parsed.memsize_bytes, 8_589_934_592);

        let mut mem = MemoryInfo::default();
        apply_apple_silicon_memory_defaults(
            &mut mem,
            parsed.memsize_bytes,
            parsed.cpu.model.as_deref(),
        );
        assert_eq!(mem.is_soldered_only, Some(true));
        assert_eq!(mem.channel_mode.as_deref(), Some("Unified"));
        assert_eq!(mem.free_slots, Some(0));
    }
}
