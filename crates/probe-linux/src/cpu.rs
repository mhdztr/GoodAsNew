use std::fs;
use std::path::Path;

use goodasnew_core::{CpuInfo, FanReading, ThermalSnapshot};

pub fn probe_cpu_and_thermals() -> (CpuInfo, ThermalSnapshot) {
    let cpu = fs::read_to_string("/proc/cpuinfo")
        .map(|s| parse_cpuinfo(&s))
        .unwrap_or_default();

    let mut cpu = cpu;
    if let Some(base_khz) = read_u32("/sys/devices/system/cpu/cpu0/cpufreq/base_frequency") {
        cpu.base_clock_mhz = Some(base_khz / 1000);
    }
    if let Some(max_khz) = read_u32("/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq") {
        cpu.boost_clock_mhz = Some(max_khz / 1000);
    }

    let thermals = probe_hwmon();
    (cpu, thermals)
}

pub fn parse_cpuinfo(raw: &str) -> CpuInfo {
    let mut model = None;
    let mut vendor = None;
    let mut physical_cores = None;
    let mut l3_cache_kb = None;
    let mut virtualization_supported = None;
    let mut logical_threads: u16 = 0;

    for line in raw.lines() {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        match key {
            "processor" => logical_threads = logical_threads.saturating_add(1),
            "model name" if model.is_none() && !val.is_empty() => model = Some(val.to_string()),
            "vendor_id" if vendor.is_none() && !val.is_empty() => vendor = Some(val.to_string()),
            "cpu cores" if physical_cores.is_none() => physical_cores = val.parse::<u16>().ok(),
            "cache size" if l3_cache_kb.is_none() => {
                l3_cache_kb = val
                    .split_whitespace()
                    .next()
                    .and_then(|n| n.parse::<u32>().ok());
            }
            "flags" if virtualization_supported.is_none() => {
                let has_virt = val.split_whitespace().any(|f| f == "vmx" || f == "svm");
                virtualization_supported = Some(has_virt);
            }
            _ => {}
        }
    }

    CpuInfo {
        model,
        vendor,
        architecture: Some(std::env::consts::ARCH.to_string()),
        physical_cores,
        logical_threads: (logical_threads > 0).then_some(logical_threads),
        base_clock_mhz: None,
        boost_clock_mhz: None,
        l3_cache_kb,
        virtualization_supported,
    }
}

fn probe_hwmon() -> ThermalSnapshot {
    let mut cpu_temp: Option<f32> = None;
    let mut acpitz_temp: Option<f32> = None;
    let mut fans = Vec::new();

    if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
        let mut dirs: Vec<_> = entries.filter_map(Result::ok).collect();
        dirs.sort_by_key(|e| e.file_name());

        for entry in dirs {
            let path = entry.path();
            let hwmon_name = read_str(&path.join("name")).unwrap_or_default();

            if matches!(hwmon_name.as_str(), "coretemp" | "k10temp" | "zenpower")
                && cpu_temp.is_none()
            {
                cpu_temp = read_milli_temp(&path.join("temp1_input"));
            } else if hwmon_name == "acpitz" && acpitz_temp.is_none() {
                acpitz_temp = read_milli_temp(&path.join("temp1_input"));
            }

            if let Ok(files) = fs::read_dir(&path) {
                for file in files.filter_map(Result::ok) {
                    let fname = file.file_name().to_string_lossy().to_string();
                    if fname.starts_with("fan")
                        && fname.ends_with("_input")
                        && let Some(rpm) = read_u32_path(&file.path())
                    {
                        let prefix = fname.trim_end_matches("_input");
                        let label = read_str(&path.join(format!("{prefix}_label")))
                            .unwrap_or_else(|| format!("{hwmon_name} {prefix}"));
                        fans.push(FanReading { label, rpm });
                    }
                }
            }
        }
    }

    ThermalSnapshot {
        cpu_temp_c: cpu_temp.or(acpitz_temp),
        gpu_temp_c: None,
        fans,
        thermal_throttling: None,
        power_throttling: None,
    }
}

fn read_str(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn read_u32(path: &str) -> Option<u32> {
    read_u32_path(Path::new(path))
}

fn read_u32_path(path: &Path) -> Option<u32> {
    read_str(path)?.parse::<u32>().ok()
}

fn read_milli_temp(path: &Path) -> Option<f32> {
    let milli: i32 = read_str(path)?.parse().ok()?;
    Some((milli as f32 / 100.0).round() / 10.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_proc_cpuinfo_correctly() {
        let sample = "\
processor\t: 0
vendor_id\t: GenuineIntel
model name\t: 11th Gen Intel(R) Core(TM) i7-11800H @ 2.30GHz
cache size\t: 24576 KB
cpu cores\t: 8
flags\t\t: fpu vme vmx sse4_2

processor\t: 1
vendor_id\t: GenuineIntel
model name\t: 11th Gen Intel(R) Core(TM) i7-11800H @ 2.30GHz
cpu cores\t: 8
";
        let cpu = parse_cpuinfo(sample);
        assert_eq!(cpu.physical_cores, Some(8));
        assert_eq!(cpu.logical_threads, Some(2));
        assert_eq!(cpu.l3_cache_kb, Some(24576));
        assert_eq!(cpu.virtualization_supported, Some(true));
    }
}
