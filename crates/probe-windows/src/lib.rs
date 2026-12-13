//! Native Windows hardware probes (Win32 APIs, SMBIOS RSMB, NVMe IOCTL, CIM/Registry).

mod cim_parser;
mod win32;

use std::io::ErrorKind;
use std::time::Instant;

use chrono::Utc;
use goodasnew_core::{
    AdapterInfo, HardwareProbe, IdentityInfo, LockedMetric, MemoryInfo, PrivilegeTier, ProbeError,
    ProbeMeta, SystemReport, parse_smbios_table,
};

/// Windows implementation of `HardwareProbe`.
#[derive(Debug, Default)]
pub struct WindowsProbe;

impl WindowsProbe {
    pub fn new() -> Self {
        Self
    }
}

impl HardwareProbe for WindowsProbe {
    fn os_name(&self) -> &'static str {
        "windows"
    }

    fn current_privilege(&self) -> PrivilegeTier {
        if win32::is_elevated() {
            PrivilegeTier::Elevated
        } else {
            PrivilegeTier::Standard
        }
    }

    fn probe_all(&self) -> Result<SystemReport, ProbeError> {
        let started = Instant::now();
        let mut locked_metrics = Vec::new();
        let privilege_tier = self.current_privilege();

        let smbios = win32::read_raw_smbios().map(|raw| parse_smbios_table(&raw));
        let power_status = win32::read_power_status();
        let total_mem = win32::read_total_physical_memory().unwrap_or(0);

        let snap: cim_parser::WinSnapshot =
            win32::run_hidden_powershell(cim_parser::WIN_SNAPSHOT_SCRIPT)
                .and_then(|json| serde_json::from_str(&json).ok())
                .unwrap_or_default();

        let mut identity = smbios
            .as_ref()
            .map(|s| s.identity.clone())
            .unwrap_or_default();
        if identity.hostname.is_none() {
            identity.hostname = snap.hostname.clone();
        }
        let os_version = snap
            .os_version
            .clone()
            .unwrap_or_else(|| std::env::consts::OS.to_string());

        let mut memory = MemoryInfo {
            total_bytes: total_mem,
            usable_bytes: (total_mem > 0).then_some(total_mem),
            ..Default::default()
        };
        let mut expansion_slots = Vec::new();
        if let Some(sb) = &smbios {
            memory.slots = sb.memory_slots.clone();
            memory.max_capacity_bytes = sb.max_memory_bytes;
            let populated: Vec<_> = sb.memory_slots.iter().filter(|s| s.populated).collect();
            let occ = u8::try_from(populated.len()).ok();
            let tot = sb
                .total_memory_slots
                .or_else(|| u8::try_from(sb.memory_slots.len()).ok());
            memory.occupied_slots = occ;
            memory.total_slots = tot;
            if let (Some(t), Some(o)) = (tot, occ) {
                memory.free_slots = Some(t.saturating_sub(o));
            }
            if let Some(first) = populated.first() {
                memory.memory_type = first.memory_type.clone();
                memory.speed_mts = first.speed_mts;
            }
            let any_soldered = populated
                .iter()
                .any(|s| s.form_factor.as_deref() == Some("Row of chips"));
            let any_sodimm = sb
                .memory_slots
                .iter()
                .any(|s| s.form_factor.as_deref() == Some("SODIMM"));
            if !sb.memory_slots.is_empty() {
                memory.is_soldered_only = Some(any_soldered && !any_sodimm);
            }
            if let Some(o) = occ {
                memory.channel_mode = match o {
                    0 => None,
                    1 => Some("Single".to_string()),
                    2 => Some("Dual".to_string()),
                    _ => Some("Multi".to_string()),
                };
            }
            expansion_slots = sb.expansion_slots.clone();
        }

        let adapter = power_status.as_ref().map(|(ac, _, _, _)| AdapterInfo {
            connected: *ac,
            wattage_w: None,
            expected_wattage_w: None,
            usb_pd: None,
        });

        let merged = cim_parser::merge_win_snapshot(snap, power_status);
        let mut storage = Vec::with_capacity(merged.disks.len());
        for (idx_opt, mut drive) in merged.disks {
            if drive.protocol == "nvme"
                && let Some(idx) = idx_opt
            {
                match win32::read_nvme_smart_physical_drive(idx) {
                    Ok(ioctl_smart) => {
                        drive.smart = Some(ioctl_smart);
                    }
                    Err(err) if err.kind() == ErrorKind::PermissionDenied => {
                        locked_metrics.push(LockedMetric {
                            field_path: format!("storage.PhysicalDrive{idx}.smart"),
                            reason: "Raw NVMe SMART IOCTL requires Administrator privileges"
                                .to_string(),
                            requires_elevation: true,
                        });
                    }
                    Err(_) => {}
                }
            }
            storage.push(drive);
        }

        // Preserve non-zero Identity fallback when running outside Windows
        let identity: IdentityInfo = identity;

        Ok(SystemReport {
            schema_version: env!("CARGO_PKG_VERSION").to_string(),
            collected_at: Utc::now().to_rfc3339(),
            probe_meta: ProbeMeta {
                os_name: self.os_name().to_string(),
                os_version,
                architecture: std::env::consts::ARCH.to_string(),
                privilege_tier,
                scan_duration_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
                locked_metrics,
                redacted: false,
            },
            identity,
            battery: merged.battery,
            adapter,
            storage,
            memory,
            expansion_slots,
            cpu: merged.cpu,
            thermals: merged.thermals,
            gpus: merged.gpus,
            displays: merged.displays,
            network: merged.network,
            security: merged.security,
            physical_checklist: None,
            fingerprint: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_returns_windows_report_without_panicking() {
        let probe = WindowsProbe::new();
        let report = probe
            .probe_all()
            .expect("windows probe should succeed without panicking");
        assert_eq!(report.probe_meta.os_name, "windows");
    }
}
