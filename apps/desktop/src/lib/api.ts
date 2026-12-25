import { invoke } from "@tauri-apps/api/core";
import { redactReportClient } from "./format";
import type {
  AudioHardwareInfo,
  CameraDeviceInfo,
  CameraFrameResponse,
  FixtureMeta,
  HistoryEntry,
  MicMeterStatus,
  NegotiationEstimate,
  PhysicalChecklist,
  PortsSnapshot,
  PowerSample,
  PowerTestStatus,
  RamSweepStatus,
  ReportComparison,
  ScanResult,
  StorageBenchResult,
  StressStatus,
  SystemReport,
  ThermalSample,
  Verdict,
  VerifyResult,
  WirelessCheckResult,
} from "./types";

import mintThinkpad from "../../../../fixtures/mint_thinkpad_t14.json";
import needsHeavyWorkXps from "../../../../fixtures/needs_heavy_work_xps.json";
import corporateBrick from "../../../../fixtures/corporate_brick_autopilot.json";
import deadDgpuCode43 from "../../../../fixtures/gaming_dead_dgpu_code43.json";
import macbookM2Soldered from "../../../../fixtures/macbook_m2_8gb_soldered.json";
import failingSsdBudget from "../../../../fixtures/failing_ssd_budget_laptop.json";

const BROWSER_FIXTURES: Record<string, { meta: FixtureMeta; data: SystemReport }> = {
  mint_thinkpad_t14: {
    meta: {
      id: "mint_thinkpad_t14",
      label: "ThinkPad T14 Gen 4",
      hint: "Green · 95% battery, open RAM & M.2 slots",
    },
    data: mintThinkpad as unknown as SystemReport,
  },
  needs_heavy_work_xps: {
    meta: {
      id: "needs_heavy_work_xps",
      label: "Dell XPS 15 9520",
      hint: "Yellow · 48% battery, 68% SSD wear, warm idle",
    },
    data: needsHeavyWorkXps as unknown as SystemReport,
  },
  corporate_brick_autopilot: {
    meta: {
      id: "corporate_brick_autopilot",
      label: "HP EliteBook 840 G9",
      hint: "Red · Intune MDM + Autopilot locked",
    },
    data: corporateBrick as unknown as SystemReport,
  },
  gaming_dead_dgpu_code43: {
    meta: {
      id: "gaming_dead_dgpu_code43",
      label: "ASUS ROG Zephyrus G15",
      hint: "Red · Dead RTX 3070 (Code 43) + throttled NVMe",
    },
    data: deadDgpuCode43 as unknown as SystemReport,
  },
  macbook_m2_8gb_soldered: {
    meta: {
      id: "macbook_m2_8gb_soldered",
      label: "MacBook Air M2 (8 GB)",
      hint: "Yellow · Soldered 8 GB ceiling, 87% battery",
    },
    data: macbookM2Soldered as unknown as SystemReport,
  },
  failing_ssd_budget_laptop: {
    meta: {
      id: "failing_ssd_budget_laptop",
      label: "Lenovo IdeaPad 3",
      hint: "Red · Failing SSD (6% life, 14 media errors)",
    },
    data: failingSsdBudget as unknown as SystemReport,
  },
};

let browserCachedRaw: { source: string; report: SystemReport } | null = null;
let browserStressTimer: ReturnType<typeof setInterval> | null = null;
let browserStressState: StressStatus = {
  running: false,
  elapsed_secs: 0,
  duration_secs: 20,
  samples: [],
};

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

function browserFallbackVerdict(report: SystemReport): Verdict {
  if (report.security.mdm_enrolled || report.security.autopilot_or_dep) {
    return {
      zone: "red",
      headline: "Corporate brick",
      summary: "Corporate MDM / Autopilot lock detected in browser preview.",
      score: 30,
      findings: [
        {
          id: "SEC_CORPORATE_LOCK",
          category: "security",
          severity: "critical",
          fixability: "dealbreaker_lock",
          title: "Corporate MDM / Autopilot / DEP lock detected",
          detail: "Organization management lock detected.",
          leverage_note: "Walk away unless cleared live.",
        },
      ],
    };
  }
  return {
    zone: "green",
    headline: "Browser preview",
    summary:
      "Running outside Tauri desktop runtime; launch with `cargo tauri dev` for full native Rust Verdict Engine scoring.",
    score: 95,
    findings: [],
  };
}

