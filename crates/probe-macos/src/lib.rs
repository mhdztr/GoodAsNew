//! Native macOS hardware probes (`sysctl`, `ioreg` AppleSmartBattery, `system_profiler`, DEP/MDM).

mod power;
mod profiler;
mod security;
mod sysctl;

use std::time::Instant;

use chrono::Utc;
use goodasnew_core::{
    HardwareProbe, MemoryInfo, PrivilegeTier, ProbeError, ProbeMeta, SystemReport,
};

/// macOS implementation of `HardwareProbe`.
#[derive(Debug, Default)]
pub struct MacosProbe;

impl MacosProbe {
    pub fn new() -> Self {
        Self
    }
}

#[cfg(target_os = "macos")]
fn is_root() -> bool {
    unsafe { libc::geteuid() == 0 }
}

#[cfg(not(target_os = "macos"))]
fn is_root() -> bool {
    false
}

impl HardwareProbe for MacosProbe {
    fn os_name(&self) -> &'static str {
        "macos"
    }

    fn current_privilege(&self) -> PrivilegeTier {
        if is_root() {
            PrivilegeTier::Elevated
        } else {
            PrivilegeTier::Standard
        }
    }

    fn probe_all(&self) -> Result<SystemReport, ProbeError> {
        let started = Instant::now();
        let sys = sysctl::probe_sysctl();
        let (battery, adapter) = power::probe_power();
        let mut prof = profiler::probe_system_profiler();

        let mut identity = prof.identity;
        if identity.model.is_none() {
            identity.model = sys.hw_model;
        }
        if identity.hostname.is_none() {
            identity.hostname = sys.hostname;
        }

        let mut cpu = sys.cpu;
        if cpu.model.is_none() {
            cpu.model = prof.chip_name.take();
        }

        let mut memory = MemoryInfo {
            total_bytes: sys.memsize_bytes,
            usable_bytes: (sys.memsize_bytes > 0).then_some(sys.memsize_bytes),
            ..Default::default()
        };
        if !prof.memory_slots.is_empty() {
            let occ = u8::try_from(prof.memory_slots.iter().filter(|s| s.populated).count()).ok();
            let tot = u8::try_from(prof.memory_slots.len()).ok();
            memory.occupied_slots = occ;
            memory.total_slots = tot;
            if let (Some(t), Some(o)) = (tot, occ) {
                memory.free_slots = Some(t.saturating_sub(o));
            }
            if let Some(first) = prof.memory_slots.iter().find(|s| s.populated) {
                memory.memory_type = first.memory_type.clone();
                memory.speed_mts = first.speed_mts;
            }
            memory.slots = prof.memory_slots;
        }
        sysctl::apply_apple_silicon_memory_defaults(
            &mut memory,
            sys.memsize_bytes,
            cpu.model.as_deref(),
        );

        let security = security::probe_security(prof.activation_lock);

        Ok(SystemReport {
            schema_version: env!("CARGO_PKG_VERSION").to_string(),
            collected_at: Utc::now().to_rfc3339(),
            probe_meta: ProbeMeta {
                os_name: self.os_name().to_string(),
                os_version: sys.os_version,
                architecture: std::env::consts::ARCH.to_string(),
                privilege_tier: self.current_privilege(),
                scan_duration_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
                locked_metrics: Vec::new(),
                redacted: false,
            },
            identity,
            battery,
            adapter,
            storage: prof.storage,
            memory,
            expansion_slots: Vec::new(),
            cpu,
            thermals: Default::default(),
            gpus: prof.gpus,
            displays: prof.displays,
            network: prof.network,
            security,
            physical_checklist: None,
            fingerprint: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_returns_macos_report_without_panicking() {
        let probe = MacosProbe::new();
        let report = probe
            .probe_all()
            .expect("macos probe should succeed without panicking");
        assert_eq!(report.probe_meta.os_name, "macos");
    }
}
