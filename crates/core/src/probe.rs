use thiserror::Error;

use crate::schema::{AdapterInfo, BatteryInfo, PrivilegeTier, SystemReport, ThermalSnapshot};

/// Errors produced by platform hardware probes.
#[derive(Debug, Error)]
pub enum ProbeError {
    #[error("probe requires elevated privileges for {0}")]
    PermissionDenied(String),

    #[error("unsupported platform or subsystem: {0}")]
    Unsupported(String),

    #[error("i/o error while reading hardware telemetry: {0}")]
    Io(#[from] std::io::Error),
}

/// Cross-platform hardware inspection contract implemented per OS.
pub trait HardwareProbe: Send + Sync {
    fn os_name(&self) -> &'static str;
    fn current_privilege(&self) -> PrivilegeTier;
    fn probe_all(&self) -> Result<SystemReport, ProbeError>;

    /// Lightweight thermal and fan probe used during live stress sampling.
    fn probe_thermals(&self) -> Result<ThermalSnapshot, ProbeError> {
        Ok(self.probe_all()?.thermals)
    }

    /// Lightweight battery and AC adapter probe used during live power/PD drain tests.
    fn probe_power(&self) -> Result<(Option<BatteryInfo>, Option<AdapterInfo>), ProbeError> {
        let report = self.probe_all()?;
        Ok((report.battery, report.adapter))
    }
}
