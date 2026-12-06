//! OS-agnostic core schema, probe traits, and verdict scoring engine for GoodAsNew.

pub mod probe;
pub mod schema;
pub mod verdict;

pub use probe::{HardwareProbe, ProbeError};
pub use schema::{
    Finding, FindingSeverity, Fixability, IdentityInfo, PrivilegeTier, ProbeMeta, SystemReport,
    Verdict, VerdictZone,
};
pub use verdict::evaluate_verdict;
