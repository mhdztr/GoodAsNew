//! Native Linux hardware probes (sysfs, DMI/SMBIOS, EDID, NVMe ioctls, hwmon).

mod cpu;
mod dmi;
mod gpu_display;
mod memory;
mod network;
mod pci;
mod power;
mod security;
mod storage;

use std::fs;
use std::time::Instant;

use chrono::Utc;
use goodasnew_core::{HardwareProbe, PrivilegeTier, ProbeError, ProbeMeta, SystemReport};

/// Linux implementation of `HardwareProbe`.
#[derive(Debug, Default)]
pub struct LinuxProbe;

impl LinuxProbe {
    pub fn new() -> Self {
        Self
    }
}

#[cfg(target_os = "linux")]
fn is_root() -> bool {
    unsafe { libc::geteuid() == 0 }
}

#[cfg(not(target_os = "linux"))]
fn is_root() -> bool {
    false
}

fn read_os_version() -> String {
    if let Ok(raw) = fs::read_to_string("/etc/os-release") {
        for line in raw.lines() {
            if let Some(val) = line.strip_prefix("PRETTY_NAME=") {
                return val.trim_matches('"').to_string();
            }
        }
    }
    std::env::consts::OS.to_string()
}

impl HardwareProbe for LinuxProbe {
    fn os_name(&self) -> &'static str {
        "linux"
    }

    fn current_privilege(&self) -> PrivilegeTier {
        if is_root() {
            PrivilegeTier::Elevated
        } else {
            PrivilegeTier::Standard
        }
    }

    fn probe_thermals(&self) -> Result<goodasnew_core::ThermalSnapshot, ProbeError> {
        Ok(cpu::probe_cpu_and_thermals().1)
    }

    fn probe_all(&self) -> Result<SystemReport, ProbeError> {
        let started = Instant::now();
        let mut locked_metrics = Vec::new();
        let pci_db = pci::PciIdsDb::load_system();

        let (identity, smbios) = dmi::probe_identity_and_smbios(&mut locked_metrics);
        let (battery, adapter) = power::probe_power();
        let drives = storage::probe_storage(&mut locked_metrics);
        let mem = memory::probe_memory(smbios.as_ref());
        let expansion_slots = smbios
            .as_ref()
            .map(|s| s.expansion_slots.clone())
            .unwrap_or_default();
        let (cpu_info, thermals) = cpu::probe_cpu_and_thermals();
        let (gpus, displays) = gpu_display::probe_gpus_and_displays(&pci_db);
        let net = network::probe_network(&pci_db);
        let sec = security::probe_security();

        Ok(SystemReport {
            schema_version: env!("CARGO_PKG_VERSION").to_string(),
            collected_at: Utc::now().to_rfc3339(),
            probe_meta: ProbeMeta {
                os_name: self.os_name().to_string(),
                os_version: read_os_version(),
                architecture: std::env::consts::ARCH.to_string(),
                privilege_tier: self.current_privilege(),
                scan_duration_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
                locked_metrics,
                redacted: false,
            },
            identity,
            battery,
            adapter,
            storage: drives,
            memory: mem,
            expansion_slots,
            cpu: cpu_info,
            thermals,
            gpus,
            displays,
            network: net,
            security: sec,
            physical_checklist: None,
            fingerprint: None,
        })
    }

    fn probe_power(
        &self,
    ) -> Result<
        (
            Option<goodasnew_core::BatteryInfo>,
            Option<goodasnew_core::AdapterInfo>,
        ),
        ProbeError,
    > {
        Ok(power::probe_power())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_returns_linux_report_without_panicking() {
        let probe = LinuxProbe::new();
        let report = probe.probe_all().expect("linux probe should succeed");
        assert_eq!(report.probe_meta.os_name, "linux");
    }
}
