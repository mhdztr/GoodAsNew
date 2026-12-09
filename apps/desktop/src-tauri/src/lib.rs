use std::sync::Mutex;

use goodasnew_core::{
    HardwareProbe, SystemReport, Verdict, evaluate_verdict, export_html, export_markdown,
    redact_report,
};
use serde::Serialize;
use tauri::State;

/// Cached raw inspection report so Privacy Shield toggling and exports are instant.
#[derive(Default)]
pub struct AppState {
    pub last_raw_report: Mutex<Option<SystemReport>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScanResult {
    pub source: String,
    pub report: SystemReport,
    pub verdict: Verdict,
}

#[derive(Debug, Clone, Serialize)]
pub struct FixtureMeta {
    pub id: &'static str,
    pub label: &'static str,
    pub hint: &'static str,
}

const FIXTURES: &[(&str, &str, &str, &str)] = &[
    (
        "mint_thinkpad_t14",
        "ThinkPad T14 Gen 4",
        "Green · 95% battery, open RAM & M.2 slots",
        include_str!("../../../../fixtures/mint_thinkpad_t14.json"),
    ),
    (
        "needs_heavy_work_xps",
        "Dell XPS 15 9520",
        "Yellow · 48% battery, 68% SSD wear, warm idle",
        include_str!("../../../../fixtures/needs_heavy_work_xps.json"),
    ),
    (
        "corporate_brick_autopilot",
        "HP EliteBook 840 G9",
        "Red · Intune MDM + Autopilot locked",
        include_str!("../../../../fixtures/corporate_brick_autopilot.json"),
    ),
    (
        "gaming_dead_dgpu_code43",
        "ASUS ROG Zephyrus G15",
        "Red · Dead RTX 3070 (Code 43) + throttled NVMe",
        include_str!("../../../../fixtures/gaming_dead_dgpu_code43.json"),
    ),
    (
        "macbook_m2_8gb_soldered",
        "MacBook Air M2 (8 GB)",
        "Yellow · Soldered 8 GB ceiling, 87% battery",
        include_str!("../../../../fixtures/macbook_m2_8gb_soldered.json"),
    ),
    (
        "failing_ssd_budget_laptop",
        "Lenovo IdeaPad 3",
        "Red · Failing SSD (6% life, 14 media errors)",
        include_str!("../../../../fixtures/failing_ssd_budget_laptop.json"),
    ),
];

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

pub fn build_scan_result(source: String, raw: &SystemReport, redact: bool) -> ScanResult {
    let report = if redact {
        redact_report(raw)
    } else {
        raw.clone()
    };
    let verdict = evaluate_verdict(&report);
    ScanResult {
        source,
        report,
        verdict,
    }
}

fn find_fixture(id: &str) -> Result<SystemReport, String> {
    let (_, _, _, json) = FIXTURES
        .iter()
        .find(|(fid, _, _, _)| *fid == id)
        .ok_or_else(|| format!("unknown fixture '{id}'"))?;
    serde_json::from_str(json).map_err(|err| format!("invalid fixture '{id}': {err}"))
}

#[tauri::command]
async fn run_scan(redact: bool, state: State<'_, AppState>) -> Result<ScanResult, String> {
    let raw = tauri::async_runtime::spawn_blocking(|| active_probe().probe_all())
        .await
        .map_err(|err| format!("scan task failed: {err}"))?
        .map_err(|err| err.to_string())?;

    {
        let mut guard = state
            .last_raw_report
            .lock()
            .map_err(|_| "state lock poisoned".to_string())?;
        *guard = Some(raw.clone());
    }

    Ok(build_scan_result("live".to_string(), &raw, redact))
}

#[tauri::command]
fn load_fixture(
    id: String,
    redact: bool,
    state: State<'_, AppState>,
) -> Result<ScanResult, String> {
    let raw = find_fixture(&id)?;
    {
        let mut guard = state
            .last_raw_report
            .lock()
            .map_err(|_| "state lock poisoned".to_string())?;
        *guard = Some(raw.clone());
    }
    Ok(build_scan_result(id, &raw, redact))
}

#[tauri::command]
fn list_fixtures() -> Vec<FixtureMeta> {
    FIXTURES
        .iter()
        .map(|(id, label, hint, _)| FixtureMeta { id, label, hint })
        .collect()
}

#[tauri::command]
fn set_redaction(
    source: String,
    redact: bool,
    state: State<'_, AppState>,
) -> Result<ScanResult, String> {
    let guard = state
        .last_raw_report
        .lock()
        .map_err(|_| "state lock poisoned".to_string())?;
    let raw = guard
        .as_ref()
        .ok_or_else(|| "no scan report loaded yet".to_string())?;
    Ok(build_scan_result(source, raw, redact))
}

#[tauri::command]
fn export_text_report(
    format: String,
    redact: bool,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let guard = state
        .last_raw_report
        .lock()
        .map_err(|_| "state lock poisoned".to_string())?;
    let raw = guard
        .as_ref()
        .ok_or_else(|| "no scan report loaded yet".to_string())?;
    let report = if redact {
        redact_report(raw)
    } else {
        raw.clone()
    };
    let verdict = evaluate_verdict(&report);

    match format.to_ascii_lowercase().as_str() {
        "md" | "markdown" => Ok(export_markdown(&report, &verdict)),
        "html" => Ok(export_html(&report, &verdict)),
        "json" => serde_json::to_string_pretty(&serde_json::json!({
            "report": report,
            "verdict": verdict,
        }))
        .map_err(|err| format!("json serialization failed: {err}")),
        other => Err(format!("unsupported export format '{other}'")),
    }
}

#[tauri::command]
fn get_elevate_command() -> String {
    #[cfg(target_os = "linux")]
    {
        "sudo -E goodasnew --full".to_string()
    }
    #[cfg(target_os = "windows")]
    {
        "Start-Process goodasnew.exe -Verb RunAs".to_string()
    }
    #[cfg(target_os = "macos")]
    {
        "sudo goodasnew --full".to_string()
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            run_scan,
            load_fixture,
            list_fixtures,
            set_redaction,
            export_text_report,
            get_elevate_command,
        ])
        .run(tauri::generate_context!())
        .expect("error while running GoodAsNew application");
}

