//! Native Linux hardware probes (sysfs, DMI/SMBIOS, EDID, NVMe/SATA ioctls, hwmon).

use chrono::Utc;
use goodasnew_core::{
    HardwareProbe, IdentityInfo, PrivilegeTier, ProbeError, ProbeMeta, SystemReport,
};

/// Linux implementation of `HardwareProbe`.
#[derive(Debug, Default)]
pub struct LinuxProbe;

impl LinuxProbe {
    pub fn new() -> Self {
        Self
    }
}

impl HardwareProbe for LinuxProbe {
    fn os_name(&self) -> &'static str {
        "linux"
    }

    fn current_privilege(&self) -> PrivilegeTier {
        PrivilegeTier::Standard
    }

    fn probe_all(&self) -> Result<SystemReport, ProbeError> {
        Ok(SystemReport {
            schema_version: env!("CARGO_PKG_VERSION").to_string(),
            collected_at: Utc::now().to_rfc3339(),
            probe_meta: ProbeMeta {
                os_name: self.os_name().to_string(),
                os_version: std::env::consts::OS.to_string(),
                architecture: std::env::consts::ARCH.to_string(),
                privilege_tier: self.current_privilege(),
                scan_duration_ms: 0,
                locked_metrics: Vec::new(),
                redacted: true,
            },
            identity: IdentityInfo::default(),
            battery: None,
            adapter: None,
            storage: Vec::new(),
            memory: Default::default(),
            expansion_slots: Vec::new(),
            cpu: Default::default(),
            thermals: Default::default(),
            gpus: Vec::new(),
            displays: Vec::new(),
            network: Default::default(),
            security: Default::default(),
            physical_checklist: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_stub_returns_linux_report() {
        let probe = LinuxProbe::new();
        let report = probe.probe_all().expect("linux stub probe should succeed");
        assert_eq!(report.probe_meta.os_name, "linux");
        assert_eq!(report.probe_meta.privilege_tier, PrivilegeTier::Standard);
    }
}
