use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

mod meetup_hw;

use goodasnew_core::{
    HardwareProbe, NegotiationEstimate, PhysicalChecklist, PowerDrainResult, PrivilegeTier,
    RamSweepResult, ReportComparison, StorageBenchResult, SystemReport, ThermalStressResult,
    Verdict, VerdictZone, WirelessCheckResult, attach_fingerprint, compare_reports,
    compute_fingerprint, estimate_negotiation, evaluate_verdict, export_html, export_inventory_csv,
    export_markdown, redact_report, verify_fingerprint,
};
use meetup_hw::{
    AudioHardwareInfo, CameraDeviceInfo, CameraFrameResponse, CameraInner, MicMeterInner,
    MicMeterStatus, PortsSnapshot,
};
use serde::{Deserialize, Serialize};
use tauri::State;

/// Single telemetry sample captured during the 20-second thermal & fan check.
#[derive(Debug, Clone, Serialize)]
pub struct ThermalSample {
    pub sec: u8,
    pub cpu_temp_c: Option<f32>,
    pub max_fan_rpm: Option<u32>,
    pub throttled: bool,
}

/// Live status of the optional bounded CPU thermal stress check.
#[derive(Debug, Clone, Serialize)]
pub struct StressStatus {
    pub running: bool,
    pub elapsed_secs: u8,
    pub duration_secs: u8,
    pub samples: Vec<ThermalSample>,
    pub summary: Option<ThermalStressResult>,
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

/// Single telemetry sample captured during the live battery drain & PD charger test.
#[derive(Debug, Clone, Serialize)]
pub struct PowerSample {
    pub sec: u16,
    pub charge_percent: Option<f32>,
    pub power_draw_mw: Option<i32>,
    pub voltage_mv: Option<u32>,
    pub is_charging: Option<bool>,
    pub charger_watts: Option<u16>,
}

/// Live status of the bounded 60-second battery drain & PD charger sanity test.
#[derive(Debug, Clone, Serialize)]
pub struct PowerTestStatus {
    pub running: bool,
    pub elapsed_secs: u16,
    pub duration_secs: u16,
    pub samples: Vec<PowerSample>,
    pub summary: Option<PowerDrainResult>,
}

pub struct PowerTestInner {
    pub running: bool,
    pub elapsed_secs: u16,
    pub duration_secs: u16,
    pub samples: Vec<PowerSample>,
    pub cancel: Arc<AtomicBool>,
}

impl Default for PowerTestInner {
    fn default() -> Self {
        Self {
            running: false,
            elapsed_secs: 0,
            duration_secs: 60,
            samples: Vec::new(),
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }
}

/// Result of offline SHA-256 snapshot verification.
#[derive(Debug, Clone, Serialize)]
pub struct VerifyResult {
    pub verified: bool,
    pub computed_code: String,
    pub embedded_code: Option<String>,
    pub redacted_payload: bool,
    pub model_label: String,
}

#[derive(Deserialize)]
struct WrappedReport {
    report: SystemReport,
}

/// Live status of the bounded 3-pass RAM integrity sweep.
#[derive(Debug, Clone, Serialize)]
pub struct RamSweepStatus {
    pub running: bool,
    pub pass: u8,
    pub total_passes: u8,
    pub progress_pct: u8,
    pub bytes_tested: u64,
    pub bit_errors: u64,
    pub result: Option<RamSweepResult>,
}

pub struct RamSweepInner {
    pub running: bool,
    pub pass: u8,
    pub total_passes: u8,
    pub progress_pct: u8,
    pub bytes_tested: u64,
    pub bit_errors: u64,
    pub result: Option<RamSweepResult>,
    pub cancel: Arc<AtomicBool>,
}

impl Default for RamSweepInner {
    fn default() -> Self {
        Self {
            running: false,
            pass: 0,
            total_passes: 3,
            progress_pct: 0,
            bytes_tested: 0,
            bit_errors: 0,
            result: None,
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }
}

/// Summary row for a single opt-in saved inspection snapshot.
#[derive(Debug, Clone, Serialize)]
pub struct HistoryEntry {
    pub filename: String,
    pub collected_at: String,
    pub model_label: String,
    pub zone: VerdictZone,
    pub score: u8,
    pub receipt_code: Option<String>,
}

/// Cached raw inspection report, thermal stress state, power drain test, RAM sweep, mic, and camera state.
#[derive(Default)]
pub struct AppState {
    pub last_raw_report: Mutex<Option<SystemReport>>,
    pub stress: Arc<Mutex<StressInner>>,
    pub power_test: Arc<Mutex<PowerTestInner>>,
    pub ram_sweep: Arc<Mutex<RamSweepInner>>,
    pub mic: Arc<Mutex<MicMeterInner>>,
    pub camera: Arc<Mutex<CameraInner>>,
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
    let base = if redact {
        redact_report(raw)
    } else {
        raw.clone()
    };
    let report = attach_fingerprint(&base);
    let verdict = evaluate_verdict(&report);
    ScanResult {
        source,
        report,
        verdict,
    }
}

fn parse_report_json(raw: &str) -> Result<SystemReport, String> {
    if let Ok(wrapped) = serde_json::from_str::<WrappedReport>(raw) {
        return Ok(wrapped.report);
    }
    serde_json::from_str::<SystemReport>(raw)
        .map_err(|err| format!("invalid GoodAsNew JSON snapshot: {err}"))
}

fn summarize_thermal_samples(
    samples: &[ThermalSample],
    elapsed: u8,
) -> Option<ThermalStressResult> {
    if samples.is_empty() {
        return None;
    }
    let start_temp_c = samples.iter().find_map(|s| s.cpu_temp_c);
    let peak_temp_c = samples
        .iter()
        .filter_map(|s| s.cpu_temp_c)
        .fold(None, |acc: Option<f32>, t| {
            Some(acc.map_or(t, |cur| cur.max(t)))
        });
    let max_fan_rpm = samples.iter().filter_map(|s| s.max_fan_rpm).max();
    let throttled = samples.iter().any(|s| s.throttled);
    let hot_fail = peak_temp_c.is_some_and(|t| t >= 96.0);
    let dead_fan = samples.iter().any(|s| s.max_fan_rpm.is_some())
        && max_fan_rpm == Some(0)
        && peak_temp_c.is_some_and(|t| t >= 75.0);
    let passed = !throttled && !hot_fail && !dead_fan;

    Some(ThermalStressResult {
        duration_secs: elapsed,
        start_temp_c,
        peak_temp_c,
        max_fan_rpm,
        throttled,
        passed,
    })
}

fn summarize_power_samples(samples: &[PowerSample], elapsed: u16) -> Option<PowerDrainResult> {
    if samples.is_empty() {
        return None;
    }
    let start_charge_pct = samples.iter().find_map(|s| s.charge_percent);
    let end_charge_pct = samples.iter().rev().find_map(|s| s.charge_percent);
    let min_voltage_mv = samples.iter().filter_map(|s| s.voltage_mv).min();
    let max_draw_mw = samples
        .iter()
        .filter_map(|s| s.power_draw_mw)
        .max_by_key(|v| v.unsigned_abs());
    let charger_negotiated_w = samples.iter().filter_map(|s| s.charger_watts).max();
    let charging_confirmed = if samples.iter().any(|s| s.is_charging == Some(true)) {
        Some(true)
    } else if samples.iter().any(|s| s.is_charging == Some(false)) {
        Some(false)
    } else {
        None
    };

    Some(PowerDrainResult {
        duration_secs: elapsed,
        start_charge_pct,
        end_charge_pct,
        min_voltage_mv,
        max_draw_mw,
        charger_negotiated_w,
        charging_confirmed,
    })
}

fn find_fixture(id: &str) -> Result<SystemReport, String> {
    let (_, _, _, json) = FIXTURES
        .iter()
        .find(|(fid, _, _, _)| *fid == id)
        .ok_or_else(|| format!("unknown fixture '{id}'"))?;
    serde_json::from_str(json).map_err(|err| format!("invalid fixture '{id}': {err}"))
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ProbeHelperAction {
    Stdout,
    File(PathBuf),
}

fn parse_probe_helper_args<I>(args: I) -> Result<Option<ProbeHelperAction>, String>
where
    I: IntoIterator<Item = OsString>,
{
    let mut iter = args.into_iter().skip(1);
    while let Some(arg) = iter.next() {
        if arg == "--probe-json" {
            return Ok(Some(ProbeHelperAction::Stdout));
        }
        if arg == "--probe-json-out" {
            let path = iter
                .next()
                .ok_or_else(|| "--probe-json-out requires an output file path".to_string())?;
            return Ok(Some(ProbeHelperAction::File(PathBuf::from(path))));
        }
    }
    Ok(None)
}

/// Runs headless probe mode when invoked with `--probe-json` or `--probe-json-out <path>`.
pub fn maybe_run_probe_helper() -> Option<i32> {
    let action = match parse_probe_helper_args(std::env::args_os()) {
        Ok(Some(action)) => action,
        Ok(None) => return None,
        Err(err) => {
            eprintln!("goodasnew-desktop: {err}");
            return Some(2);
        }
    };

    let report = match active_probe().probe_all() {
        Ok(report) => report,
        Err(err) => {
            eprintln!("goodasnew-desktop: probe failed: {err}");
            return Some(1);
        }
    };

    let json = match serde_json::to_string(&report) {
        Ok(json) => json,
        Err(err) => {
            eprintln!("goodasnew-desktop: serialization failed: {err}");
            return Some(1);
        }
    };

    match action {
        ProbeHelperAction::Stdout => {
            println!("{json}");
            Some(0)
        }
        ProbeHelperAction::File(path) => match std::fs::write(&path, json) {
            Ok(()) => Some(0),
            Err(err) => {
                eprintln!(
                    "goodasnew-desktop: failed writing {}: {err}",
                    path.display()
                );
                Some(1)
            }
        },
    }
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn escape_posix_single_quoted(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\"'\"'"))
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn escape_applescript_string(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn escape_powershell_single_quoted(s: &str) -> String {
    s.replace('\'', "''")
}

#[cfg(target_os = "linux")]
fn run_elevated_probe() -> Result<SystemReport, String> {
    let exe = match std::env::var_os("APPIMAGE") {
        Some(path) => PathBuf::from(path),
        None => std::env::current_exe().map_err(|e| format!("failed locating binary: {e}"))?,
    };

    let output = match std::process::Command::new("pkexec")
        .arg(&exe)
        .arg("--probe-json")
        .output()
    {
        Ok(out) => out,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Err(
                "pkexec is not installed on this system; use the manual CLI command instead"
                    .to_string(),
            );
        }
        Err(err) => return Err(format!("failed launching pkexec: {err}")),
    };

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let lower = stderr.to_ascii_lowercase();
        if matches!(output.status.code(), Some(126))
            || lower.contains("dismissed")
            || lower.contains("canceled")
            || lower.contains("cancelled")
        {
            return Err("Authentication cancelled".to_string());
        }
        if matches!(output.status.code(), Some(127)) && lower.contains("no authentication agent") {
            return Err(
                "No desktop Polkit authentication agent available; use the manual CLI command"
                    .to_string(),
            );
        }
        let msg = stderr.trim();
        return Err(if msg.is_empty() {
            format!(
                "elevated probe exited with status {:?}",
                output.status.code()
            )
        } else {
            format!("elevated probe failed: {msg}")
        });
    }

    serde_json::from_slice(&output.stdout)
        .map_err(|err| format!("failed parsing elevated probe output: {err}"))
}

#[cfg(target_os = "macos")]
fn run_elevated_probe() -> Result<SystemReport, String> {
    let exe = std::env::current_exe().map_err(|e| format!("failed locating binary: {e}"))?;
    let cmd = format!(
        "{} --probe-json",
        escape_posix_single_quoted(&exe.to_string_lossy())
    );
    let script = format!(
        "do shell script \"{}\" with administrator privileges",
        escape_applescript_string(&cmd)
    );

    let output = std::process::Command::new("osascript")
        .args(["-e", &script])
        .output()
        .map_err(|err| format!("failed launching macOS administrator prompt: {err}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("-128") || stderr.to_ascii_lowercase().contains("user canceled") {
            return Err("Authentication cancelled".to_string());
        }
        let msg = stderr.trim();
        return Err(if msg.is_empty() {
            "elevated scan failed".to_string()
        } else {
            format!("elevated scan failed: {msg}")
        });
    }

    serde_json::from_slice(&output.stdout)
        .map_err(|err| format!("failed parsing elevated probe output: {err}"))
}

#[cfg(target_os = "windows")]
struct TempFileGuard(PathBuf);

#[cfg(target_os = "windows")]
impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[cfg(target_os = "windows")]
fn run_elevated_probe() -> Result<SystemReport, String> {
    use std::os::windows::process::CommandExt;
    use std::time::SystemTime;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let exe = std::env::current_exe().map_err(|e| format!("failed locating binary: {e}"))?;
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_path = std::env::temp_dir().join(format!(
        "goodasnew-probe-{}-{stamp}.json",
        std::process::id()
    ));
    let _guard = TempFileGuard(tmp_path.clone());

    let ps_cmd = format!(
        "$p = Start-Process -FilePath '{}' -ArgumentList '--probe-json-out','{}' -Verb RunAs -Wait -PassThru -WindowStyle Hidden; exit $p.ExitCode",
        escape_powershell_single_quoted(&exe.to_string_lossy()),
        escape_powershell_single_quoted(&tmp_path.to_string_lossy()),
    );

    let output = std::process::Command::new("powershell.exe")
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &ps_cmd,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|err| format!("failed launching UAC prompt: {err}"))?;