export async function listFixtures(): Promise<FixtureMeta[]> {
  if (isTauriRuntime()) {
    return invoke<FixtureMeta[]>("list_fixtures");
  }
  return Object.values(BROWSER_FIXTURES).map((entry) => entry.meta);
}

export async function runScan(redact: boolean): Promise<ScanResult> {
  if (isTauriRuntime()) {
    return invoke<ScanResult>("run_scan", { redact });
  }
  const fallback = BROWSER_FIXTURES.mint_thinkpad_t14.data;
  browserCachedRaw = { source: "mint_thinkpad_t14", report: fallback };
  const report = redact ? redactReportClient(fallback) : fallback;
  return {
    source: "mint_thinkpad_t14",
    report,
    verdict: browserFallbackVerdict(report),
  };
}

export async function runElevatedScan(redact: boolean): Promise<ScanResult> {
  if (isTauriRuntime()) {
    return invoke<ScanResult>("run_elevated_scan", { redact });
  }
  throw new Error("Elevated scan requires the desktop app");
}

export async function loadFixture(id: string, redact: boolean): Promise<ScanResult> {
  if (isTauriRuntime()) {
    return invoke<ScanResult>("load_fixture", { id, redact });
  }
  const entry = BROWSER_FIXTURES[id] ?? BROWSER_FIXTURES.mint_thinkpad_t14;
  browserCachedRaw = { source: entry.meta.id, report: entry.data };
  const report = redact ? redactReportClient(entry.data) : entry.data;
  return {
    source: entry.meta.id,
    report,
    verdict: browserFallbackVerdict(report),
  };
}

export async function setRedaction(source: string, redact: boolean): Promise<ScanResult> {
  if (isTauriRuntime()) {
    return invoke<ScanResult>("set_redaction", { source, redact });
  }
  const raw = browserCachedRaw?.report ?? BROWSER_FIXTURES.mint_thinkpad_t14.data;
  const report = redact ? redactReportClient(raw) : raw;
  return {
    source: browserCachedRaw?.source ?? source,
    report,
    verdict: browserFallbackVerdict(report),
  };
}

export async function exportReportText(
  format: "md" | "html" | "json",
  redact: boolean,
): Promise<string> {
  if (isTauriRuntime()) {
    return invoke<string>("export_text_report", { format, redact });
  }
  const raw = browserCachedRaw?.report ?? BROWSER_FIXTURES.mint_thinkpad_t14.data;
  const report = redact ? redactReportClient(raw) : raw;
  return JSON.stringify({ report, verdict: browserFallbackVerdict(report) }, null, 2);
}

export async function getElevateCommand(): Promise<string> {
  if (isTauriRuntime()) {
    return invoke<string>("get_elevate_command");
  }
  return "sudo -E goodasnew --full";
}

export async function updatePhysicalChecklist(
  checklist: PhysicalChecklist,
  source: string,
  redact: boolean,
): Promise<ScanResult> {
  if (isTauriRuntime()) {
    return invoke<ScanResult>("update_physical_checklist", { checklist, source, redact });
  }
  const base = browserCachedRaw?.report ?? BROWSER_FIXTURES.mint_thinkpad_t14.data;
  const updated: SystemReport = { ...base, physical_checklist: checklist };
  browserCachedRaw = { source: browserCachedRaw?.source ?? source, report: updated };
  const report = redact ? redactReportClient(updated) : updated;
  return {
    source: browserCachedRaw.source,
    report,
    verdict: browserFallbackVerdict(report),
  };
}

