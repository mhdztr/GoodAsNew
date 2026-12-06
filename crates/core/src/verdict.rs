use crate::schema::{Finding, FindingSeverity, Fixability, SystemReport, Verdict, VerdictZone};

/// Evaluates a `SystemReport` into a selective, persuasive Green/Yellow/Red `Verdict`.
///
/// Phase 0 baseline evaluates probe coverage and identity presence; full subsystem
/// dealbreaker rules land in Phase 2 per `.agents/SCORING.md`.
pub fn evaluate_verdict(report: &SystemReport) -> Verdict {
    let mut findings = Vec::new();
    let has_identity = report.identity.model.is_some() || report.identity.manufacturer.is_some();

    if has_identity {
        findings.push(Finding {
            id: "CORE_BASELINE_READY".to_string(),
            category: "identity".to_string(),
            severity: FindingSeverity::Positive,
            fixability: Fixability::NotApplicable,
            title: "Hardware probe contract online".to_string(),
            detail: format!(
                "Baseline report collected on {} ({}).",
                report.probe_meta.os_name, report.probe_meta.architecture
            ),
            leverage_note: None,
        });

        Verdict {
            zone: VerdictZone::Green,
            headline: "Actually Good As New".to_string(),
            summary: "Phase 0 baseline probe online. Full dealbreaker checks arrive in Phases 2–6."
                .to_string(),
            score: 100,
            findings,
        }
    } else {
        findings.push(Finding {
            id: "IDENTITY_UNVERIFIED".to_string(),
            category: "identity".to_string(),
            severity: FindingSeverity::Info,
            fixability: Fixability::NotApplicable,
            title: "Chassis model unverified".to_string(),
            detail: "Probe stub returned no manufacturer or model yet (Phase 0 skeleton)."
                .to_string(),
            leverage_note: Some("Native SMBIOS/IOKit probes arrive in Phases 4–6.".to_string()),
        });

        Verdict {
            zone: VerdictZone::Yellow,
            headline: "Baseline scan only".to_string(),
            summary:
                "Phase 0 probe skeleton active. Connect native OS probes in Phases 4–6 for full inspection."
                    .to_string(),
            score: 75,
            findings,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{IdentityInfo, PrivilegeTier, ProbeMeta};

    fn base_report(identity: IdentityInfo) -> SystemReport {
        SystemReport {
            schema_version: "0.1.0".to_string(),
            collected_at: "2026-12-06T00:00:00Z".to_string(),
            probe_meta: ProbeMeta {
                os_name: "linux".to_string(),
                os_version: "6.12".to_string(),
                architecture: "x86_64".to_string(),
                privilege_tier: PrivilegeTier::Standard,
                scan_duration_ms: 12,
                redacted: true,
            },
            identity,
        }
    }

    #[test]
    fn evaluates_green_when_identity_present_and_serializes_zones() {
        let report = base_report(IdentityInfo {
            manufacturer: Some("Lenovo".to_string()),
            model: Some("ThinkPad T14 Gen 4".to_string()),
            ..Default::default()
        });
        let verdict = evaluate_verdict(&report);
        assert_eq!(verdict.zone, VerdictZone::Green);
        assert_eq!(verdict.score, 100);

        let json = serde_json::to_string(&verdict).expect("verdict should serialize");
        assert!(json.contains("\"zone\":\"green\""));

        let red_json = serde_json::to_string(&VerdictZone::Red).expect("red zone serializes");
        assert_eq!(red_json, "\"red\"");
    }

    #[test]
    fn evaluates_yellow_when_identity_missing() {
        let report = base_report(IdentityInfo::default());
        let verdict = evaluate_verdict(&report);
        assert_eq!(verdict.zone, VerdictZone::Yellow);
        assert_eq!(verdict.findings[0].id, "IDENTITY_UNVERIFIED");
    }
}