    if !output.status.success() || !tmp_path.exists() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let lower = stderr.to_ascii_lowercase();
        if lower.contains("canceled by the user")
            || lower.contains("cancelled by the user")
            || lower.contains("1223")
        {
            return Err("Authentication cancelled".to_string());
        }
        let msg = stderr.trim();
        return Err(if msg.is_empty() {
            "elevated UAC scan failed".to_string()
        } else {
            format!("elevated UAC scan failed: {msg}")
        });
    }

    let bytes = std::fs::read(&tmp_path)
        .map_err(|err| format!("failed reading elevated probe output: {err}"))?;
    serde_json::from_slice(&bytes)
        .map_err(|err| format!("failed parsing elevated probe output: {err}"))
}

fn store_live_report(
    raw: SystemReport,
    redact: bool,
    state: &State<'_, AppState>,
) -> Result<ScanResult, String> {
    let mut guard = state
        .last_raw_report
        .lock()
        .map_err(|_| "state lock poisoned".to_string())?;
    let prev_checklist = guard.as_ref().and_then(|r| r.physical_checklist.clone());
    let mut updated = raw;
    updated.physical_checklist = prev_checklist;
    *guard = Some(updated.clone());
    Ok(build_scan_result("live".to_string(), &updated, redact))
}

#[tauri::command]
async fn run_scan(redact: bool, state: State<'_, AppState>) -> Result<ScanResult, String> {
    let raw = tauri::async_runtime::spawn_blocking(|| active_probe().probe_all())
        .await
        .map_err(|err| format!("scan task failed: {err}"))?
        .map_err(|err| err.to_string())?;
    store_live_report(raw, redact, &state)
}

#[tauri::command]
async fn run_elevated_scan(redact: bool, state: State<'_, AppState>) -> Result<ScanResult, String> {
    let raw = tauri::async_runtime::spawn_blocking(|| {
        let probe = active_probe();
        if probe.current_privilege() == PrivilegeTier::Elevated {
            probe.probe_all().map_err(|err| err.to_string())
        } else {
            run_elevated_probe()
        }
    })
    .await
    .map_err(|err| format!("elevated scan task failed: {err}"))??;
    store_live_report(raw, redact, &state)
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
                        throttled: thermals.thermal_throttling == Some(true),
                    }
                }
                Err(_) => ThermalSample {
                    sec,
                    cpu_temp_c: None,
                    max_fan_rpm: None,
                    throttled: false,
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
    let summary = summarize_thermal_samples(&guard.samples, guard.elapsed_secs);
    Ok(StressStatus {
        running: guard.running,
        elapsed_secs: guard.elapsed_secs,
        duration_secs: guard.duration_secs,
        samples: guard.samples.clone(),
        summary,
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
    let base = if redact {
        redact_report(raw)
    } else {
        raw.clone()
    };
    let report = attach_fingerprint(&base);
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

#[tauri::command]
fn compare_with_fixture(
    fixture_id: String,
    redact: bool,
    state: State<'_, AppState>,
) -> Result<ReportComparison, String> {
    let guard = state
        .last_raw_report
        .lock()
        .map_err(|_| "state lock poisoned".to_string())?;
    let left_raw = guard
        .as_ref()
        .ok_or_else(|| "no scan report loaded yet".to_string())?;
    let left = if redact {
        redact_report(left_raw)
    } else {
        left_raw.clone()
    };
    let right_raw = find_fixture(&fixture_id)?;
    let right = if redact {
        redact_report(&right_raw)
    } else {
        right_raw
    };
    Ok(compare_reports(&left, &right))
}

#[tauri::command]
fn compare_with_json(
    json_content: String,
    redact: bool,
    state: State<'_, AppState>,
) -> Result<ReportComparison, String> {
    let guard = state
        .last_raw_report
        .lock()
        .map_err(|_| "state lock poisoned".to_string())?;
    let left_raw = guard
        .as_ref()
        .ok_or_else(|| "no scan report loaded yet".to_string())?;
    let left = if redact {
        redact_report(left_raw)
    } else {
        left_raw.clone()
    };
    let right_raw = parse_report_json(&json_content)?;
    let right = if redact {
        redact_report(&right_raw)
    } else {
        right_raw
    };
    Ok(compare_reports(&left, &right))
}

#[tauri::command]
fn verify_report_json(
    json_content: String,
    expected_code: Option<String>,
) -> Result<VerifyResult, String> {
    let report = parse_report_json(&json_content)?;
    let computed = compute_fingerprint(&report);
    let verified = verify_fingerprint(&report, expected_code.as_deref());
    let model_label = match (&report.identity.manufacturer, &report.identity.model) {
        (Some(mfr), Some(mdl))
            if !mdl
                .to_ascii_lowercase()
                .starts_with(&mfr.to_ascii_lowercase()) =>
        {
            format!("{mfr} {mdl}")
        }
        (_, Some(mdl)) => mdl.clone(),
        (Some(mfr), None) => mfr.clone(),
        _ => "Unknown laptop".to_string(),
    };
    Ok(VerifyResult {
        verified,
        computed_code: computed.short_code,
        embedded_code: report.fingerprint.as_ref().map(|f| f.short_code.clone()),
        redacted_payload: report.probe_meta.redacted,
        model_label,
    })
}

#[tauri::command]
fn estimate_negotiation_cmd(
    asking_price: f64,
    currency: String,
    redact: bool,
    state: State<'_, AppState>,
) -> Result<NegotiationEstimate, String> {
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
    Ok(estimate_negotiation(&verdict, asking_price, &currency))
}

#[tauri::command]
fn start_power_test(duration_secs: u16, state: State<'_, AppState>) -> Result<(), String> {
    let dur = duration_secs.clamp(10, 60);
    let cancel_token = Arc::new(AtomicBool::new(false));

    {
        let mut guard = state
            .power_test
            .lock()
            .map_err(|_| "power test lock poisoned".to_string())?;
        guard.cancel.store(true, Ordering::SeqCst);
        guard.running = true;
        guard.elapsed_secs = 0;
        guard.duration_secs = dur;
        guard.samples.clear();
        guard.cancel = Arc::clone(&cancel_token);
    }

    let power_arc = Arc::clone(&state.power_test);
    let cancel = Arc::clone(&cancel_token);
    std::thread::spawn(move || {
        let started = Instant::now();
        for sec in 0..=dur {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            let sample = match active_probe().probe_power() {
                Ok((bat, adp)) => PowerSample {
                    sec,
                    charge_percent: bat.as_ref().and_then(|b| b.charge_percent),
                    power_draw_mw: bat.as_ref().and_then(|b| b.power_draw_mw),
                    voltage_mv: bat.as_ref().and_then(|b| b.voltage_mv),
                    is_charging: bat.as_ref().map(|b| {
                        b.status.eq_ignore_ascii_case("charging")
                            || b.status.eq_ignore_ascii_case("full")
                    }),
                    charger_watts: adp.as_ref().and_then(|a| a.wattage_w),
                },
                Err(_) => PowerSample {
                    sec,
                    charge_percent: None,
                    power_draw_mw: None,
                    voltage_mv: None,
                    is_charging: None,
                    charger_watts: None,
                },
            };

            if let Ok(mut guard) = power_arc.lock() {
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
        if let Ok(mut guard) = power_arc.lock()
            && Arc::ptr_eq(&guard.cancel, &cancel)
        {
            guard.running = false;
        }
    });

    Ok(())
}

#[tauri::command]
fn get_power_test_status(state: State<'_, AppState>) -> Result<PowerTestStatus, String> {
    let guard = state
        .power_test
        .lock()
        .map_err(|_| "power test lock poisoned".to_string())?;
    let summary = summarize_power_samples(&guard.samples, guard.elapsed_secs);
    Ok(PowerTestStatus {
        running: guard.running,
        elapsed_secs: guard.elapsed_secs,
        duration_secs: guard.duration_secs,
        samples: guard.samples.clone(),
        summary,
    })
}

#[tauri::command]
fn stop_power_test(state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state
        .power_test
        .lock()
        .map_err(|_| "power test lock poisoned".to_string())?;
    guard.cancel.store(true, Ordering::SeqCst);
    guard.running = false;
    Ok(())
}

fn run_ram_sweep_passes(
    bytes: usize,
    cancel: &AtomicBool,
    mut on_progress: impl FnMut(u8, u8, u64),
) -> RamSweepResult {
    let started = Instant::now();
    let len = (bytes / 8).max(1024);
    let mut buf = vec![0u64; len];
    let mut bit_errors: u64 = 0;
    let mut passes_completed: u8 = 0;

    // Pass 1: Alternating 0xAA55 / 0x55AA pattern
    on_progress(1, 5, bit_errors);
    for (i, slot) in buf.iter_mut().enumerate() {
        *slot = if i & 1 == 0 {
            0xAAAA_5555_AAAA_5555
        } else {
            0x5555_AAAA_5555_AAAA
        };
    }
    if cancel.load(Ordering::Relaxed) {
        return RamSweepResult {
            bytes_tested: (len * 8) as u64,
            passes_completed,
            bit_errors,
            duration_ms: started.elapsed().as_millis() as u64,
        };
    }
    for (i, &val) in buf.iter().enumerate() {
        let expected = if i & 1 == 0 {
            0xAAAA_5555_AAAA_5555
        } else {
            0x5555_AAAA_5555_AAAA
        };
        if val != expected {
            bit_errors = bit_errors.saturating_add(u64::from((val ^ expected).count_ones()));
        }
    }
    passes_completed = 1;
    on_progress(1, 33, bit_errors);

    // Pass 2: Walking-ones bit pattern
    if !cancel.load(Ordering::Relaxed) {
        on_progress(2, 40, bit_errors);
        for (i, slot) in buf.iter_mut().enumerate() {
            let bit = 1u64 << (i & 63);
            *slot = if i & 64 == 0 { bit } else { !bit };
        }
        for (i, &val) in buf.iter().enumerate() {
            let bit = 1u64 << (i & 63);
            let expected = if i & 64 == 0 { bit } else { !bit };
            if val != expected {
                bit_errors = bit_errors.saturating_add(u64::from((val ^ expected).count_ones()));
            }
        }
        passes_completed = 2;
        on_progress(2, 66, bit_errors);
    }

    // Pass 3: Address-seeded SplitMix64 PRNG
    if !cancel.load(Ordering::Relaxed) {
        on_progress(3, 75, bit_errors);
        let mix = |i: usize| -> u64 {
            let mut z = (i as u64)
                .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                .wrapping_add(1);
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        };
        for (i, slot) in buf.iter_mut().enumerate() {
            *slot = mix(i);
        }
        for (i, &val) in buf.iter().enumerate() {
            let expected = mix(i);
            if val != expected {
                bit_errors = bit_errors.saturating_add(u64::from((val ^ expected).count_ones()));
            }
        }
        passes_completed = 3;
        on_progress(3, 100, bit_errors);
    }

    RamSweepResult {
        bytes_tested: (len * 8) as u64,
        passes_completed,
        bit_errors,
        duration_ms: started.elapsed().as_millis() as u64,
    }
}

#[tauri::command]
fn start_ram_sweep(size_mib: u32, state: State<'_, AppState>) -> Result<(), String> {
    let clamped_mib = size_mib.clamp(32, 256);
    let bytes = (clamped_mib as usize) * 1024 * 1024;
    let cancel_token = Arc::new(AtomicBool::new(false));

    {
        let mut guard = state
            .ram_sweep
            .lock()
            .map_err(|_| "ram sweep lock poisoned".to_string())?;
        guard.cancel.store(true, Ordering::SeqCst);
        guard.running = true;
        guard.pass = 1;
        guard.total_passes = 3;
        guard.progress_pct = 0;
        guard.bytes_tested = bytes as u64;
        guard.bit_errors = 0;
        guard.result = None;
        guard.cancel = Arc::clone(&cancel_token);
    }

    let ram_arc = Arc::clone(&state.ram_sweep);
    let cancel = Arc::clone(&cancel_token);
    std::thread::spawn(move || {
        let result = run_ram_sweep_passes(bytes, &cancel, |pass, pct, errs| {
            if let Ok(mut guard) = ram_arc.lock()
                && Arc::ptr_eq(&guard.cancel, &cancel)
            {
                guard.pass = pass;
                guard.progress_pct = pct;
                guard.bit_errors = errs;
            }
        });

        if let Ok(mut guard) = ram_arc.lock()
            && Arc::ptr_eq(&guard.cancel, &cancel)
        {
            guard.running = false;
            guard.pass = result.passes_completed;
            guard.progress_pct = if result.passes_completed >= 3 {
                100
            } else {
                guard.progress_pct
            };
            guard.bit_errors = result.bit_errors;
            guard.result = Some(result);
        }
    });

    Ok(())
}

#[tauri::command]
fn get_ram_sweep_status(state: State<'_, AppState>) -> Result<RamSweepStatus, String> {
    let guard = state
        .ram_sweep
        .lock()
        .map_err(|_| "ram sweep lock poisoned".to_string())?;
    Ok(RamSweepStatus {
        running: guard.running,
        pass: guard.pass,
        total_passes: guard.total_passes,
        progress_pct: guard.progress_pct,
        bytes_tested: guard.bytes_tested,
        bit_errors: guard.bit_errors,
        result: guard.result.clone(),
    })
}

#[tauri::command]
fn stop_ram_sweep(state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state
        .ram_sweep
        .lock()
        .map_err(|_| "ram sweep lock poisoned".to_string())?;
    guard.cancel.store(true, Ordering::SeqCst);
    guard.running = false;
    Ok(())
}

fn history_dir() -> PathBuf {
    if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
        return PathBuf::from(home).join("GoodAsNew-Inspections");
    }
    PathBuf::from("goodasnew-inspections")
}

fn safe_history_path(filename: &str) -> Result<PathBuf, String> {
    if filename.is_empty()
        || filename.contains('/')
        || filename.contains('\\')
        || filename.contains("..")
        || !filename.ends_with(".json")
    {
        return Err("invalid history filename".to_string());
    }
    Ok(history_dir().join(filename))
}

fn format_model_label(report: &SystemReport) -> String {
    match (&report.identity.manufacturer, &report.identity.model) {
        (Some(mfr), Some(mdl))
            if !mdl
                .to_ascii_lowercase()
                .starts_with(&mfr.to_ascii_lowercase()) =>
        {
            format!("{mfr} {mdl}")
        }
        (_, Some(mdl)) => mdl.clone(),
        (Some(mfr), None) => mfr.clone(),
        _ => "Unknown laptop".to_string(),
    }
}

#[tauri::command]
fn save_to_history(redact: bool, state: State<'_, AppState>) -> Result<HistoryEntry, String> {
    let guard = state
        .last_raw_report
        .lock()
        .map_err(|_| "state lock poisoned".to_string())?;
    let raw = guard
        .as_ref()
        .ok_or_else(|| "no scan report loaded yet".to_string())?;
    let base = if redact {
        redact_report(raw)
    } else {
        raw.clone()
    };
    let report = attach_fingerprint(&base);
    let verdict = evaluate_verdict(&report);

    let dir = history_dir();
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("failed creating inspection folder '{}': {e}", dir.display()))?;

    let model_label = format_model_label(&report);
    let slug: String = model_label
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    let receipt = report
        .fingerprint
        .as_ref()
        .map(|f| f.short_code.clone())
        .unwrap_or_else(|| "SNAP".to_string());
    let filename = format!(
        "{}-{}.json",
        if slug.is_empty() { "laptop" } else { &slug },
        receipt
    );
    let path = safe_history_path(&filename)?;

    let payload = serde_json::to_string_pretty(&serde_json::json!({
        "report": report,
        "verdict": verdict,
    }))
    .map_err(|e| format!("serialization failed: {e}"))?;
    std::fs::write(&path, payload).map_err(|e| format!("failed writing snapshot: {e}"))?;

    Ok(HistoryEntry {
        filename,
        collected_at: report.collected_at,
        model_label,
        zone: verdict.zone,
        score: verdict.score,
        receipt_code: report.fingerprint.map(|f| f.short_code),
    })
}

#[tauri::command]
fn list_history() -> Result<Vec<HistoryEntry>, String> {
    let dir = history_dir();
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let entries =
        std::fs::read_dir(&dir).map_err(|e| format!("failed reading inspection folder: {e}"))?;
    let mut out = Vec::new();
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Some(filename) = path
            .file_name()
            .and_then(|n| n.to_str())
            .map(str::to_string)
        else {
            continue;
        };
        if let Ok(raw) = std::fs::read_to_string(&path)
            && let Ok(report) = parse_report_json(&raw)
        {
            let verdict = evaluate_verdict(&report);
            out.push(HistoryEntry {
                filename,
                collected_at: report.collected_at.clone(),
                model_label: format_model_label(&report),
                zone: verdict.zone,
                score: verdict.score,
                receipt_code: report.fingerprint.map(|f| f.short_code),
            });
        }
    }
    out.sort_by(|a, b| b.collected_at.cmp(&a.collected_at));
    Ok(out)
}

#[tauri::command]
fn compare_with_history(
    filename: String,
    redact: bool,
    state: State<'_, AppState>,
) -> Result<ReportComparison, String> {
    let path = safe_history_path(&filename)?;
    let raw_json = std::fs::read_to_string(&path)
        .map_err(|e| format!("failed reading saved snapshot: {e}"))?;
    compare_with_json(raw_json, redact, state)
}

#[tauri::command]
fn delete_history_entry(filename: String) -> Result<(), String> {
    let path = safe_history_path(&filename)?;
    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| format!("failed deleting snapshot: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
fn export_history_csv() -> Result<String, String> {
    let dir = history_dir();
    if !dir.exists() {
        return Ok(export_inventory_csv(&[]));
    }
    let entries =
        std::fs::read_dir(&dir).map_err(|e| format!("failed reading inspection folder: {e}"))?;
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
    Ok(export_inventory_csv(&batch))
}

#[tauri::command]
fn probe_audio_devices() -> AudioHardwareInfo {
    meetup_hw::probe_audio_hardware()
}

#[tauri::command]
fn start_mic_meter(
    target_freq_hz: Option<f32>,
    state: State<'_, AppState>,
) -> Result<String, String> {
    meetup_hw::start_native_mic_meter(Arc::clone(&state.mic), target_freq_hz)
}

#[tauri::command]
fn set_mic_target_freq(
    target_freq_hz: Option<f32>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut guard = state
        .mic
        .lock()
        .map_err(|_| "mic state lock poisoned".to_string())?;
    guard.target_freq_hz = target_freq_hz;
    Ok(())
}

#[tauri::command]
fn get_mic_meter_status(state: State<'_, AppState>) -> Result<MicMeterStatus, String> {
    let guard = state
        .mic
        .lock()
        .map_err(|_| "mic state lock poisoned".to_string())?;
    Ok(MicMeterStatus {
        running: guard.running,
        backend: guard.backend.clone(),
        level_pct: guard.level_pct,
        peak_pct: guard.peak_pct,
        tone_ratio: guard.tone_ratio,
        error: guard.error.clone(),
    })
}

#[tauri::command]
fn stop_mic_meter(state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state
        .mic
        .lock()
        .map_err(|_| "mic state lock poisoned".to_string())?;
    guard.cancel.store(true, Ordering::SeqCst);
    guard.running = false;
    guard.level_pct = 0;
    Ok(())
}

#[tauri::command]
fn probe_cameras() -> Vec<CameraDeviceInfo> {
    meetup_hw::probe_cameras()
}

#[tauri::command]
fn start_camera_stream(state: State<'_, AppState>) -> Result<CameraDeviceInfo, String> {
    meetup_hw::start_native_camera_stream(Arc::clone(&state.camera))
}

#[tauri::command]
fn get_camera_frame(state: State<'_, AppState>) -> Result<CameraFrameResponse, String> {
    let guard = state
        .camera
        .lock()
        .map_err(|_| "camera state lock poisoned".to_string())?;
    Ok(CameraFrameResponse {
        running: guard.running,
        device_name: guard.device_name.clone(),
        width: guard.width,
        height: guard.height,
        format: guard.format.clone(),
        frame_seq: guard.frame_seq,
        data_url: guard.data_url.clone(),
        error: guard.error.clone(),
    })
}

#[tauri::command]
fn stop_camera_stream(state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state
        .camera
        .lock()
        .map_err(|_| "camera state lock poisoned".to_string())?;
    guard.cancel.store(true, Ordering::SeqCst);
    guard.running = false;
    Ok(())
}

#[tauri::command]
async fn run_storage_bench(state: State<'_, AppState>) -> Result<StorageBenchResult, String> {
    let is_nvme = state
        .last_raw_report
        .lock()
        .ok()
        .and_then(|g| {
            g.as_ref().map(|r| {
                r.storage
                    .iter()
                    .any(|d| d.protocol.eq_ignore_ascii_case("nvme"))
            })
        })
        .unwrap_or(false);
    tauri::async_runtime::spawn_blocking(move || meetup_hw::run_storage_benchmark(is_nvme))
        .await
        .map_err(|err| format!("storage benchmark task failed: {err}"))?
}

#[tauri::command]
fn probe_ports_snapshot(state: State<'_, AppState>) -> PortsSnapshot {
    let ac_fallback = state.last_raw_report.lock().ok().and_then(|g| {
        g.as_ref()
            .and_then(|r| r.adapter.as_ref().map(|a| a.connected))
    });
    meetup_hw::probe_ports_snapshot(ac_fallback)
}

#[tauri::command]
async fn probe_wireless_live(state: State<'_, AppState>) -> Result<WirelessCheckResult, String> {
    let (rssi, speed, bt) = state
        .last_raw_report
        .lock()
        .ok()
        .and_then(|g| {
            g.as_ref().map(|r| {
                (
                    r.network.wifi_rssi_dbm,
                    r.network.wifi_link_speed_mbps,
                    r.network.bluetooth_healthy,
                )
            })
        })
        .unwrap_or((None, None, None));
    tauri::async_runtime::spawn_blocking(move || meetup_hw::probe_wireless_live(rssi, speed, bt))
        .await
        .map_err(|err| format!("wireless probe task failed: {err}"))
}

#[cfg(target_os = "linux")]
fn configure_linux_media_permissions(app: &tauri::App) {
    use tauri::Manager;
    use webkit2gtk::glib::object::ObjectExt;
    use webkit2gtk::{PermissionRequestExt, SettingsExt, UserMediaPermissionRequest, WebViewExt};

    if let Some(window) = app.get_webview_window("main") {
        let _ = window.with_webview(|wv| {
            let view = wv.inner();
            if let Some(settings) = view.settings() {
                settings.set_enable_media_stream(true);
                settings.set_enable_webrtc(true);
            }
            view.connect_permission_request(|_, req| {
                if req.is::<UserMediaPermissionRequest>() {
                    req.allow();
                    return true;
                }
                false
            });
        });
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .setup(|app| {
            #[cfg(target_os = "linux")]
            configure_linux_media_permissions(app);
            let _ = app;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            run_scan,
            run_elevated_scan,
            load_fixture,
            list_fixtures,
            set_redaction,
            update_physical_checklist,
            start_stress_burst,
            get_stress_status,
            stop_stress_burst,
            start_power_test,
            get_power_test_status,
            stop_power_test,
            start_ram_sweep,
            get_ram_sweep_status,
            stop_ram_sweep,
            probe_audio_devices,
            start_mic_meter,
            set_mic_target_freq,
            get_mic_meter_status,
            stop_mic_meter,
            probe_cameras,
            start_camera_stream,
            get_camera_frame,
            stop_camera_stream,
            run_storage_bench,
            probe_ports_snapshot,
            probe_wireless_live,
            compare_with_fixture,
            compare_with_json,
            compare_with_history,
            verify_report_json,
            estimate_negotiation_cmd,
            save_to_history,
            list_history,
            delete_history_entry,
            export_history_csv,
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

    #[test]
    fn parses_probe_helper_flags_and_escapes_shell_arguments() {
        assert_eq!(
            parse_probe_helper_args([OsString::from("goodasnew-desktop")]).unwrap(),
            None
        );
        assert_eq!(
            parse_probe_helper_args([
                OsString::from("goodasnew-desktop"),
                OsString::from("--probe-json")
            ])
            .unwrap(),
            Some(ProbeHelperAction::Stdout)
        );
        assert_eq!(
            parse_probe_helper_args([
                OsString::from("goodasnew-desktop"),
                OsString::from("--probe-json-out"),
                OsString::from("/tmp/out.json")
            ])
            .unwrap(),
            Some(ProbeHelperAction::File(PathBuf::from("/tmp/out.json")))
        );
        assert!(
            parse_probe_helper_args([
                OsString::from("goodasnew-desktop"),
                OsString::from("--probe-json-out")
            ])
            .is_err()
        );
        assert_eq!(
            escape_posix_single_quoted("/tmp/My 'App'/bin"),
            "'/tmp/My '\"'\"'App'\"'\"'/bin'"
        );
        assert_eq!(escape_applescript_string("a\"b\\c"), "a\\\"b\\\\c");
        assert_eq!(
            escape_powershell_single_quoted("C:\\Users\\O'Brien\\app.exe"),
            "C:\\Users\\O''Brien\\app.exe"
        );
    }

    #[test]
    fn scan_result_attaches_verifiable_fingerprint() {
        let mint = find_fixture("mint_thinkpad_t14").expect("mint fixture");
        let res = build_scan_result("mint_thinkpad_t14".to_string(), &mint, true);
        let fp = res
            .report
            .fingerprint
            .as_ref()
            .expect("fingerprint attached");
        assert!(fp.short_code.starts_with("GAN-"));
        assert!(verify_fingerprint(&res.report, Some(&fp.short_code)));

        let wrapped = serde_json::to_string(&serde_json::json!({
            "report": res.report,
            "verdict": res.verdict
        }))
        .unwrap();
        let parsed = parse_report_json(&wrapped).expect("wrapped JSON parses");
        assert!(verify_fingerprint(&parsed, None));
    }

    #[test]
    fn ram_sweep_passes_cleanly_on_small_buffer() {
        let cancel = AtomicBool::new(false);
        let res = run_ram_sweep_passes(1024 * 1024, &cancel, |_, _, _| {});
        assert_eq!(res.passes_completed, 3);
        assert_eq!(res.bit_errors, 0);
        assert_eq!(res.bytes_tested, 1024 * 1024);
    }
}
