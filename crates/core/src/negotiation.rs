use crate::schema::{FindingSeverity, Fixability, NegotiationEstimate, RepairLineItem, Verdict};

/// Generates an offline asking-price and repair-cost negotiation estimate from active findings.
pub fn estimate_negotiation(
    verdict: &Verdict,
    asking_price: f64,
    currency: &str,
) -> NegotiationEstimate {
    let asking = if asking_price.is_finite() && asking_price > 0.0 {
        asking_price
    } else {
        0.0
    };

    // Block negotiation on unfixable ownership locks or dead discrete GPUs.
    if let Some(blocker) = verdict.findings.iter().find(|f| {
        f.severity == FindingSeverity::Critical
            && matches!(
                f.fixability,
                Fixability::DealbreakerLock | Fixability::PermanentOrExpensive
            )
    }) {
        return NegotiationEstimate {
            asking_price: asking,
            currency: currency.to_string(),
            walk_away: true,
            walk_away_reason: Some(format!(
                "Do not negotiate — {} ({}).",
                blocker.title, blocker.detail
            )),
            line_items: Vec::new(),
            total_deduction: 0.0,
            suggested_offer: None,
        };
    }

    let mut line_items = Vec::new();
    for f in &verdict.findings {
        if !matches!(
            f.severity,
            FindingSeverity::Critical | FindingSeverity::Warning
        ) {
            continue;
        }
        let item = match f.id.as_str() {
            "BATTERY_WEAR_SEVERE" | "BATTERY_DEAD_OR_MISSING" => {
                Some(("Replacement battery pack", 45.0))
            }
            "BATTERY_WEAR_MODERATE" => Some(("Aged battery wear allowance", 25.0)),
            "STORAGE_FAILING" | "STORAGE_MEDIA_ERRORS" | "STORAGE_WEAR_HIGH" => {
                Some(("512 GB NVMe SSD replacement", 35.0))
            }
            "STORAGE_TEMP_HOT" | "THERMALS_HOT_IDLE" | "THERMALS_CRITICAL_IDLE" => {
                Some(("Fan cleaning & thermal repaste", 20.0))
            }
            "MEMORY_SOLDERED_8GB" => Some(("Non-upgradable 8 GB RAM ceiling", 40.0)),
            "ADAPTER_UNDERPOWERED" => Some(("OEM wattage charger replacement", 30.0)),
            "DISPLAY_6BIT_BUDGET" => Some(("Budget 6-bit display panel", 25.0)),
            _ => match f.fixability {
                Fixability::CheapAndEasy => Some((f.title.as_str(), 25.0)),
                Fixability::ModerateRepair => Some((f.title.as_str(), 45.0)),
                _ => None,
            },
        };

        if let Some((label, cost)) = item {
            line_items.push(RepairLineItem {
                finding_id: f.id.clone(),
                label: label.to_string(),
                estimated_cost: cost,
                enabled: true,
            });
        }
    }

    let total_deduction: f64 = line_items
        .iter()
        .filter(|i| i.enabled)
        .map(|i| i.estimated_cost)
        .sum();
    let suggested_offer = if asking > 0.0 {
        Some((asking - total_deduction).max(0.0))
    } else {
        None
    };

    NegotiationEstimate {
        asking_price: asking,
        currency: currency.to_string(),
        walk_away: false,
        walk_away_reason: None,
        line_items,
        total_deduction,
        suggested_offer,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::SystemReport;
    use crate::verdict::evaluate_verdict;

    fn load_fixture(name: &str) -> SystemReport {
        let path = format!("{}/../../fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        let raw = std::fs::read_to_string(&path).expect("fixture exists");
        serde_json::from_str(&raw).expect("fixture parses")
    }

    #[test]
    fn calculates_deductions_for_worn_xps_and_blocks_corporate_brick() {
        let xps = load_fixture("needs_heavy_work_xps.json");
        let v_xps = evaluate_verdict(&xps);
        let est = estimate_negotiation(&v_xps, 500.0, "USD");
        assert!(!est.walk_away);
        assert!(!est.line_items.is_empty());
        assert!(est.total_deduction >= 60.0);
        assert!(est.suggested_offer.unwrap() < 500.0);

        let corp = load_fixture("corporate_brick_autopilot.json");
        let v_corp = evaluate_verdict(&corp);
        let est_corp = estimate_negotiation(&v_corp, 400.0, "USD");
        assert!(est_corp.walk_away);
        assert!(est_corp.suggested_offer.is_none());
    }
}