#[cfg(test)]
mod tests {
    use super::*;
    use goodasnew_core::VerdictZone;

    #[test]
    fn all_embedded_fixtures_deserialize_and_evaluate() {
        for (id, _, _, _) in FIXTURES {
            let raw = find_fixture(id).expect("embedded fixture should deserialize");
            let res = build_scan_result((*id).to_string(), &raw, true);
            assert!(res.report.probe_meta.redacted);
            assert!(!res.verdict.headline.is_empty());
        }

        let mint = find_fixture("mint_thinkpad_t14").expect("mint fixture");
        let mint_res = build_scan_result("mint_thinkpad_t14".to_string(), &mint, true);
        assert_eq!(mint_res.verdict.zone, VerdictZone::Green);

        let mut corp = find_fixture("corporate_brick_autopilot").expect("corp fixture");
        corp.probe_meta.redacted = false;
        corp.identity.serial_number = Some("RAW123456".to_string());
        let unredacted = build_scan_result("corporate_brick_autopilot".to_string(), &corp, false);
        assert_eq!(unredacted.verdict.zone, VerdictZone::Red);
        assert!(!unredacted.report.probe_meta.redacted);
        assert_eq!(
            unredacted.report.identity.serial_number.as_deref(),
            Some("RAW123456")
        );

        let redacted = build_scan_result("corporate_brick_autopilot".to_string(), &corp, true);
        assert!(redacted.report.probe_meta.redacted);
        assert_eq!(
            redacted.report.identity.serial_number.as_deref(),
            Some("••••-••••-3456")
        );
    }
}