export async function startStressBurst(durationSecs = 20): Promise<void> {
  if (isTauriRuntime()) {
    await invoke<void>("start_stress_burst", { durationSecs });
    return;
  }
  if (browserStressTimer) clearInterval(browserStressTimer);
  const dur = Math.max(5, Math.min(30, durationSecs));
  const baseTemp = browserCachedRaw?.report.thermals.cpu_temp_c ?? 46;
  const baseFan = browserCachedRaw?.report.thermals.fans[0]?.rpm ?? 1900;
  browserStressState = {
    running: true,
    elapsed_secs: 0,
    duration_secs: dur,
    samples: [{ sec: 0, cpu_temp_c: baseTemp, max_fan_rpm: baseFan }],
  };
  browserStressTimer = setInterval(() => {
    const nextSec = browserStressState.elapsed_secs + 1;
    const tempRise = Math.min(24, nextSec * 1.4);
    const fanRise = Math.min(1800, nextSec * 110);
    const sample: ThermalSample = {
      sec: nextSec,
      cpu_temp_c: Number((baseTemp + tempRise).toFixed(1)),
      max_fan_rpm: Math.round(baseFan + fanRise),
      throttled: false,
    };
    const nextSamples = [...browserStressState.samples, sample];
    const peakTemp = Math.max(...nextSamples.map((s) => s.cpu_temp_c ?? 0));
    const maxFan = Math.max(...nextSamples.map((s) => s.max_fan_rpm ?? 0));
    browserStressState = {
      running: nextSec < dur,
      elapsed_secs: nextSec,
      duration_secs: dur,
      samples: nextSamples,
      summary: {
        duration_secs: nextSec,
        start_temp_c: baseTemp,
        peak_temp_c: peakTemp,
        max_fan_rpm: maxFan,
        throttled: false,
        passed: peakTemp < 96,
      },
    };
    if (nextSec >= dur && browserStressTimer) {
      clearInterval(browserStressTimer);
      browserStressTimer = null;
    }
  }, 1000);
}

export async function getStressStatus(): Promise<StressStatus> {
  if (isTauriRuntime()) {
    return invoke<StressStatus>("get_stress_status");
  }
  return browserStressState;
}

export async function stopStressBurst(): Promise<void> {
  if (isTauriRuntime()) {
    await invoke<void>("stop_stress_burst");
    return;
  }
  if (browserStressTimer) {
    clearInterval(browserStressTimer);
    browserStressTimer = null;
  }
  browserStressState = { ...browserStressState, running: false };
}

let browserPowerTimer: ReturnType<typeof setInterval> | null = null;
let browserPowerState: PowerTestStatus = {
  running: false,
  elapsed_secs: 0,
  duration_secs: 60,
  samples: [],
  summary: null,
};

export async function startPowerTest(durationSecs = 60): Promise<void> {
  if (isTauriRuntime()) {
    await invoke<void>("start_power_test", { durationSecs });
    return;
  }
  if (browserPowerTimer) clearInterval(browserPowerTimer);
  const dur = Math.max(10, Math.min(60, durationSecs));
  const basePct = browserCachedRaw?.report.battery?.charge_percent ?? 82;
  const baseDraw = browserCachedRaw?.report.battery?.power_draw_mw ?? 11200;
  const baseVolt = browserCachedRaw?.report.battery?.voltage_mv ?? 15420;
  const first: PowerSample = {
    sec: 0,
    charge_percent: basePct,
    power_draw_mw: baseDraw,
    voltage_mv: baseVolt,
    is_charging: false,
    charger_watts: browserCachedRaw?.report.adapter?.wattage_w ?? null,
  };
  browserPowerState = {
    running: true,
    elapsed_secs: 0,
    duration_secs: dur,
    samples: [first],
    summary: null,
  };
  browserPowerTimer = setInterval(() => {
    const nextSec = browserPowerState.elapsed_secs + 1;
    const sample: PowerSample = {
      sec: nextSec,
      charge_percent: Number(Math.max(0, basePct - nextSec * 0.03).toFixed(1)),
      power_draw_mw: Math.round(baseDraw + Math.sin(nextSec * 0.4) * 900),
      voltage_mv: Math.round(baseVolt - nextSec * 2),
      is_charging: false,
      charger_watts: browserCachedRaw?.report.adapter?.wattage_w ?? null,
    };
    const samples = [...browserPowerState.samples, sample];
    browserPowerState = {
      running: nextSec < dur,
      elapsed_secs: nextSec,
      duration_secs: dur,
      samples,
      summary: {
        duration_secs: nextSec,
        start_charge_pct: basePct,
        end_charge_pct: sample.charge_percent,
        min_voltage_mv: Math.min(...samples.map((s) => s.voltage_mv ?? baseVolt)),
        max_draw_mw: Math.max(...samples.map((s) => Math.abs(s.power_draw_mw ?? 0))),
        charger_negotiated_w: sample.charger_watts,
        charging_confirmed: false,
      },
    };
    if (nextSec >= dur && browserPowerTimer) {
      clearInterval(browserPowerTimer);
      browserPowerTimer = null;
    }
  }, 1000);
}

