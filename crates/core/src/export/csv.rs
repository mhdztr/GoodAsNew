//! RFC-4180 inventory CSV exporter and side-by-side comparison / refurbishment proof exporters.

use std::fmt::Write as _;

use crate::export::{GIB, format_identity_title};
use crate::schema::{ComparisonWinner, ReportComparison, SystemReport, Verdict, VerdictZone};

fn csv_escape(field: &str) -> String {
    if field.contains(',') || field.contains('"') || field.contains('\n') || field.contains('\r') {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

/// Exports a batch of `(SystemReport, Verdict)` pairs into a clean RFC-4180 CSV spreadsheet
/// for flippers and refurbishers.
pub fn export_inventory_csv(entries: &[(SystemReport, Verdict)]) -> String {
    let mut out = String::from(
        "timestamp,model,serial,cpu,ram_gb,ram_slots,storage_gb,ssd_life_pct,battery_pct,battery_cycles,ownership_lock,verdict_zone,score,receipt_code\n",
    );

    for (report, verdict) in entries {
        let model = format_identity_title(report);
        let serial = report.identity.serial_number.as_deref().unwrap_or("");
        let cpu = report.cpu.model.as_deref().unwrap_or("");
        let ram_gb = format!("{:.0}", report.memory.total_bytes as f64 / GIB);
        let ram_slots = if report.memory.is_soldered_only == Some(true) {
            "soldered".to_string()
        } else if let (Some(occ), Some(tot)) =
            (report.memory.occupied_slots, report.memory.total_slots)
        {
            format!("{occ}/{tot}")
        } else {
            String::new()
        };

        let storage_gb = report
            .storage
            .first()
            .map(|d| format!("{:.0}", d.capacity_bytes as f64 / 1_000_000_000.0))
            .unwrap_or_default();
        let ssd_life = report
            .storage
            .first()
            .and_then(|d| d.smart.as_ref()?.remaining_life_percent)
            .map(|v| v.to_string())
            .unwrap_or_default();

        let bat_pct = report
            .battery
            .as_ref()
            .and_then(|b| b.health_percent)
            .map(|v| format!("{v:.1}"))
            .unwrap_or_default();
        let bat_cyc = report
            .battery
            .as_ref()
            .and_then(|b| b.cycle_count)
            .map(|v| v.to_string())
            .unwrap_or_default();

        let locked = report.security.mdm_enrolled == Some(true)
            || report.security.autopilot_or_dep == Some(true)
            || report.security.activation_lock == Some(true)
            || report.security.computrace_active == Some(true)
            || report.security.bios_password_set == Some(true);
        let lock_str = if locked { "LOCKED" } else { "clear" };

        let zone = match verdict.zone {
            VerdictZone::Green => "green",
            VerdictZone::Yellow => "yellow",
            VerdictZone::Red => "red",
        };
        let receipt = report
            .fingerprint
            .as_ref()
            .map(|f| f.short_code.as_str())
            .unwrap_or("");

        let cols = [
            report.collected_at.as_str(),
            model.as_str(),
            serial,
            cpu,
            ram_gb.as_str(),
            ram_slots.as_str(),
            storage_gb.as_str(),
            ssd_life.as_str(),
            bat_pct.as_str(),
            bat_cyc.as_str(),
            lock_str,
            zone,
            &verdict.score.to_string(),
            receipt,
        ];
        let line = cols
            .iter()
            .map(|c| csv_escape(c))
            .collect::<Vec<_>>()
            .join(",");
        let _ = writeln!(out, "{line}");
    }

    out
}

/// Renders a side-by-side comparison / before-after refurbishment proof as Markdown.
pub fn export_comparison_markdown(cmp: &ReportComparison) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "# GoodAsNew Comparison: {} vs {}\n",
        cmp.left_title, cmp.right_title
    );
    let delta_str = if cmp.score_delta > 0 {
        format!("+{} pts for {}", cmp.score_delta, cmp.left_title)
    } else if cmp.score_delta < 0 {
        format!("+{} pts for {}", -cmp.score_delta, cmp.right_title)
    } else {
        "Tied condition score".to_string()
    };
    let _ = writeln!(
        out,
        "**Score:** {} ({}/100) vs {} ({}/100) — {delta_str}\n",
        cmp.left_title, cmp.left_score, cmp.right_title, cmp.right_score
    );
    let _ = writeln!(
        out,
        "| Subsystem | Metric | {} | {} | Better |",
        cmp.left_title, cmp.right_title
    );
    let _ = writeln!(out, "| :--- | :--- | :--- | :--- | :--- |");
    for row in &cmp.rows {
        let better = match row.winner {
            ComparisonWinner::Left => "Left",
            ComparisonWinner::Right => "Right",
            ComparisonWinner::Tie => "Tie",
            ComparisonWinner::Info => "—",
        };
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {better} |",
            row.subsystem, row.metric, row.left_val, row.right_val
        );
    }
    let _ = writeln!(out, "\n---\n*Generated offline by GoodAsNew*");
    out
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Renders a self-contained offline HTML comparison / refurbishment proof sheet.
pub fn export_comparison_html(cmp: &ReportComparison) -> String {
    let mut rows_html = String::new();
    for row in &cmp.rows {
        let l_cls = if row.winner == ComparisonWinner::Left {
            "win"
        } else {
            ""
        };
        let r_cls = if row.winner == ComparisonWinner::Right {
            "win"
        } else {
            ""
        };
        let _ = writeln!(
            rows_html,
            "<tr><td class=\"muted\">{}</td><td>{}</td><td class=\"{l_cls}\">{}</td><td class=\"{r_cls}\">{}</td></tr>",
            escape_html(&row.subsystem),
            escape_html(&row.metric),
            escape_html(&row.left_val),
            escape_html(&row.right_val),
        );
    }

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>GoodAsNew Comparison — {lt} vs {rt}</title>
<style>
  body {{ font-family: system-ui, -apple-system, sans-serif; background: #101012; color: #f4f4f6; margin: 0; padding: 32px; }}
  .wrap {{ max-width: 920px; margin: 0 auto; }}
  h1 {{ font-size: 22px; font-weight: 500; margin: 0 0 6px; }}
  p {{ color: #9a9aa6; font-size: 14px; margin: 0 0 24px; }}
  table {{ width: 100%; border-collapse: collapse; background: #151518; border: 1px solid #26262c; border-radius: 8px; overflow: hidden; font-size: 13px; }}
  th, td {{ padding: 10px 14px; border-bottom: 1px solid #26262c; text-align: left; }}
  th {{ color: #9a9aa6; font-weight: 500; background: #121215; }}
  .muted {{ color: #7e7e8a; }}
  .win {{ color: #22c55e; font-weight: 500; }}
  footer {{ margin-top: 20px; font-size: 12px; color: #7e7e8a; font-family: ui-monospace, monospace; }}
</style>
</head>
<body>
<div class="wrap">
  <h1>{lt} ({ls}/100) vs {rt} ({rs}/100)</h1>
  <p>GoodAsNew offline hardware comparison &amp; refurbishment proof</p>
  <table>
    <thead><tr><th>Subsystem</th><th>Metric</th><th>{lt}</th><th>{rt}</th></tr></thead>
    <tbody>
{rows_html}    </tbody>
  </table>
  <footer>Generated offline by GoodAsNew · Zero network telemetry</footer>
</div>
</body>
</html>"#,
        lt = escape_html(&cmp.left_title),
        rt = escape_html(&cmp.right_title),
        ls = cmp.left_score,
        rs = cmp.right_score,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{attach_fingerprint, compare_reports, evaluate_verdict};

    fn load_fixture(name: &str) -> SystemReport {
        let path = format!("{}/../../fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        let raw = std::fs::read_to_string(&path).expect("fixture exists");
        serde_json::from_str(&raw).expect("fixture parses")
    }

    #[test]
    fn exports_rfc4180_inventory_csv_and_comparison_sheets() {
        let mint = attach_fingerprint(&load_fixture("mint_thinkpad_t14.json"));
        let xps = attach_fingerprint(&load_fixture("needs_heavy_work_xps.json"));
        let entries = vec![
            (mint.clone(), evaluate_verdict(&mint)),
            (xps.clone(), evaluate_verdict(&xps)),
        ];

        let csv = export_inventory_csv(&entries);
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with("timestamp,model,serial,"));
        assert!(lines[1].contains("ThinkPad T14 Gen 4"));
        assert!(lines[1].contains("GAN-"));
        assert!(lines[2].contains("XPS 15 9520"));

        let cmp = compare_reports(&mint, &xps);
        let md = export_comparison_markdown(&cmp);
        let html = export_comparison_html(&cmp);
        assert!(md.contains("ThinkPad T14 Gen 4"));
        assert!(html.contains("<table"));
        assert!(!html.contains("http://"));
    }
}
