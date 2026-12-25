use std::fmt::Write;

use crate::export::{format_gb, format_identity_title};
use crate::schema::{FindingSeverity, SystemReport, Verdict, VerdictZone};

/// Escapes untrusted hardware strings for safe HTML embedding.
pub fn escape_html(input: &str) -> String {
    let mut escaped = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(ch),
        }
    }
    escaped
}

/// Renders a 100% offline, self-contained HTML inspection report styled per `.agents/DESIGN.md`.
pub fn export_html(report: &SystemReport, verdict: &Verdict) -> String {
    let mut out = String::with_capacity(8192);
    let title = escape_html(&format_identity_title(report));
    let headline = escape_html(&verdict.headline);
    let summary = escape_html(&verdict.summary);
    let (zone_class, zone_label) = match verdict.zone {
        VerdictZone::Green => ("zone-green", "GREEN"),
        VerdictZone::Yellow => ("zone-yellow", "YELLOW"),
        VerdictZone::Red => ("zone-red", "RED"),
    };
    let privacy_badge = if report.probe_meta.redacted {
        "Privacy Shield ON"
    } else {
        "UNREDACTED"
    };

    let _ = writeln!(
        out,
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>GoodAsNew Report — {title}</title>
<style>
  :root {{
    --bg: #111214;
    --surface: #181a1d;
    --border: rgba(244, 244, 245, 0.10);
    --text: #f4f4f5;
    --muted: #a1a1aa;
    --subtle: #71717a;
    --green: #22c55e;
    --green-bg: rgba(34, 197, 94, 0.10);
    --green-bd: rgba(34, 197, 94, 0.30);
    --yellow: #eab308;
    --yellow-bg: rgba(234, 179, 8, 0.10);
    --yellow-bd: rgba(234, 179, 8, 0.30);
    --red: #ef4444;
    --red-bg: rgba(239, 68, 68, 0.10);
    --red-bd: rgba(239, 68, 68, 0.30);
  }}
  @media print {{
    :root {{
      --bg: #ffffff;
      --surface: #f7f7f8;
      --border: rgba(24, 24, 27, 0.14);
      --text: #141416;
      --muted: #52525b;
      --subtle: #71717a;
    }}
  }}
  * {{ box-sizing: border-box; }}
  body {{
    margin: 0;
    background: var(--bg);
    color: var(--text);
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    line-height: 1.5;
    padding: 24px;
  }}
  .wrap {{ max-width: 960px; margin: 0 auto; display: flex; flex-direction: column; gap: 20px; }}
  .mono {{ font-family: ui-monospace, "SFMono-Regular", Menlo, Consolas, monospace; font-variant-numeric: tabular-nums; }}
  header {{ display: flex; justify-content: space-between; align-items: center; gap: 12px; border-bottom: 1px solid var(--border); padding-bottom: 16px; }}
  h1 {{ margin: 0; font-size: 20px; font-weight: 600; letter-spacing: -0.02em; }}
  .meta {{ font-size: 12px; color: var(--muted); }}
  .chip {{ display: inline-block; padding: 4px 10px; border-radius: 6px; border: 1px solid var(--border); background: var(--surface); font-size: 12px; color: var(--muted); }}
  .verdict {{ border-radius: 16px; padding: 20px 24px; border: 1px solid var(--border); }}
  .zone-green {{ background: var(--green-bg); border-color: var(--green-bd); }}
  .zone-yellow {{ background: var(--yellow-bg); border-color: var(--yellow-bd); }}
  .zone-red {{ background: var(--red-bg); border-color: var(--red-bd); }}
  .verdict-top {{ display: flex; justify-content: space-between; align-items: baseline; gap: 12px; }}
  .verdict h2 {{ margin: 4px 0 8px 0; font-size: 22px; font-weight: 600; letter-spacing: -0.02em; }}
  .verdict p {{ margin: 0; color: var(--muted); font-size: 14px; }}
  .grid {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(210px, 1fr)); gap: 16px; }}
  .card {{ background: var(--surface); border: 1px solid var(--border); border-radius: 12px; padding: 16px 20px; }}
  .card-label {{ font-size: 12px; color: var(--muted); margin-bottom: 6px; }}
  .card-val {{ font-size: 16px; font-weight: 600; }}
  .card-sub {{ font-size: 12px; color: var(--subtle); margin-top: 4px; }}
  table {{ width: 100%; border-collapse: collapse; background: var(--surface); border: 1px solid var(--border); border-radius: 12px; overflow: hidden; }}
  th, td {{ text-align: left; padding: 10px 14px; border-bottom: 1px solid var(--border); font-size: 13px; vertical-align: top; }}
  th {{ color: var(--muted); font-weight: 500; }}
  tr:last-child td {{ border-bottom: 0; }}
  .sev-critical {{ color: var(--red); font-weight: 600; }}
  .sev-warning {{ color: var(--yellow); font-weight: 600; }}
  .sev-positive {{ color: var(--green); font-weight: 600; }}
  .sev-info {{ color: var(--muted); font-weight: 500; }}
  footer {{ font-size: 12px; color: var(--subtle); border-top: 1px solid var(--border); padding-top: 12px; }}
