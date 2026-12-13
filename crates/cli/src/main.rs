use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process;

use goodasnew_core::{
    FindingSeverity, HardwareProbe, SystemReport, Verdict, VerdictZone, attach_fingerprint,
    compare_reports, compute_fingerprint, evaluate_verdict, export_comparison_html,
    export_comparison_markdown, export_html, export_inventory_csv, export_markdown, redact_report,
    verify_fingerprint,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct CliOutput<'a> {
    report: &'a SystemReport,
    verdict: &'a Verdict,
}

#[derive(Deserialize)]
struct WrappedReport {
    report: SystemReport,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutputMode {
    Concise,
    Full,
    Json,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExportFormat {
    Html,
    Md,
    Json,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CliOptions {
    mode: OutputMode,
    fixture: Option<String>,
    export: Option<ExportFormat>,
    output_path: Option<PathBuf>,
    redact: bool,
    elevate_hint: bool,
    show_version: bool,
    show_help: bool,
    verify_path: Option<PathBuf>,
    verify_expected: Option<String>,
    diff_paths: Option<(PathBuf, PathBuf)>,
    export_csv_dir: Option<PathBuf>,
    save_log_dir: Option<PathBuf>,
}

impl Default for CliOptions {
    fn default() -> Self {
        Self {
            mode: OutputMode::Concise,
            fixture: None,
            export: None,
            output_path: None,
            redact: true,
            elevate_hint: false,
            show_version: false,
            show_help: false,
            verify_path: None,
            verify_expected: None,
            diff_paths: None,
            export_csv_dir: None,
            save_log_dir: None,
        }
    }
}

fn parse_args<I, S>(args: I) -> Result<CliOptions, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut opts = CliOptions::default();
    let mut iter = args.into_iter().map(|s| s.as_ref().to_string());

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-V" | "--version" => opts.show_version = true,
            "-h" | "--help" => opts.show_help = true,
            "verify" => {
                let path = iter
                    .next()
                    .ok_or_else(|| "verify requires a JSON report path".to_string())?;
                opts.verify_path = Some(PathBuf::from(path));
                opts.verify_expected = iter.next();
            }
            "diff" => {
                let left = iter
                    .next()
                    .ok_or_else(|| "diff requires <before.json> <after.json>".to_string())?;
                let right = iter
                    .next()
                    .ok_or_else(|| "diff requires <before.json> <after.json>".to_string())?;
                opts.diff_paths = Some((PathBuf::from(left), PathBuf::from(right)));
            }
            "export-csv" => {
                let dir = iter
                    .next()
                    .ok_or_else(|| "export-csv requires a folder of JSON snapshots".to_string())?;
                opts.export_csv_dir = Some(PathBuf::from(dir));
            }
            "--save-log" => {
                let dir = iter
                    .next()
                    .ok_or_else(|| "--save-log requires a destination directory".to_string())?;
                opts.save_log_dir = Some(PathBuf::from(dir));
            }
            "--concise" => opts.mode = OutputMode::Concise,
            "--full" => opts.mode = OutputMode::Full,
            "--json" => opts.mode = OutputMode::Json,
            "--no-redact" => opts.redact = false,
            "--elevate-hint" => opts.elevate_hint = true,
            "--fixture" => {
                let val = iter
                    .next()
                    .ok_or_else(|| "--fixture requires a name or path".to_string())?;
                opts.fixture = Some(val);
            }
            "--export" => {
                let val = iter
                    .next()
                    .ok_or_else(|| "--export requires html, md, or json".to_string())?;
                opts.export = Some(match val.to_ascii_lowercase().as_str() {
                    "html" => ExportFormat::Html,
                    "md" | "markdown" => ExportFormat::Md,
                    "json" => ExportFormat::Json,
                    other => {
                        return Err(format!(
                            "unknown export format '{other}' (expected html, md, or json)"
                        ));
                    }
                });
            }
            "-o" | "--output" => {
                let val = iter
                    .next()
                    .ok_or_else(|| "--output requires a file path".to_string())?;
                opts.output_path = Some(PathBuf::from(val));
            }
            other => return Err(format!("unknown argument '{other}' (try --help)")),
        }
    }

    Ok(opts)
}