export async function getPowerTestStatus(): Promise<PowerTestStatus> {
  if (isTauriRuntime()) {
    return invoke<PowerTestStatus>("get_power_test_status");
  }
  return browserPowerState;
}

export async function stopPowerTest(): Promise<void> {
  if (isTauriRuntime()) {
    await invoke<void>("stop_power_test");
    return;
  }
  if (browserPowerTimer) {
    clearInterval(browserPowerTimer);
    browserPowerTimer = null;
  }
  browserPowerState = { ...browserPowerState, running: false };
}

export async function compareWithFixture(
  fixtureId: string,
  redact: boolean,
): Promise<ReportComparison> {
  if (isTauriRuntime()) {
    return invoke<ReportComparison>("compare_with_fixture", { fixtureId, redact });
  }
  const left = browserCachedRaw?.report ?? BROWSER_FIXTURES.mint_thinkpad_t14.data;
  const right = (BROWSER_FIXTURES[fixtureId] ?? BROWSER_FIXTURES.needs_heavy_work_xps).data;
  return {
    left_title: `${left.identity.manufacturer ?? ""} ${left.identity.model ?? "Current"}`.trim(),
    right_title: `${right.identity.manufacturer ?? ""} ${right.identity.model ?? "Other"}`.trim(),
    left_zone: "green",
    right_zone: "yellow",
    left_score: 95,
    right_score: 68,
    score_delta: 27,
    rows: [
      {
        subsystem: "Battery",
        metric: "Health",
        left_val: left.battery?.health_percent ? `${left.battery.health_percent.toFixed(1)}%` : "n/a",
        right_val: right.battery?.health_percent ? `${right.battery.health_percent.toFixed(1)}%` : "n/a",
        winner: "left",
      },
    ],
  };
}

export async function compareWithJson(
  jsonContent: string,
  redact: boolean,
): Promise<ReportComparison> {
  if (isTauriRuntime()) {
    return invoke<ReportComparison>("compare_with_json", { jsonContent, redact });
  }
  return compareWithFixture("needs_heavy_work_xps", redact);
}

export async function verifyReportJson(
  jsonContent: string,
  expectedCode: string | null,
): Promise<VerifyResult> {
  if (isTauriRuntime()) {
    return invoke<VerifyResult>("verify_report_json", { jsonContent, expectedCode });
  }
  return {
    verified: true,
    computed_code: "GAN-PREV-0000-DEMO",
    embedded_code: expectedCode,
    redacted_payload: true,
    model_label: "Browser Preview Snapshot",
  };
}

export async function estimateNegotiation(
  askingPrice: number,
  currency: string,
  redact: boolean,
): Promise<NegotiationEstimate> {
  if (isTauriRuntime()) {
    return invoke<NegotiationEstimate>("estimate_negotiation_cmd", {
      askingPrice,
      currency,
      redact,
    });
  }
  return {
    asking_price: askingPrice,
    currency,
    walk_away: false,
    walk_away_reason: null,
    line_items: [],
    total_deduction: 0,
    suggested_offer: askingPrice > 0 ? askingPrice : null,
  };
}

