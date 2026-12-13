use crate::schema::{ComparisonRow, ComparisonWinner, ReportComparison, SystemReport};
use crate::verdict::evaluate_verdict;

const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
const GB_DEC: f64 = 1_000_000_000.0;

fn format_title(r: &SystemReport) -> String {
    match (&r.identity.manufacturer, &r.identity.model) {
        (Some(mfr), Some(mdl)) => {
            if mdl
                .to_ascii_lowercase()
                .starts_with(&mfr.to_ascii_lowercase())
            {
                mdl.clone()
            } else {
                format!("{mfr} {mdl}")
            }
        }
        (None, Some(mdl)) => mdl.clone(),
        (Some(mfr), None) => mfr.clone(),
        (None, None) => "Unknown laptop".to_string(),
    }
}

fn compare_higher_f64(a: Option<f64>, b: Option<f64>, tol: f64) -> ComparisonWinner {
    match (a, b) {
        (Some(x), Some(y)) => {
            if (x - y).abs() <= tol {
                ComparisonWinner::Tie
            } else if x > y {
                ComparisonWinner::Left
            } else {
                ComparisonWinner::Right
            }
        }
        (Some(_), None) => ComparisonWinner::Left,
        (None, Some(_)) => ComparisonWinner::Right,
        (None, None) => ComparisonWinner::Info,
    }
}

fn compare_lower_f64(a: Option<f64>, b: Option<f64>, tol: f64) -> ComparisonWinner {
    match (a, b) {
        (Some(x), Some(y)) => {
            if (x - y).abs() <= tol {
                ComparisonWinner::Tie
            } else if x < y {
                ComparisonWinner::Left
            } else {
                ComparisonWinner::Right
            }
        }
        _ => ComparisonWinner::Info,
    }
}