fn active_probe() -> Box<dyn HardwareProbe> {
    #[cfg(target_os = "linux")]
    {
        Box::new(goodasnew_probe_linux::LinuxProbe::new())
    }
    #[cfg(target_os = "windows")]
    {
        Box::new(goodasnew_probe_windows::WindowsProbe::new())
    }
    #[cfg(target_os = "macos")]
    {
        Box::new(goodasnew_probe_macos::MacosProbe::new())
    }
}

fn resolve_fixture_path(name_or_path: &str) -> PathBuf {
    let direct = Path::new(name_or_path);
    if direct.exists() {
        return direct.to_path_buf();
    }
    let trimmed = name_or_path.strip_suffix(".json").unwrap_or(name_or_path);
    let local_fixture = PathBuf::from(format!("fixtures/{trimmed}.json"));
    if local_fixture.exists() {
        return local_fixture;
    }
    PathBuf::from(format!(
        "{}/../../fixtures/{trimmed}.json",
        env!("CARGO_MANIFEST_DIR")
    ))
}

fn parse_report_json(raw: &str) -> Result<SystemReport, String> {
    if let Ok(wrapped) = serde_json::from_str::<WrappedReport>(raw) {
        return Ok(wrapped.report);
    }
    serde_json::from_str::<SystemReport>(raw)
        .map_err(|e| format!("failed to parse GoodAsNew JSON report: {e}"))
}

fn load_fixture_report(name_or_path: &str) -> Result<SystemReport, String> {
    let path = resolve_fixture_path(name_or_path);
    let raw = std::fs::read_to_string(&path)
        .map_err(|e| format!("failed to read fixture '{}': {e}", path.display()))?;
    parse_report_json(&raw).map_err(|e| format!("fixture '{}': {e}", path.display()))
}

struct Palette {
    color: bool,
}

impl Palette {
    fn detect() -> Self {
        let no_color = std::env::var_os("NO_COLOR").is_some();
        Self {
            color: !no_color && std::io::stdout().is_terminal(),
        }
    }

