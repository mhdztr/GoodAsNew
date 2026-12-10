import { invoke } from "@tauri-apps/api/core";
import { redactReportClient } from "./format";
import type {
  FixtureMeta,
  PhysicalChecklist,
  ScanResult,
  StressStatus,
  SystemReport,
  ThermalSample,
  Verdict,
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
    };
    browserStressState = {
      running: nextSec < dur,
      elapsed_secs: nextSec,
      duration_secs: dur,
      samples: [...browserStressState.samples, sample],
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

