//! Native Windows hardware probes (Win32 IOCTLs, SMBIOS, DXGI, Registry EDID & MDM checks).

use chrono::Utc;
use goodasnew_core::{
    HardwareProbe, IdentityInfo, PrivilegeTier, ProbeError, ProbeMeta, SystemReport,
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
    fn probe_stub_returns_windows_report() {
        let probe = WindowsProbe::new();
        let report = probe
            .probe_all()
            .expect("windows stub probe should succeed");
        assert_eq!(report.probe_meta.os_name, "windows");
        assert_eq!(report.probe_meta.privilege_tier, PrivilegeTier::Standard);
    }
}