    fn paint(&self, code: &str, text: &str) -> String {
        if self.color {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }
}

fn print_elevate_hint() {
    #[cfg(target_os = "linux")]
    println!(
        "Tier-2 Elevated Scan (unlocks raw SMBIOS slots & NVMe SMART):\n  sudo goodasnew --full"
    );
    #[cfg(target_os = "windows")]
    println!(
        "Tier-2 Elevated Scan (unlocks raw NVMe/ATA SMART):\n  Run from an Administrator PowerShell/Terminal: goodasnew --full"
    );
    #[cfg(target_os = "macos")]
    println!("Tier-2 Elevated Scan (where extra diagnostics need root):\n  sudo goodasnew --full");
}

fn render_concise(report: &SystemReport, verdict: &Verdict, pal: &Palette) -> String {
    let mut out = String::new();
    let (zone_code, zone_tag) = match verdict.zone {
        VerdictZone::Green => ("1;32", "GREEN"),
        VerdictZone::Yellow => ("1;33", "YELLOW"),
        VerdictZone::Red => ("1;31", "RED"),
    };

    let model = match (&report.identity.manufacturer, &report.identity.model) {
        (Some(mfr), Some(mdl))
            if !mdl
                .to_ascii_lowercase()
                .starts_with(&mfr.to_ascii_lowercase()) =>
        {
            format!("{mfr} {mdl}")
        }
        (_, Some(mdl)) => mdl.clone(),
        (Some(mfr), None) => mfr.clone(),
        _ => "Unknown System".to_string(),
    };

    out.push_str(&format!(
        "{} v{} — {}\n",
        pal.paint("1", "GoodAsNew"),
        env!("CARGO_PKG_VERSION"),
        pal.paint("1", &model)
    ));
    out.push_str(&format!(
        "Verdict [{}]: {} (Score {}/100)\n{}\n\n",
        pal.paint(zone_code, zone_tag),
        pal.paint(zone_code, &verdict.headline),
        verdict.score,
        verdict.summary
    ));

    // Health Snapshot
    let bat_line = match &report.battery {
        Some(b) if b.present => format!(
            "{} ({})",
            b.health_percent
                .map_or_else(|| "Unknown".to_string(), |h| format!("{h:.1}% health")),
            b.cycle_count
                .map_or_else(|| "cycles unknown".to_string(), |c| format!("{c} cycles"))
        ),
        Some(_) => "Missing / not detected".to_string(),
        None => "Not present (AC / desktop)".to_string(),
    };
    let mem_gb = report.memory.total_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
    let ram_line = if report.memory.total_bytes == 0 {
        "Unknown".to_string()
    } else if report.memory.is_soldered_only == Some(true) {
        format!("{mem_gb:.0} GB (Soldered, 0 free slots)")
    } else if let (Some(occ), Some(tot)) = (report.memory.occupied_slots, report.memory.total_slots)
    {
        let free = report.memory.free_slots.unwrap_or(tot.saturating_sub(occ));
        format!("{mem_gb:.0} GB ({occ}/{tot} slots, {free} free)")
    } else {
        format!("{mem_gb:.0} GB")
    };

    let storage_line = if report.storage.is_empty() {
        "None detected".to_string()
    } else {
        report
            .storage
            .iter()
            .map(|d| {
                let gb = d.capacity_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
                let life = d
                    .smart
                    .as_ref()
                    .and_then(|s| s.remaining_life_percent)
                    .map_or_else(String::new, |l| format!(" · {l}% life"));
                format!(
                    "{} ({gb:.0} GB {}{life})",
                    d.model,
                    d.protocol.to_uppercase()
                )
            })
            .collect::<Vec<_>>()
            .join("; ")
    };

    out.push_str(&format!(
        "  CPU:      {}\n",
        report.cpu.model.as_deref().unwrap_or("Unknown")
    ));
    out.push_str(&format!("  Memory:   {ram_line}\n"));
    out.push_str(&format!("  Battery:  {bat_line}\n"));
    out.push_str(&format!("  Storage:  {storage_line}\n"));
    out.push_str(&format!(
        "  Privacy:  {}\n\n",
        if report.probe_meta.redacted {
            "Shield ON (serials/MACs masked)"
        } else {
            "UNREDACTED"
        }
    ));

    out.push_str("Findings:\n");
    for f in &verdict.findings {
        let (code, tag) = match f.severity {
            FindingSeverity::Critical => ("1;31", "CRIT"),
            FindingSeverity::Warning => ("1;33", "WARN"),
            FindingSeverity::Positive => ("1;32", " OK "),
            FindingSeverity::Info => ("2", "INFO"),
        };
        out.push_str(&format!(
            "  [{}] {} — {}\n",
            pal.paint(code, tag),
            f.title,
            f.detail
        ));
        if let Some(note) = &f.leverage_note {
            out.push_str(&format!("         {}\n", pal.paint("2", note)));
        }
    }

    if !report.probe_meta.locked_metrics.is_empty() {
        out.push_str(&format!(
            "\nNote: {} metric(s) locked at {:?} tier. Re-run with --elevate-hint for instructions.\n",
            report.probe_meta.locked_metrics.len(),
            report.probe_meta.privilege_tier
        ));
    }

    if let Some(fp) = &report.fingerprint {
        out.push_str(&format!(
            "Receipt: {} (SHA-256)\n",
            pal.paint("2", &fp.short_code)
        ));
    }

    out
}

fn render_full_appendix(report: &SystemReport, pal: &Palette) -> String {
    let mut out = String::new();
    out.push_str(&format!("\n{}\n", pal.paint("1", "--- Deep Dive ---")));

    out.push_str(&format!(
        "Identity:   Mfr={:?} | Model={:?} | SKU={:?} | Serial={:?}\n",
        report.identity.manufacturer,
        report.identity.model,
        report.identity.sku,
        report.identity.serial_number
    ));
    out.push_str(&format!(
        "Firmware:   Vendor={:?} | BIOS={:?} | Date={:?}\n",
        report.identity.bios_vendor, report.identity.bios_version, report.identity.bios_date
    ));

    if let Some(t) = report.thermals.cpu_temp_c {
        out.push_str(&format!("Thermals:   CPU {t:.1}°C"));
        if !report.thermals.fans.is_empty() {
            let fans: Vec<String> = report
                .thermals
                .fans
                .iter()
                .map(|f| format!("{}: {} RPM", f.label, f.rpm))
                .collect();
            out.push_str(&format!(" | {}", fans.join(", ")));
        }
        out.push('\n');
    }

    for slot in &report.memory.slots {
        let cap = slot.capacity_bytes.map_or_else(
            || "Empty".to_string(),
            |b| format!("{} GB", b / (1024 * 1024 * 1024)),
        );
        out.push_str(&format!(
            "RAM Slot:   {} -> {} ({:?}, {:?} MT/s, {:?})\n",
            slot.locator, cap, slot.memory_type, slot.speed_mts, slot.form_factor
        ));
    }

    for exp in &report.expansion_slots {
        out.push_str(&format!(
            "Expansion:  {} [{}] -> available={}\n",
            exp.name, exp.slot_type, exp.available
        ));
    }

    for gpu in &report.gpus {
        out.push_str(&format!(
            "GPU:        {} [{}] | driver={:?} | healthy={}\n",
            gpu.name, gpu.kind, gpu.driver_version, gpu.healthy
        ));
    }

    for disp in &report.displays {
        out.push_str(&format!(
            "Display:    {} | panel={:?} | res={:?} | hz={:?} | internal={}\n",
            disp.name, disp.panel_model_id, disp.resolution_px, disp.refresh_hz, disp.is_internal
        ));
    }

    out.push_str(&format!(
        "Network:    Wi-Fi={:?} ({:?}) | Eth={:?} | MACs={:?}\n",
        report.network.wifi_adapter,
        report.network.wifi_standard,
        report.network.ethernet_adapter,
        report.network.mac_addresses
    ));
    out.push_str(&format!(
        "Security:   SecureBoot={:?} | TPM={:?} ({:?}) | DiskEnc={:?} | MDM={:?} | Autopilot/DEP={:?}\n",
        report.security.secure_boot,
        report.security.tpm_present,
        report.security.tpm_version,
        report.security.disk_encryption_enabled,
        report.security.mdm_enrolled,
        report.security.autopilot_or_dep
    ));

    out
}

fn main() {
    let opts = match parse_args(std::env::args().skip(1)) {
        Ok(o) => o,
        Err(err) => {
            eprintln!("error: {err}");
            process::exit(2);
        }
    };

    if opts.show_version {
        println!("goodasnew {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    if opts.show_help {
        println!(
            "GoodAsNew {} — portable second-hand laptop inspector\n\n\
             Usage:\n  goodasnew [OPTIONS]\n  goodasnew verify <REPORT.JSON> [RECEIPT_CODE]\n  goodasnew diff <BEFORE.JSON> <AFTER.JSON> [--export html|md|json] [-o PATH]\n  goodasnew export-csv <LOG_DIR> [-o inventory.csv]\n\n\
             Options:\n  \
               --concise             Show 10-second Verdict & health snapshot (default)\n  \
               --full                Include full hardware Deep Dive breakdown\n  \
               --json                Emit machine-readable JSON report + verdict\n  \
               --fixture <NAME|PATH> Load a JSON fixture instead of probing live hardware\n  \
               --export <html|md|json> Export report in given format\n  \
               -o, --output <PATH>   Write --export / diff / export-csv output to file\n  \
               --save-log <DIR>      Opt-in save JSON snapshot into local inspection folder\n  \
               --no-redact           Disable Privacy Shield masking (exposes serials/MACs)\n  \
               --elevate-hint        Show command for Tier-2 elevated hardware scan\n  \
               -V, --version         Print version\n  \
               -h, --help            Print help",
            env!("CARGO_PKG_VERSION")
        );
        return;
    }

    if let Some(verify_path) = &opts.verify_path {
        let raw = match std::fs::read_to_string(verify_path) {
            Ok(s) => s,
            Err(err) => {
                eprintln!("error reading '{}': {err}", verify_path.display());
                process::exit(1);
            }
        };
        let report = match parse_report_json(&raw) {
            Ok(r) => r,
            Err(err) => {
                eprintln!("error: {err}");
                process::exit(1);
            }
        };
        let computed = compute_fingerprint(&report);
        let ok = verify_fingerprint(&report, opts.verify_expected.as_deref());
        let pal = Palette::detect();
        if ok {
            println!(
                "{} — Receipt {} matches snapshot integrity (SHA-256).",
                pal.paint("1;32", "VERIFIED"),
                computed.short_code
            );
            return;
        } else {
            eprintln!(
                "{} — Snapshot does not match expected receipt (computed: {}).",
                pal.paint("1;31", "MISMATCH"),
                computed.short_code
            );
            process::exit(1);
        }
    }

    if let Some((left_path, right_path)) = &opts.diff_paths {
        let read_one = |p: &PathBuf| -> SystemReport {
            let raw = match std::fs::read_to_string(p) {
                Ok(s) => s,
                Err(err) => {
                    eprintln!("error reading '{}': {err}", p.display());
                    process::exit(1);
                }
            };
            match parse_report_json(&raw) {
                Ok(r) => r,
                Err(err) => {
                    eprintln!("error parsing '{}': {err}", p.display());
                    process::exit(1);
                }
            }
        };
        let left = read_one(left_path);
        let right = read_one(right_path);
        let cmp = compare_reports(&left, &right);
        let rendered = match opts.export {
            Some(ExportFormat::Html) => export_comparison_html(&cmp),
            Some(ExportFormat::Json) => serde_json::to_string_pretty(&cmp).unwrap_or_default(),
            Some(ExportFormat::Md) | None => export_comparison_markdown(&cmp),
        };
        if let Some(path) = &opts.output_path {
            if let Err(err) = std::fs::write(path, rendered) {
                eprintln!("error writing '{}': {err}", path.display());
                process::exit(1);
            }
            println!("Wrote {}", path.display());
        } else {
            println!("{rendered}");
        }
        return;
    }

    if let Some(dir) = &opts.export_csv_dir {
        let entries = match std::fs::read_dir(dir) {
            Ok(rd) => rd,
            Err(err) => {
                eprintln!("error reading directory '{}': {err}", dir.display());
                process::exit(1);
            }
        };
        let mut batch = Vec::new();
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("json")
                && let Ok(raw) = std::fs::read_to_string(&path)
                && let Ok(rep) = parse_report_json(&raw)
            {
                let v = evaluate_verdict(&rep);
                batch.push((rep, v));
            }
        }
        batch.sort_by(|a, b| a.0.collected_at.cmp(&b.0.collected_at));
        let csv = export_inventory_csv(&batch);
        if let Some(path) = &opts.output_path {
            if let Err(err) = std::fs::write(path, csv) {
                eprintln!("error writing '{}': {err}", path.display());
                process::exit(1);
            }
            println!("Wrote {} ({} entries)", path.display(), batch.len());
        } else {
            print!("{csv}");
        }
        return;
    }

    if opts.elevate_hint {
        print_elevate_hint();
        return;
    }

    let raw_report = if let Some(fixture) = &opts.fixture {
        match load_fixture_report(fixture) {
            Ok(r) => r,
            Err(err) => {
                eprintln!("error: {err}");
                process::exit(1);
            }
        }
    } else {
        let probe = active_probe();
        match probe.probe_all() {
            Ok(r) => r,
            Err(err) => {
                eprintln!("error: {err}");
                process::exit(1);
            }
        }
    };

    let base_report = if opts.redact {
        redact_report(&raw_report)
    } else {
        raw_report
    };
    let report = attach_fingerprint(&base_report);
    let verdict = evaluate_verdict(&report);

    if let Some(log_dir) = &opts.save_log_dir {
        if let Err(err) = std::fs::create_dir_all(log_dir) {
            eprintln!("error creating log dir '{}': {err}", log_dir.display());
            process::exit(1);
        }
        let slug = report
            .identity
            .model
            .as_deref()
            .unwrap_or("laptop")
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect::<String>();
        let receipt = report
            .fingerprint
            .as_ref()
            .map(|f| f.short_code.as_str())
            .unwrap_or("snap");
        let file = log_dir.join(format!("{slug}-{receipt}.json"));
        let payload = CliOutput {
            report: &report,
            verdict: &verdict,
        };
        match serde_json::to_string_pretty(&payload)
            .map_err(|e| e.to_string())
            .and_then(|j| std::fs::write(&file, j).map_err(|e| e.to_string()))
        {
            Ok(()) => eprintln!("Saved log snapshot: {}", file.display()),
            Err(err) => {
                eprintln!("error saving log snapshot: {err}");
                process::exit(1);
            }
        }
    }

    if let Some(fmt) = opts.export {
        let rendered = match fmt {
            ExportFormat::Html => export_html(&report, &verdict),
            ExportFormat::Md => export_markdown(&report, &verdict),
            ExportFormat::Json => {
                let payload = CliOutput {
                    report: &report,
                    verdict: &verdict,
                };
                match serde_json::to_string_pretty(&payload) {
                    Ok(j) => j,
                    Err(err) => {
                        eprintln!("error serializing JSON: {err}");
                        process::exit(1);
                    }
                }
            }
        };

        if let Some(path) = &opts.output_path {
            if let Err(err) = std::fs::write(path, rendered) {
                eprintln!("error writing '{}': {err}", path.display());
                process::exit(1);
            }
            println!("Wrote {}", path.display());
        } else {
            println!("{rendered}");
        }
        return;
    }

    match opts.mode {
        OutputMode::Json => {
            let payload = CliOutput {
                report: &report,
                verdict: &verdict,
            };
            match serde_json::to_string_pretty(&payload) {
                Ok(json) => println!("{json}"),
                Err(err) => {
                    eprintln!("error serializing JSON: {err}");
                    process::exit(1);
                }
            }
        }
        OutputMode::Concise => {
            let pal = Palette::detect();
            print!("{}", render_concise(&report, &verdict, &pal));
        }
        OutputMode::Full => {
            let pal = Palette::detect();
            print!("{}", render_concise(&report, &verdict, &pal));
            print!("{}", render_full_appendix(&report, &pal));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cli_flags_and_defaults() {
        let opts = parse_args([
            "--full",
            "--no-redact",
            "--export",
            "html",
            "-o",
            "out.html",
        ])
        .expect("valid flags parse");
        assert_eq!(opts.mode, OutputMode::Full);
        assert!(!opts.redact);
        assert_eq!(opts.export, Some(ExportFormat::Html));
        assert_eq!(opts.output_path, Some(PathBuf::from("out.html")));
    }

    #[test]
    fn rejects_unknown_export_format() {
        let err = parse_args(["--export", "xml"]).expect_err("xml should fail");
        assert!(err.contains("unknown export format"));
    }

    #[test]
    fn loads_named_fixture_and_evaluates() {
        let report = load_fixture_report("mint_thinkpad_t14").expect("fixture loads");
        let verdict = evaluate_verdict(&report);
        assert_eq!(verdict.zone, VerdictZone::Green);
    }

    #[test]
    fn parses_verify_subcommand_and_wrapped_json() {
        let opts =
            parse_args(["verify", "report.json", "GAN-1234-5678-9ABC"]).expect("verify parses");
        assert_eq!(opts.verify_path, Some(PathBuf::from("report.json")));
        assert_eq!(opts.verify_expected.as_deref(), Some("GAN-1234-5678-9ABC"));

        let report = attach_fingerprint(&load_fixture_report("mint_thinkpad_t14").unwrap());
        let verdict = evaluate_verdict(&report);
        let wrapped = serde_json::to_string(&CliOutput {
            report: &report,
            verdict: &verdict,
        })
        .unwrap();
        let parsed = parse_report_json(&wrapped).expect("wrapped JSON parses");
        assert!(verify_fingerprint(&parsed, None));
    }

    #[test]
    fn parses_diff_and_export_csv_subcommands() {
        let diff_opts = parse_args(["diff", "before.json", "after.json", "--export", "html"])
            .expect("diff parses");
        assert_eq!(
            diff_opts.diff_paths,
            Some((PathBuf::from("before.json"), PathBuf::from("after.json")))
        );
        assert_eq!(diff_opts.export, Some(ExportFormat::Html));

        let csv_opts =
            parse_args(["export-csv", "./inspections", "-o", "inv.csv"]).expect("csv parses");
        assert_eq!(
            csv_opts.export_csv_dir,
            Some(PathBuf::from("./inspections"))
        );
        assert_eq!(csv_opts.output_path, Some(PathBuf::from("inv.csv")));
    }
}