</style>
</head>
<body>
<div class="wrap">
  <header>
    <div>
      <h1>GoodAsNew · {title}</h1>
      <div class="meta mono">{} · {} ({}) · {:?}</div>
    </div>
    <span class="chip mono">{privacy_badge}</span>
  </header>

  <section class="verdict {zone_class}">
    <div class="verdict-top">
      <span class="meta mono">Verdict · {zone_label}</span>
      <span class="chip mono">Score {}/100</span>
    </div>
    <h2>{headline}</h2>
    <p>{summary}</p>
  </section>

  <section class="grid">"#,
        escape_html(&report.collected_at),
        escape_html(&report.probe_meta.os_name),
        escape_html(&report.probe_meta.architecture),
        report.probe_meta.privilege_tier,
        verdict.score
    );

    // 4 Health Summary Cards
    let bat_val = report
        .battery
        .as_ref()
        .and_then(|b| b.health_percent)
        .map_or_else(|| "N/A".to_string(), |h| format!("{h:.1}%"));
    let bat_sub = report.battery.as_ref().map_or_else(
        || "No battery detected".to_string(),
        |b| {
            format!(
                "Cycles: {}",
                b.cycle_count
                    .map_or_else(|| "Unknown".to_string(), |c| c.to_string())
            )
        },
    );
    let _ = writeln!(
        out,
        r#"    <div class="card"><div class="card-label">Battery health</div><div class="card-val mono">{bat_val}</div><div class="card-sub">{bat_sub}</div></div>"#
    );

    let storage_val = report
        .storage
        .first()
        .and_then(|d| d.smart.as_ref()?.remaining_life_percent)
        .map_or_else(
            || {
                if report.storage.is_empty() {
                    "None".to_string()
                } else {
                    "Unverified".to_string()
                }
            },
            |l| format!("{l}% life"),
        );
    let storage_sub = report.storage.first().map_or_else(
        || "No internal storage".to_string(),
        |d| {
            format!(
                "{} ({})",
                escape_html(&d.model),
                format_gb(d.capacity_bytes)
            )
        },
    );
    let _ = writeln!(
        out,
        r#"    <div class="card"><div class="card-label">Primary storage</div><div class="card-val mono">{storage_val}</div><div class="card-sub">{storage_sub}</div></div>"#
    );

    let ram_val = if report.memory.total_bytes > 0 {
        format_gb(report.memory.total_bytes)
    } else {
        "Unknown".to_string()
    };
    let ram_sub = if report.memory.is_soldered_only == Some(true) {
        "Soldered (0 free slots)".to_string()
    } else if let (Some(occ), Some(tot)) = (report.memory.occupied_slots, report.memory.total_slots)
    {
        format!("{occ}/{tot} slots populated")
    } else {
        report
            .memory
            .memory_type
            .clone()
            .unwrap_or_else(|| "Slot layout unverified".to_string())
    };
    let _ = writeln!(
        out,
        r#"    <div class="card"><div class="card-label">Memory &amp; slots</div><div class="card-val mono">{ram_val}</div><div class="card-sub">{}</div></div>"#,
        escape_html(&ram_sub)
    );

    let lock_val = if report.security.mdm_enrolled == Some(true)
        || report.security.autopilot_or_dep == Some(true)
        || report.security.activation_lock == Some(true)
    {
        "Lock detected"
    } else {
        "Clear"
    };
    let cpu_sub = escape_html(report.cpu.model.as_deref().unwrap_or("Unknown CPU"));
    let _ = writeln!(
        out,
        r#"    <div class="card"><div class="card-label">Ownership status</div><div class="card-val">{lock_val}</div><div class="card-sub">{cpu_sub}</div></div>"#
    );

    let _ = writeln!(out, "  </section>");

    // Findings table
    let _ = writeln!(
        out,
        r#"  <table>
    <thead><tr><th>Severity</th><th>Finding</th><th>Detail &amp; leverage</th></tr></thead>
    <tbody>"#
    );
    for f in &verdict.findings {
        let (sev_cls, sev_txt) = match f.severity {
            FindingSeverity::Critical => ("sev-critical", "CRITICAL"),
            FindingSeverity::Warning => ("sev-warning", "WARNING"),
            FindingSeverity::Positive => ("sev-positive", "OK"),
            FindingSeverity::Info => ("sev-info", "INFO"),
        };
        let leverage = f
            .leverage_note
            .as_deref()
            .map(|n| {
                format!(
                    "<div class=\"meta\" style=\"margin-top:4px\">{}</div>",
                    escape_html(n)
                )
            })
            .unwrap_or_default();
        let _ = writeln!(
            out,
            r#"      <tr><td class="{sev_cls} mono">{sev_txt}</td><td>{}</td><td>{}{leverage}</td></tr>"#,
            escape_html(&f.title),
            escape_html(&f.detail)
        );
    }
    let _ = writeln!(out, "    </tbody>\n  </table>");

    if let Some(chk) = &report.physical_checklist {
        let fmt_opt = |v: Option<bool>| match v {
            Some(true) => "Passed",
            Some(false) => "Issue reported",
            None => "Not tested",
        };
        let ports = if chk.ports_checked.is_empty() {
            "None checked".to_string()
        } else {
            escape_html(&chk.ports_checked.join(", "))
        };
        let power_row = chk
            .power_drain
            .as_ref()
            .map(|pd| {
                let delta = match (pd.start_charge_pct, pd.end_charge_pct) {
                    (Some(s), Some(e)) => format!("{s:.0}% to {e:.0}%"),
                    _ => "n/a".to_string(),
                };
                let charger = pd
                    .charger_negotiated_w
                    .map_or_else(|| "Battery only".to_string(), |w| format!("{w}W negotiated"));
                format!(
                    r#"<tr><td>Power drain ({}s)</td><td class="mono">{delta} · {charger}</td></tr>"#,
                    pd.duration_secs
                )
            })
            .unwrap_or_default();
        let ram_row = chk
            .ram_sweep
            .as_ref()
            .map(|r| {
                let mib = r.bytes_tested / (1024 * 1024);
                let res = if r.bit_errors == 0 {
                    format!("{mib} MiB · 0 errors")
                } else {
                    format!("{mib} MiB · {} bit errors", r.bit_errors)
                };
                format!(r#"<tr><td>RAM integrity sweep</td><td class="mono">{res}</td></tr>"#)
            })
            .unwrap_or_default();
        let touch_row = chk
            .touchscreen_passed
            .map(|ok| {
                format!(
                    r#"<tr><td>Touchscreen digitizer</td><td class="mono">{}</td></tr>"#,
                    if ok { "Passed" } else { "Issue reported" }
                )
            })
            .unwrap_or_default();
        let thermal_row = chk
            .thermal_stress
            .as_ref()
            .map(|ts| {
                let peak = ts
                    .peak_temp_c
                    .map_or_else(|| "n/a".to_string(), |t| format!("{t:.1}°C"));
                let fan = ts
                    .max_fan_rpm
                    .map_or_else(|| "n/a".to_string(), |r| format!("{r} RPM"));
                format!(
                    r#"<tr><td>Thermal stress ({}s)</td><td class="mono">{} · Peak {peak} · Fan {fan}</td></tr>"#,
                    ts.duration_secs,
                    if ts.passed { "Passed" } else { "Warning" }
                )
            })
            .unwrap_or_default();
        let storage_row = chk
            .storage_bench
            .as_ref()
            .map(|sb| {
                format!(
                    r#"<tr><td>Storage speed check</td><td class="mono">{} · {:.0} MB/s R · {:.0} MB/s W · {:.0} ms stall</td></tr>"#,
                    if sb.passed { "Passed" } else { "Slow/Stalled" },
                    sb.seq_read_mb_s,
                    sb.seq_write_mb_s,
                    sb.max_stall_ms
                )
            })
            .unwrap_or_default();
        let gpu_row = chk
            .gpu_sanity
            .as_ref()
            .map(|g| {
                format!(
                    r#"<tr><td>GPU 3D sanity</td><td class="mono">{} · {} ({:.0} FPS)</td></tr>"#,
                    if g.passed { "Passed" } else { "Issue" },
                    escape_html(&g.renderer),
                    g.avg_fps
                )
            })
            .unwrap_or_default();
        let wireless_row = chk
            .wireless_check
            .as_ref()
            .map(|w| {
                let rssi = w
                    .wifi_rssi_dbm
                    .map_or_else(|| "n/a".to_string(), |r| format!("{r} dBm"));
                format!(
                    r#"<tr><td>Wireless &amp; Bluetooth</td><td class="mono">{} · Wi-Fi {rssi}</td></tr>"#,
                    if w.passed { "Passed" } else { "Warning" }
                )
            })
            .unwrap_or_default();
        let notes_row = chk
            .notes
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|n| format!("<tr><td>Notes</td><td>{}</td></tr>", escape_html(n)))
            .unwrap_or_default();
        let _ = writeln!(
            out,
            r#"  <table>
    <thead><tr><th>Physical meetup test</th><th>Result</th></tr></thead>
    <tbody>
      <tr><td>Dead pixels &amp; bleed</td><td class="mono">{}</td></tr>
      <tr><td>Keyboard</td><td class="mono">{}</td></tr>
      <tr><td>Audio &amp; microphone</td><td class="mono">{}</td></tr>
      <tr><td>Webcam</td><td class="mono">{}</td></tr>
      <tr><td>Ports &amp; body</td><td>{ports}</td></tr>
      {power_row}
      {ram_row}
      {thermal_row}
      {storage_row}
      {gpu_row}
      {wireless_row}
      {touch_row}
      {notes_row}
    </tbody>
  </table>"#,
            fmt_opt(chk.dead_pixels_passed),
            fmt_opt(chk.keyboard_passed),
            fmt_opt(chk.audio_mic_passed),
            fmt_opt(chk.webcam_passed),
        );
    }

    let receipt = report
        .fingerprint
        .as_ref()
        .map(|fp| format!(" · Receipt: {}", escape_html(&fp.short_code)))
        .unwrap_or_default();

    let _ = writeln!(
        out,
        r#"  <footer class="mono">Generated offline by GoodAsNew v{}{} · Zero network telemetry</footer>
</div>
</body>
</html>"#,
        escape_html(&report.schema_version),
        receipt
    );

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verdict::evaluate_verdict;

    fn load_fixture(name: &str) -> SystemReport {
        let path = format!("{}/../../fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        let raw = std::fs::read_to_string(&path).expect("fixture should exist");
        serde_json::from_str(&raw).expect("fixture should parse")
    }

    #[test]
    fn exports_offline_html_and_escapes_untrusted_strings() {
        let mut report = load_fixture("mint_thinkpad_t14.json");
        report.identity.model = Some("<script>alert(1)</script>ThinkPad".to_string());
        let verdict = evaluate_verdict(&report);
        let html = export_html(&report, &verdict);

        assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;ThinkPad"));
        assert!(!html.contains("<script>alert(1)</script>"));
        assert!(!html.contains("http://"));
        assert!(!html.contains("https://"));
        assert!(html.contains("zone-green"));
    }

    #[test]
    fn renders_and_escapes_physical_checklist_in_html() {
        let mut report = load_fixture("mint_thinkpad_t14.json");
        report.physical_checklist = Some(crate::schema::PhysicalChecklist {
            dead_pixels_passed: Some(true),
            keyboard_passed: Some(true),
            audio_mic_passed: Some(true),
            webcam_passed: Some(false),
            ports_checked: vec!["USB-A".to_string()],
            notes: Some("<img src=x onerror=alert(1)>clean".to_string()),
            ..Default::default()
        });
        let verdict = evaluate_verdict(&report);
        let html = export_html(&report, &verdict);
        assert!(html.contains("Physical meetup test"));
        assert!(html.contains("&lt;img src=x onerror=alert(1)&gt;clean"));
        assert!(!html.contains("<img src=x"));
    }
}
