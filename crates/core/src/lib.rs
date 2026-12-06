//! OS-agnostic core schema, binary parsers, privacy redactor, probe traits, and verdict engine.

pub mod parsers;
pub mod privacy;
pub mod probe;
pub mod schema;
pub mod verdict;

pub use parsers::edid::{EdidError, ParsedEdid, parse_edid};
pub use parsers::smbios::{ParsedSmbios, parse_smbios_table};
pub use privacy::{mask_mac, mask_serial, redact_report};
pub use probe::{HardwareProbe, ProbeError};
pub use schema::{
    AdapterInfo, BatteryInfo, CpuInfo, DisplayInfo, ExpansionSlot, FanReading, Finding,
    FindingSeverity, Fixability, GpuInfo, IdentityInfo, LockedMetric, MemoryInfo, MemorySlot,
    NetworkInfo, PhysicalChecklist, PrivilegeTier, ProbeMeta, RawSmartAttr, SecurityInfo,
    SmartHealth, StorageDrive, SystemReport, ThermalSnapshot, Verdict, VerdictZone,
};
pub use verdict::evaluate_verdict;
