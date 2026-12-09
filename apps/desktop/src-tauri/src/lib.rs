use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use goodasnew_core::{
    HardwareProbe, PhysicalChecklist, SystemReport, Verdict, evaluate_verdict, export_html,
    export_markdown, redact_report,
};
use serde::Serialize;
use tauri::State;

/// Single telemetry sample captured during the 20-second thermal & fan check.
#[derive(Debug, Clone, Serialize)]
pub struct ThermalSample {
    pub sec: u8,
    pub cpu_temp_c: Option<f32>,
    pub max_fan_rpm: Option<u32>,
}

/// Live status of the optional bounded CPU thermal stress check.
#[derive(Debug, Clone, Serialize)]
pub struct StressStatus {
    pub running: bool,
    pub elapsed_secs: u8,
    pub duration_secs: u8,
    pub samples: Vec<ThermalSample>,
}

pub struct StressInner {
    pub running: bool,
    pub elapsed_secs: u8,
    pub duration_secs: u8,
    pub samples: Vec<ThermalSample>,
    pub cancel: Arc<AtomicBool>,
}

impl Default for StressInner {
    fn default() -> Self {
        Self {
            running: false,
            elapsed_secs: 0,
            duration_secs: 20,
            samples: Vec::new(),
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }
}

/// Cached raw inspection report and thermal stress state.
#[derive(Default)]
pub struct AppState {
    pub last_raw_report: Mutex<Option<SystemReport>>,
    pub stress: Arc<Mutex<StressInner>>,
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
        let prev_checklist = guard.as_ref().and_then(|r| r.physical_checklist.clone());
        let mut updated = raw.clone();
        updated.physical_checklist = prev_checklist;
        *guard = Some(updated.clone());
        Ok(build_scan_result("live".to_string(), &updated, redact))
    }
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
fn update_physical_checklist(
    checklist: PhysicalChecklist,
    source: String,
    redact: bool,
    state: State<'_, AppState>,
) -> Result<ScanResult, String> {
    let mut guard = state
        .last_raw_report
        .lock()
        .map_err(|_| "state lock poisoned".to_string())?;
    let raw = guard
        .as_mut()
        .ok_or_else(|| "no scan report loaded yet".to_string())?;
    raw.physical_checklist = Some(checklist);
    Ok(build_scan_result(source, raw, redact))
}

#[tauri::command]
fn start_stress_burst(duration_secs: u8, state: State<'_, AppState>) -> Result<(), String> {
    let dur = duration_secs.clamp(5, 30);
    let cancel_token = Arc::new(AtomicBool::new(false));

    {
        let mut guard = state
            .stress
            .lock()
            .map_err(|_| "stress state lock poisoned".to_string())?;
        guard.cancel.store(true, Ordering::SeqCst);
        guard.running = true;
        guard.elapsed_secs = 0;
        guard.duration_secs = dur;
        guard.samples.clear();
        guard.cancel = Arc::clone(&cancel_token);
    }

    let workers = std::thread::available_parallelism()
        .map(|n| n.get().min(4))
        .unwrap_or(2);
    let deadline = Instant::now() + Duration::from_secs(u64::from(dur));

    for _ in 0..workers {
        let cancel = Arc::clone(&cancel_token);
        std::thread::spawn(move || {
            let mut acc: u64 = 0x9E37_79B9_7F4A_7C15;
            while !cancel.load(Ordering::Relaxed) && Instant::now() < deadline {
                for _ in 0..50_000 {
                    acc = acc.wrapping_mul(6364136223846793005).wrapping_add(1);
                }
                std::hint::black_box(acc);
            }
        });
    }

    let stress_arc = Arc::clone(&state.stress);
    let cancel = Arc::clone(&cancel_token);
    std::thread::spawn(move || {
        let started = Instant::now();
        for sec in 0..=dur {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            let sample = match active_probe().probe_thermals() {
                Ok(thermals) => {
                    let max_fan = thermals.fans.iter().map(|f| f.rpm).max();
                    ThermalSample {
                        sec,
                        cpu_temp_c: thermals.cpu_temp_c,
                        max_fan_rpm: max_fan,
                    }
                }
                Err(_) => ThermalSample {
                    sec,
                    cpu_temp_c: None,
                    max_fan_rpm: None,
                },
            };

            if let Ok(mut guard) = stress_arc.lock() {
                if !Arc::ptr_eq(&guard.cancel, &cancel) {
                    break;
                }
                guard.elapsed_secs = sec;
                guard.samples.push(sample);
            }

            if sec == dur || started.elapsed() >= Duration::from_secs(u64::from(dur)) {
                break;
            }
            for _ in 0..10 {
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        }

        cancel.store(true, Ordering::SeqCst);
        if let Ok(mut guard) = stress_arc.lock()
            && Arc::ptr_eq(&guard.cancel, &cancel)
        {
            guard.running = false;
        }
    });

    Ok(())
}

#[tauri::command]
fn get_stress_status(state: State<'_, AppState>) -> Result<StressStatus, String> {
    let guard = state
        .stress
        .lock()
        .map_err(|_| "stress state lock poisoned".to_string())?;
    Ok(StressStatus {
        running: guard.running,
        elapsed_secs: guard.elapsed_secs,
        duration_secs: guard.duration_secs,
        samples: guard.samples.clone(),
    })
}

#[tauri::command]
fn stop_stress_burst(state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state
        .stress
        .lock()
        .map_err(|_| "stress state lock poisoned".to_string())?;
    guard.cancel.store(true, Ordering::SeqCst);
    guard.running = false;
    Ok(())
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
            update_physical_checklist,
            start_stress_burst,
            get_stress_status,
            stop_stress_burst,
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