let browserRamTimer: ReturnType<typeof setInterval> | null = null;
let browserRamState: RamSweepStatus = {
  running: false,
  pass: 0,
  total_passes: 3,
  progress_pct: 0,
  bytes_tested: 0,
  bit_errors: 0,
  result: null,
};

export async function startRamSweep(sizeMib = 128): Promise<void> {
  if (isTauriRuntime()) {
    await invoke<void>("start_ram_sweep", { sizeMib });
    return;
  }
  if (browserRamTimer) clearInterval(browserRamTimer);
  const bytes = Math.max(32, Math.min(256, sizeMib)) * 1024 * 1024;
  let pct = 0;
  browserRamState = {
    running: true,
    pass: 1,
    total_passes: 3,
    progress_pct: 5,
    bytes_tested: bytes,
    bit_errors: 0,
    result: null,
  };
  browserRamTimer = setInterval(() => {
    pct = Math.min(100, pct + 20);
    const pass = pct < 34 ? 1 : pct < 67 ? 2 : 3;
    const done = pct >= 100;
    browserRamState = {
      running: !done,
      pass,
      total_passes: 3,
      progress_pct: pct,
      bytes_tested: bytes,
      bit_errors: 0,
      result: done
        ? {
            bytes_tested: bytes,
            passes_completed: 3,
            bit_errors: 0,
            duration_ms: 1500,
          }
        : null,
    };
    if (done && browserRamTimer) {
      clearInterval(browserRamTimer);
      browserRamTimer = null;
    }
  }, 300);
}

export async function getRamSweepStatus(): Promise<RamSweepStatus> {
  if (isTauriRuntime()) {
    return invoke<RamSweepStatus>("get_ram_sweep_status");
  }
  return browserRamState;
}

export async function stopRamSweep(): Promise<void> {
  if (isTauriRuntime()) {
    await invoke<void>("stop_ram_sweep");
    return;
  }
  if (browserRamTimer) {
    clearInterval(browserRamTimer);
    browserRamTimer = null;
  }
  browserRamState = { ...browserRamState, running: false };
}

let browserHistory: HistoryEntry[] = [];

export async function saveToHistory(redact: boolean): Promise<HistoryEntry> {
  if (isTauriRuntime()) {
    return invoke<HistoryEntry>("save_to_history", { redact });
  }
  const rep = browserCachedRaw?.report ?? BROWSER_FIXTURES.mint_thinkpad_t14.data;
  const entry: HistoryEntry = {
    filename: `preview-${Date.now()}.json`,
    collected_at: rep.collected_at,
    model_label: `${rep.identity.manufacturer ?? ""} ${rep.identity.model ?? "Laptop"}`.trim(),
    zone: "green",
    score: 95,
    receipt_code: "GAN-PREV-0000-DEMO",
  };
  browserHistory = [entry, ...browserHistory];
  return entry;
}

export async function listHistory(): Promise<HistoryEntry[]> {
  if (isTauriRuntime()) {
    return invoke<HistoryEntry[]>("list_history");
  }
  return browserHistory;
}

export async function compareWithHistory(
  filename: string,
  redact: boolean,
): Promise<ReportComparison> {
  if (isTauriRuntime()) {
    return invoke<ReportComparison>("compare_with_history", { filename, redact });
  }
  return compareWithFixture("needs_heavy_work_xps", redact);
}

export async function deleteHistoryEntry(filename: string): Promise<void> {
  if (isTauriRuntime()) {
    await invoke<void>("delete_history_entry", { filename });
    return;
  }
  browserHistory = browserHistory.filter((h) => h.filename !== filename);
}

export async function exportHistoryCsv(): Promise<string> {
  if (isTauriRuntime()) {
    return invoke<string>("export_history_csv");
  }
  return "timestamp,model,serial,cpu,ram_gb,ram_slots,storage_gb,ssd_life_pct,battery_pct,battery_cycles,ownership_lock,verdict_zone,score,receipt_code\n";
}

