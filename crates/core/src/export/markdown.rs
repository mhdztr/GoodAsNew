use std::fmt::Write;

use crate::export::{format_gb, format_identity_title};
use crate::schema::{FindingSeverity, SystemReport, Verdict, VerdictZone};

/// Renders a clean Markdown inspection report ready for Marketplace, Reddit, or GitHub issues.
pub fn export_markdown(report: &SystemReport, verdict: &Verdict) -> String {
    let mut out = String::with_capacity(2048);
    let title = format_identity_title(report);
    let zone_label = match verdict.zone {
        VerdictZone::Green => "GREEN",
        VerdictZone::Yellow => "YELLOW",
        VerdictZone::Red => "RED",
    };
    let privacy = if report.probe_meta.redacted {
        "Privacy Shield ON (serials/MACs masked)"
    } else {
        "UNREDACTED (contains full serials/MACs)"
    };

    let _ = writeln!(out, "# GoodAsNew Inspection — {title}\n");
    let _ = writeln!(
        out,
        "**Verdict [{zone_label}]: {}** (Score: {}/100)  ",
        verdict.headline, verdict.score
    );
    let _ = writeln!(out, "{}\n", verdict.summary);
    let _ = writeln!(
        out,
        "- **Scanned:** `{}` on `{}` (`{}`) | **Privilege:** `{:?}` | **Privacy:** {privacy}\n",
        report.collected_at,
        report.probe_meta.os_name,
        report.probe_meta.architecture,
        report.probe_meta.privilege_tier
    );

    let _ = writeln!(out, "## Quick Specs & Upgradeability\n");
    let _ = writeln!(out, "| Subsystem | Summary |");
    let _ = writeln!(out, "| :--- | :--- |");

    let cpu_line = report
        .cpu
        .model
        .as_deref()
        .unwrap_or("Unknown CPU")
        .to_string();
    let cores_str = match (report.cpu.physical_cores, report.cpu.logical_threads) {
        (Some(c), Some(t)) => format!(" ({c}C / {t}T)"),
        _ => String::new(),
    };
    let _ = writeln!(out, "| **CPU** | {cpu_line}{cores_str} |");

    let ram_str = format_ram_summary(report);
    let _ = writeln!(out, "| **Memory** | {ram_str} |");

    let bat_str = format_battery_summary(report);
    let _ = writeln!(out, "| **Battery** | {bat_str} |");

    let storage_str = format_storage_summary(report);
    let _ = writeln!(out, "| **Storage** | {storage_str} |");

    let gpu_str = if report.gpus.is_empty() {
        "None detected".to_string()
    } else {
        report
            .gpus
            .iter()
            .map(|g| {
                if g.healthy {
                    g.name.clone()
                } else {
                    format!("{} [FAULT]", g.name)
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let _ = writeln!(out, "| **GPU** | {gpu_str} |");

    let disp_str = format_display_summary(report);
    let _ = writeln!(out, "| **Display** | {disp_str} |");

    let sec_str = format_security_summary(report);
    let _ = writeln!(out, "| **Ownership & Security** | {sec_str} |\n");

    let _ = writeln!(out, "## Verdict Findings\n");
    if verdict.findings.is_empty() {
        let _ = writeln!(out, "- No findings recorded.\n");
    } else {
        for f in &verdict.findings {
            let sev = match f.severity {
                FindingSeverity::Critical => "CRITICAL",
                FindingSeverity::Warning => "WARNING",
                FindingSeverity::Positive => "OK",
                FindingSeverity::Info => "INFO",
            };
            let _ = writeln!(out, "- **[{sev}] {}** — {}", f.title, f.detail);
            if let Some(note) = &f.leverage_note {
                let _ = writeln!(out, "  - *Note:* {note}");
            }
        }
        let _ = writeln!(out);
    }

    if let Some(chk) = &report.physical_checklist {
        let _ = writeln!(out, "## Physical Meetup Checklist\n");
        let fmt_opt = |v: Option<bool>| match v {
            Some(true) => "Passed",
            Some(false) => "Issue reported",
            None => "Not tested",
        };
        let _ = writeln!(
            out,
            "- **Dead pixels / display:** {}",
            fmt_opt(chk.dead_pixels_passed)
        );
        let _ = writeln!(out, "- **Keyboard:** {}", fmt_opt(chk.keyboard_passed));
        let _ = writeln!(out, "- **Audio & mic:** {}", fmt_opt(chk.audio_mic_passed));
        let _ = writeln!(out, "- **Webcam:** {}", fmt_opt(chk.webcam_passed));
        if !chk.ports_checked.is_empty() {
            let _ = writeln!(
                out,
                "- **Verified ports & body:** {}",
                chk.ports_checked.join(", ")
            );
        }
        if let Some(pd) = &chk.power_drain {
            let delta = match (pd.start_charge_pct, pd.end_charge_pct) {
                (Some(s), Some(e)) => format!("{s:.0}% -> {e:.0}%"),
                _ => "n/a".to_string(),
            };
            let charger = pd
                .charger_negotiated_w
                .map_or_else(|| "Unplugged".to_string(), |w| format!("{w}W PD"));
            let _ = writeln!(
                out,
                "- **Power drain test ({}s):** Charge {delta} · Charger: {charger}",
                pd.duration_secs
            );
        }
        if let Some(hz) = chk.display_measured_hz {
            let _ = writeln!(out, "- **Display measured refresh:** {hz:.1} Hz");
        }
        if let Some(touch) = chk.touchscreen_passed {
            let _ = writeln!(
                out,
                "- **Touchscreen digitizer:** {}",
                if touch { "Passed" } else { "Issue reported" }
            );
        }
        if let Some(ram) = &chk.ram_sweep {
            let mib = ram.bytes_tested / (1024 * 1024);
            let _ = writeln!(
                out,
                "- **RAM integrity sweep ({mib} MiB, {} passes):** {}",
                ram.passes_completed,
                if ram.bit_errors == 0 {
                    "0 errors (Passed)".to_string()
                } else {
                    format!("{} bit errors (FAILED)", ram.bit_errors)
                }
            );
        }
        if let Some(ts) = &chk.thermal_stress {
            let peak = ts
                .peak_temp_c
                .map_or_else(|| "n/a".to_string(), |t| format!("{t:.1}°C"));
            let fan = ts
                .max_fan_rpm
                .map_or_else(|| "n/a".to_string(), |r| format!("{r} RPM"));
            let _ = writeln!(
                out,
                "- **Thermal stress ({}s):** {} (Peak {peak} · Max fan {fan}{})",
                ts.duration_secs,
                if ts.passed { "Passed" } else { "Warning" },
                if ts.throttled { " · Throttled" } else { "" }
            );
        }
        if let Some(sb) = &chk.storage_bench {
            let _ = writeln!(
                out,
                "- **Storage speed check:** {} ({:.0} MB/s read · {:.0} MB/s write · {:.0} ms max stall)",
                if sb.passed { "Passed" } else { "Slow/Stalled" },
                sb.seq_read_mb_s,
                sb.seq_write_mb_s,
                sb.max_stall_ms
            );
        }
        if let Some(gpu) = &chk.gpu_sanity {
            let _ = writeln!(
                out,
                "- **GPU 3D sanity:** {} ({}, {:.0} FPS{})",
                if gpu.passed { "Passed" } else { "Issue" },
                gpu.renderer,
                gpu.avg_fps,
                if gpu.software_fallback {
                    " · Software renderer"
                } else {
                    ""
                }
            );
        }
        if let Some(al) = &chk.audio_loopback {
            let _ = writeln!(
                out,
                "- **Audio acoustic loopback ({}):** {} (L:{} R:{} Bass:{}, Peak {}%)",
                al.backend,
                if al.passed { "Passed" } else { "Issue" },
                if al.left_detected { "ok" } else { "miss" },
                if al.right_detected { "ok" } else { "miss" },
                if al.bass_detected { "ok" } else { "miss" },
                al.peak_mic_pct
            );
        }
        if let Some(wc) = &chk.wireless_check {
            let rssi = wc
                .wifi_rssi_dbm
                .map_or_else(|| "n/a".to_string(), |r| format!("{r} dBm"));
            let nets = wc
                .visible_networks
                .map_or_else(String::new, |n| format!(" · {n} nearby APs"));
            let _ = writeln!(
                out,
                "- **Wireless & Bluetooth live check:** {} (Wi-Fi {rssi}{nets})",
                if wc.passed { "Passed" } else { "Warning" }
            );
        }
        if !chk.usb_ports_verified.is_empty() {
            let list: Vec<String> = chk
                .usb_ports_verified
                .iter()
                .map(|p| match p.speed_mbps {
                    Some(mbps) if mbps >= 1000 => format!("{} ({} Gbps)", p.label, mbps / 1000),
                    Some(mbps) => format!("{} ({mbps} Mbps)", p.label),
                    None => p.label.clone(),
                })
                .collect();
            let _ = writeln!(
                out,
                "- **Hot-plug USB ports verified:** {}",
                list.join(", ")
            );
        }
        if let Some(notes) = chk
            .notes
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let _ = writeln!(out, "- **Notes:** {notes}");
        }
        let _ = writeln!(out);
    }

    if !report.probe_meta.locked_metrics.is_empty() {
        let _ = writeln!(out, "## Locked Metrics (Requires Elevation)\n");
        for lm in &report.probe_meta.locked_metrics {
            let _ = writeln!(out, "- `{}`: {}", lm.field_path, lm.reason);
        }
        let _ = writeln!(out);
    }

    if let Some(fp) = &report.fingerprint {
        let _ = writeln!(
            out,
            "---\n*Verification receipt: `{}` (SHA-256, offline)*\n",
            fp.short_code
        );
    }

    out
}

fn format_ram_summary(report: &SystemReport) -> String {
    let mem = &report.memory;
    if mem.total_bytes == 0 {
        return "Unknown".to_string();
    }
    let mut s = format_gb(mem.total_bytes);
    if let Some(mtype) = &mem.memory_type {
        let _ = write!(s, " {mtype}");
    }
    if let Some(speed) = mem.speed_mts {
        let _ = write!(s, "-{speed}");
    }
    if let Some(ch) = &mem.channel_mode {
        let _ = write!(s, " ({ch})");
    }
    if mem.is_soldered_only == Some(true) {
        s.push_str(" — Soldered (0 free slots)");
    } else if let (Some(occ), Some(tot)) = (mem.occupied_slots, mem.total_slots) {
        let free = mem.free_slots.unwrap_or(tot.saturating_sub(occ));
        let _ = write!(s, " — {occ}/{tot} slots used ({free} free)");
    }
    s
}

fn format_battery_summary(report: &SystemReport) -> String {
    let Some(bat) = &report.battery else {
        return "Not present (desktop / AC only)".to_string();
    };
    if !bat.present {
        return "Missing / not detected".to_string();
    }
    let health = bat.health_percent.map_or_else(
        || "Unknown health".to_string(),
        |h| format!("{h:.1}% health"),
    );
    let cycles = bat
        .cycle_count
        .map_or_else(String::new, |c| format!(", {c} cycles"));
    let cap = match (bat.full_charge_capacity_mwh, bat.design_capacity_mwh) {
        (Some(full), Some(design)) => format!(" ({full}/{design} mWh)"),
        _ => String::new(),
    };
    format!("{health}{cycles}{cap}")
}

fn format_storage_summary(report: &SystemReport) -> String {
    if report.storage.is_empty() {
        return "No internal drives detected".to_string();
    }
    let parts: Vec<String> = report
        .storage
        .iter()
        .map(|d| {
            let cap = format_gb(d.capacity_bytes);
            let life = d
                .smart
                .as_ref()
                .and_then(|s| s.remaining_life_percent)
                .map_or_else(String::new, |l| format!(", {l}% life left"));
            format!("{} ({cap} {}{life})", d.model, d.protocol.to_uppercase())
        })
        .collect();
    let free_slots = report
        .expansion_slots
        .iter()
        .filter(|s| s.available && matches!(s.slot_type.as_str(), "m2_nvme" | "sata_25"))
        .count();
    if free_slots > 0 {
        format!("{} | {free_slots} free bay(s)", parts.join("; "))
    } else {
        parts.join("; ")
    }
}

fn format_display_summary(report: &SystemReport) -> String {
    if report.displays.is_empty() {
        return "None detected".to_string();
    }
    report
        .displays
        .iter()
        .map(|d| {
            let res = d
                .resolution_px
                .map_or_else(String::new, |(w, h)| format!("{w}x{h}"));
            let hz = d
                .refresh_hz
                .map_or_else(String::new, |r| format!(" @{r:.0}Hz"));
            let panel = d
                .panel_model_id
                .as_deref()
                .map_or_else(String::new, |p| format!(" [{p}]"));
            format!(
                "{}{res}{hz}{panel}",
                if res.is_empty() { &d.name } else { "" }
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn format_security_summary(report: &SystemReport) -> String {
    let sec = &report.security;
    let mut flags = Vec::new();
    if sec.mdm_enrolled == Some(true) || sec.autopilot_or_dep == Some(true) {
        flags.push("MDM/Autopilot/DEP ENROLLED");
    } else {
        flags.push("No MDM/DEP");
    }
    if sec.activation_lock == Some(true) {
        flags.push("Activation Lock ON");
    }
    if sec.tpm_present == Some(true) {
        flags.push("TPM present");
    }
    if sec.secure_boot == Some(true) {
        flags.push("Secure Boot ON");
    }
    flags.join(" · ")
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
    fn exports_clean_markdown_for_mint_and_yellow_fixtures() {
        let mint = load_fixture("mint_thinkpad_t14.json");
        let mint_v = evaluate_verdict(&mint);
        let md = export_markdown(&mint, &mint_v);
        assert!(md.contains("ThinkPad T14 Gen 4"));
        assert!(md.contains("Verdict [GREEN]: Actually Good As New"));
        assert!(md.contains("Privacy Shield ON"));
        assert!(md.contains("B140HAN01.3"));

        let xps = load_fixture("needs_heavy_work_xps.json");
        let xps_v = evaluate_verdict(&xps);
        let xps_md = export_markdown(&xps, &xps_v);
        assert!(xps_md.contains("Verdict [YELLOW]: Needs heavy work"));
        assert!(xps_md.contains("Battery cooked at 48% health"));
    }

    #[test]
    fn renders_physical_checklist_in_markdown_when_present() {
        let mut mint = load_fixture("mint_thinkpad_t14.json");
        mint.physical_checklist = Some(crate::schema::PhysicalChecklist {
            dead_pixels_passed: Some(true),
            keyboard_passed: Some(true),
            audio_mic_passed: Some(false),
            webcam_passed: Some(true),
            ports_checked: vec!["USB-C Charging".to_string(), "HDMI".to_string()],
            notes: Some("Minor scuff on lid corner".to_string()),
            ..Default::default()
        });
        let verdict = evaluate_verdict(&mint);
        let md = export_markdown(&mint, &verdict);
        assert!(md.contains("Physical Meetup Checklist"));
        assert!(md.contains("Audio & mic:** Issue reported"));
        assert!(md.contains("USB-C Charging, HDMI"));
        assert!(md.contains("Minor scuff on lid corner"));
    }
}
