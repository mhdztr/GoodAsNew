//! OS-agnostic core schema, binary parsers, privacy redactor, probe traits, and verdict engine.

pub mod compare;
pub mod export;
pub mod fingerprint;
pub mod negotiation;
pub mod parsers;
pub mod privacy;
pub mod probe;
pub mod schema;
pub mod verdict;

pub use compare::compare_reports;
pub use export::{
    export_comparison_html, export_comparison_markdown, export_html, export_inventory_csv,
    export_markdown,
};
pub use fingerprint::{attach_fingerprint, compute_fingerprint, verify_fingerprint};
pub use negotiation::estimate_negotiation;
pub use parsers::ata_smart::decode_ata_smart_data;
pub use parsers::edid::{EdidError, ParsedEdid, parse_edid};
pub use parsers::nvme::decode_nvme_smart_log;
pub use parsers::smbios::{ParsedSmbios, parse_smbios_table};
pub use privacy::{mask_mac, mask_serial, redact_report};
pub use probe::{HardwareProbe, ProbeError};
pub use schema::{
    AdapterInfo, AudioLoopbackResult, BatteryInfo, ComparisonRow, ComparisonWinner, CpuInfo,
    DisplayInfo, ExpansionSlot, FanReading, Finding, FindingSeverity, Fixability, GpuInfo,
    GpuSanityResult, IdentityInfo, LockedMetric, MemoryInfo, MemorySlot, NegotiationEstimate,
    NetworkInfo, PhysicalChecklist, PowerDrainResult, PrivilegeTier, ProbeMeta, RamSweepResult,
    RawSmartAttr, RepairLineItem, ReportComparison, ReportFingerprint, SecurityInfo, SmartHealth,
    StorageBenchResult, StorageDrive, SystemReport, ThermalSnapshot, ThermalStressResult,
    UsbPortCheck, Verdict, VerdictZone, WirelessCheckResult,
};
pub use verdict::evaluate_verdict;