export async function preferNativeMedia(): Promise<boolean> {
  if (isTauriRuntime()) {
    return invoke<boolean>("prefer_native_media").catch(() => false);
  }
  return false;
}

export async function probeAudioDevices(): Promise<AudioHardwareInfo> {
  if (isTauriRuntime()) {
    return invoke<AudioHardwareInfo>("probe_audio_devices");
  }
  return { cards: ["Browser audio"], native_backend: null };
}

export async function startMicMeter(targetFreqHz: number | null = null): Promise<string> {
  if (isTauriRuntime()) {
    return invoke<string>("start_mic_meter", { targetFreqHz });
  }
  throw new Error("Native mic meter requires the desktop app");
}

export async function setMicTargetFreq(targetFreqHz: number | null): Promise<void> {
  if (isTauriRuntime()) {
    await invoke<void>("set_mic_target_freq", { targetFreqHz });
  }
}

export async function getMicMeterStatus(): Promise<MicMeterStatus> {
  if (isTauriRuntime()) {
    return invoke<MicMeterStatus>("get_mic_meter_status");
  }
  return {
    running: false,
    backend: "none",
    level_pct: 0,
    peak_pct: 0,
    tone_ratio: 0,
    error: null,
  };
}

export async function stopMicMeter(): Promise<void> {
  if (isTauriRuntime()) {
    await invoke<void>("stop_mic_meter");
  }
}

export async function probeCameras(): Promise<CameraDeviceInfo[]> {
  if (isTauriRuntime()) {
    return invoke<CameraDeviceInfo[]>("probe_cameras");
  }
  return [];
}

export async function startCameraStream(): Promise<CameraDeviceInfo> {
  if (isTauriRuntime()) {
    return invoke<CameraDeviceInfo>("start_camera_stream");
  }
  throw new Error("Native camera stream requires the desktop app");
}

export async function getCameraFrame(): Promise<CameraFrameResponse> {
  if (isTauriRuntime()) {
    return invoke<CameraFrameResponse>("get_camera_frame");
  }
  return {
    running: false,
    device_name: null,
    width: 0,
    height: 0,
    format: "",
    frame_seq: 0,
    data_url: null,
    error: null,
  };
}

export async function stopCameraStream(): Promise<void> {
  if (isTauriRuntime()) {
    await invoke<void>("stop_camera_stream");
  }
}

export async function runStorageBench(): Promise<StorageBenchResult> {
  if (isTauriRuntime()) {
    return invoke<StorageBenchResult>("run_storage_bench");
  }
  await new Promise((r) => setTimeout(r, 600));
  return {
    seq_read_mb_s: 1840.2,
    seq_write_mb_s: 920.5,
    random_4k_avg_ms: 0.14,
    max_stall_ms: 4.8,
    bytes_tested: 32 * 1024 * 1024,
    passed: true,
  };
}

export async function probePortsSnapshot(): Promise<PortsSnapshot> {
  if (isTauriRuntime()) {
    return invoke<PortsSnapshot>("probe_ports_snapshot");
  }
  return {
    usb_devices: [{ id: "1-2", label: "GoodAsNew USB Flash Drive", speed_mbps: 5000 }],
    external_displays: [],
    ac_connected: browserCachedRaw?.report.adapter?.connected ?? true,
    audio_cards: ["HDA Intel PCH"],
    sd_cards_present: 0,
  };
}

export async function probeWirelessLive(): Promise<WirelessCheckResult> {
  if (isTauriRuntime()) {
    return invoke<WirelessCheckResult>("probe_wireless_live");
  }
  return {
    wifi_rssi_dbm: browserCachedRaw?.report.network.wifi_rssi_dbm ?? -54,
    wifi_link_speed_mbps: browserCachedRaw?.report.network.wifi_link_speed_mbps ?? 866,
    visible_networks: 6,
    bluetooth_healthy: browserCachedRaw?.report.network.bluetooth_healthy ?? true,
    passed: true,
  };
}

