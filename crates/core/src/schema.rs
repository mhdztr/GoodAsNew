use serde::{Deserialize, Serialize};

/// Privilege level used during hardware collection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrivilegeTier {
    Standard,
    Elevated,
}

/// Top-level inspection verdict color zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerdictZone {
    Green,
    Yellow,
    Red,
}

/// Severity of an individual inspection finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingSeverity {
    Positive,
    Info,
    Warning,
    Critical,
}

/// Repairability and cost context for a finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fixability {
    NotApplicable,
    CheapAndEasy,
    ModerateRepair,
    PermanentOrExpensive,
    DealbreakerLock,
}

/// Metadata describing how a `SystemReport` was collected.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProbeMeta {
    pub os_name: String,
    pub os_version: String,
    pub architecture: String,
    pub privilege_tier: PrivilegeTier,
    pub scan_duration_ms: u64,
    pub redacted: bool,
}

/// Basic chassis and firmware identity block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct IdentityInfo {
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub sku: Option<String>,
    pub board_name: Option<String>,
    pub serial_number: Option<String>,
    pub bios_vendor: Option<String>,
    pub bios_version: Option<String>,
    pub bios_date: Option<String>,
}

/// Root hardware inspection payload (expanded in Phase 1 per `.agents/DATA_SCHEMA.md`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemReport {
    pub schema_version: String,
    pub collected_at: String,
    pub probe_meta: ProbeMeta,
    pub identity: IdentityInfo,
}

/// Single evaluated rule output from the Verdict Engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub id: String,
    pub category: String,
    pub severity: FindingSeverity,
    pub fixability: Fixability,
    pub title: String,
    pub detail: String,
    pub leverage_note: Option<String>,
}

/// Top-level selective and persuasive inspection verdict.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verdict {
    pub zone: VerdictZone,
    pub headline: String,
    pub summary: String,
    pub score: u8,
    pub findings: Vec<Finding>,
}