/// Compares two hardware snapshots side-by-side across all key buyer decision subsystems.
pub fn compare_reports(left: &SystemReport, right: &SystemReport) -> ReportComparison {
    let lv = evaluate_verdict(left);
    let rv = evaluate_verdict(right);
    let mut rows = Vec::new();

    // Verdict score
    rows.push(ComparisonRow {
        subsystem: "Verdict".to_string(),
        metric: "Condition score".to_string(),
        left_val: format!("{} / 100 ({})", lv.score, lv.headline),
        right_val: format!("{} / 100 ({})", rv.score, rv.headline),
        winner: compare_higher_f64(Some(f64::from(lv.score)), Some(f64::from(rv.score)), 0.0),
    });

    // Battery health %
    let l_bat = left
        .battery
        .as_ref()
        .and_then(|b| b.health_percent)
        .map(f64::from);
    let r_bat = right
        .battery
        .as_ref()
        .and_then(|b| b.health_percent)
        .map(f64::from);
    rows.push(ComparisonRow {
        subsystem: "Battery".to_string(),
        metric: "Health".to_string(),
        left_val: l_bat.map_or_else(|| "Unavailable".to_string(), |v| format!("{v:.1}%")),
        right_val: r_bat.map_or_else(|| "Unavailable".to_string(), |v| format!("{v:.1}%")),
        winner: compare_higher_f64(l_bat, r_bat, 1.0),
    });

    // Battery cycles (lower is better)
    let l_cyc = left
        .battery
        .as_ref()
        .and_then(|b| b.cycle_count)
        .map(f64::from);
    let r_cyc = right
        .battery
        .as_ref()
        .and_then(|b| b.cycle_count)
        .map(f64::from);
    rows.push(ComparisonRow {
        subsystem: "Battery".to_string(),
        metric: "Cycle count".to_string(),
        left_val: l_cyc.map_or_else(|| "Unverified".to_string(), |v| format!("{v:.0}")),
        right_val: r_cyc.map_or_else(|| "Unverified".to_string(), |v| format!("{v:.0}")),
        winner: compare_lower_f64(l_cyc, r_cyc, 10.0),
    });

    // Memory capacity & upgradeability
    let l_ram = left.memory.total_bytes as f64 / GIB;
    let r_ram = right.memory.total_bytes as f64 / GIB;
    let fmt_ram = |r: &SystemReport, gb: f64| {
        let upg = if r.memory.is_soldered_only == Some(true) {
            "soldered"
        } else if let Some(free) = r.memory.free_slots {
            if free > 0 { "open slot" } else { "socketed" }
        } else {
            "unverified slots"
        };
        format!("{gb:.0} GB ({upg})")
    };
    rows.push(ComparisonRow {
        subsystem: "Memory".to_string(),
        metric: "RAM & upgradeability".to_string(),
        left_val: fmt_ram(left, l_ram),
        right_val: fmt_ram(right, r_ram),
        winner: compare_higher_f64(Some(l_ram), Some(r_ram), 0.5),
    });

    // Storage capacity & primary SMART life
    let l_stor_gb: f64 = left
        .storage
        .iter()
        .map(|d| d.capacity_bytes as f64 / GB_DEC)
        .sum();
    let r_stor_gb: f64 = right
        .storage
        .iter()
        .map(|d| d.capacity_bytes as f64 / GB_DEC)
        .sum();
    rows.push(ComparisonRow {
        subsystem: "Storage".to_string(),
        metric: "Total capacity".to_string(),
        left_val: format!("{l_stor_gb:.0} GB"),
        right_val: format!("{r_stor_gb:.0} GB"),
        winner: compare_higher_f64(Some(l_stor_gb), Some(r_stor_gb), 16.0),
    });

    let l_life = left
        .storage
        .first()
        .and_then(|d| d.smart.as_ref()?.remaining_life_percent)
        .map(f64::from);
    let r_life = right
        .storage
        .first()
        .and_then(|d| d.smart.as_ref()?.remaining_life_percent)
        .map(f64::from);
    rows.push(ComparisonRow {
        subsystem: "Storage".to_string(),
        metric: "Primary SSD life".to_string(),
        left_val: l_life.map_or_else(|| "Unverified".to_string(), |v| format!("{v:.0}%")),
        right_val: r_life.map_or_else(|| "Unverified".to_string(), |v| format!("{v:.0}%")),
        winner: compare_higher_f64(l_life, r_life, 2.0),
    });

    // CPU & idle temperature
    rows.push(ComparisonRow {
        subsystem: "Processor".to_string(),
        metric: "CPU model".to_string(),
        left_val: left
            .cpu
            .model
            .clone()
            .unwrap_or_else(|| "Unknown".to_string()),
        right_val: right
            .cpu
            .model
            .clone()
            .unwrap_or_else(|| "Unknown".to_string()),
        winner: ComparisonWinner::Info,
    });

    let l_temp = left.thermals.cpu_temp_c.map(f64::from);
    let r_temp = right.thermals.cpu_temp_c.map(f64::from);
    rows.push(ComparisonRow {
        subsystem: "Thermals".to_string(),
        metric: "Idle temperature".to_string(),
        left_val: l_temp.map_or_else(|| "Unavailable".to_string(), |v| format!("{v:.0}°C")),
        right_val: r_temp.map_or_else(|| "Unavailable".to_string(), |v| format!("{v:.0}°C")),
        winner: compare_lower_f64(l_temp, r_temp, 3.0),
    });

    // GPU health
    let l_gpu_ok = !left.gpus.iter().any(|g| !g.healthy);
    let r_gpu_ok = !right.gpus.iter().any(|g| !g.healthy);
    let fmt_gpu = |r: &SystemReport, ok: bool| {
        let names = r
            .gpus
            .iter()
            .map(|g| g.name.as_str())
            .collect::<Vec<_>>()
            .join(" + ");
        if names.is_empty() {
            "None".to_string()
        } else if ok {
            names
        } else {
            format!("{names} (Fault)")
        }
    };
    rows.push(ComparisonRow {
        subsystem: "Graphics".to_string(),
        metric: "GPU status".to_string(),
        left_val: fmt_gpu(left, l_gpu_ok),
        right_val: fmt_gpu(right, r_gpu_ok),
        winner: match (l_gpu_ok, r_gpu_ok) {
            (true, false) => ComparisonWinner::Left,
            (false, true) => ComparisonWinner::Right,
            _ => ComparisonWinner::Info,
        },
    });

    // Display EDID
    let fmt_disp = |r: &SystemReport| {
        r.displays
            .iter()
            .find(|d| d.is_internal)
            .or_else(|| r.displays.first())
            .map_or_else(
                || "Unavailable".to_string(),
                |d| {
                    let res = d
                        .resolution_px
                        .map_or_else(|| "?".to_string(), |(w, h)| format!("{w}x{h}"));
                    let hz = d
                        .refresh_hz
                        .map_or_else(String::new, |h| format!(" @ {h:.0} Hz"));
                    format!("{res}{hz}")
                },
            )
    };
    let l_hz = left
        .displays
        .iter()
        .find(|d| d.is_internal)
        .or_else(|| left.displays.first())
        .and_then(|d| d.refresh_hz)
        .map(f64::from);
    let r_hz = right
        .displays
        .iter()
        .find(|d| d.is_internal)
        .or_else(|| right.displays.first())
        .and_then(|d| d.refresh_hz)
        .map(f64::from);
    rows.push(ComparisonRow {
        subsystem: "Display".to_string(),
        metric: "Internal panel".to_string(),
        left_val: fmt_disp(left),
        right_val: fmt_disp(right),
        winner: compare_higher_f64(l_hz, r_hz, 1.0),
    });

    // Ownership & Locks
    let is_locked = |r: &SystemReport| {
        r.security.mdm_enrolled == Some(true)
            || r.security.autopilot_or_dep == Some(true)
            || r.security.activation_lock == Some(true)
            || r.security.computrace_active == Some(true)
    };
    let l_locked = is_locked(left);
    let r_locked = is_locked(right);
    rows.push(ComparisonRow {
        subsystem: "Ownership".to_string(),
        metric: "Corporate / activation locks".to_string(),
        left_val: if l_locked { "Locked" } else { "Clear" }.to_string(),
        right_val: if r_locked { "Locked" } else { "Clear" }.to_string(),
        winner: match (l_locked, r_locked) {
            (false, true) => ComparisonWinner::Left,
            (true, false) => ComparisonWinner::Right,
            _ => ComparisonWinner::Tie,
        },
    });

    ReportComparison {
        left_title: format_title(left),
        right_title: format_title(right),
        left_zone: lv.zone,
        right_zone: rv.zone,
        left_score: lv.score,
        right_score: rv.score,
        score_delta: i16::from(lv.score) - i16::from(rv.score),
        rows,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load_fixture(name: &str) -> SystemReport {
        let path = format!("{}/../../fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        let raw = std::fs::read_to_string(&path).expect("fixture exists");
        serde_json::from_str(&raw).expect("fixture parses")
    }

    #[test]
    fn compares_mint_thinkpad_ahead_of_worn_xps_and_locked_elitebook() {
        let mint = load_fixture("mint_thinkpad_t14.json");
        let xps = load_fixture("needs_heavy_work_xps.json");
        let cmp = compare_reports(&mint, &xps);

        assert!(cmp.score_delta > 20);
        assert_eq!(cmp.rows[0].winner, ComparisonWinner::Left);
        assert!(
            cmp.rows
                .iter()
                .any(|r| r.metric == "Health" && r.winner == ComparisonWinner::Left)
        );

        let corp = load_fixture("corporate_brick_autopilot.json");
        let cmp_lock = compare_reports(&mint, &corp);
        assert!(
            cmp_lock
                .rows
                .iter()
                .any(|r| r.subsystem == "Ownership" && r.winner == ComparisonWinner::Left)
        );
    }
}
