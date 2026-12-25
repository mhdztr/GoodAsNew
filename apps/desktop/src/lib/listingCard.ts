import {
  formatBytes,
  formatIdentityTitle,
  formatStorageCapacity,
  formatTbw,
} from "./format";
import type { SystemReport, Verdict } from "./types";

interface CardPalette {
  bg: string;
  surface: string;
  border: string;
  borderStrong: string;
  text: string;
  secondary: string;
  muted: string;
  green: string;
  yellow: string;
  red: string;
}

const DARK_PALETTE: CardPalette = {
  bg: "#101012",
  surface: "#151518",
  border: "rgba(242, 242, 245, 0.08)",
  borderStrong: "rgba(242, 242, 245, 0.16)",
  text: "#F2F2F5",
  secondary: "#9898A2",
  muted: "#6E6E78",
  green: "#4CC38A",
  yellow: "#E5A93C",
  red: "#E5484D",
};

const LIGHT_PALETTE: CardPalette = {
  bg: "#F6F5F2",
  surface: "#FFFFFF",
  border: "rgba(24, 23, 21, 0.10)",
  borderStrong: "rgba(24, 23, 21, 0.20)",
  text: "#171614",
  secondary: "#54514B",
  muted: "#706C64",
  green: "#15803D",
  yellow: "#A16207",
  red: "#DC2626",
};

const SANS = '"DM Sans", -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif';
const MONO = '"JetBrains Mono", ui-monospace, "SFMono-Regular", Menlo, monospace';

function roundRect(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  r: number,
) {
  ctx.beginPath();
  ctx.roundRect(x, y, w, h, r);
}

function truncateToWidth(
  ctx: CanvasRenderingContext2D,
  text: string,
  maxWidth: number,
): string {
  if (ctx.measureText(text).width <= maxWidth) {
    return text;
  }
  let clipped = text;
  while (clipped.length > 3 && ctx.measureText(`${clipped}…`).width > maxWidth) {
    clipped = clipped.slice(0, -1);
  }
  return `${clipped}…`;
}

function drawTruncatedText(
  ctx: CanvasRenderingContext2D,
  text: string,
  x: number,
  y: number,
  maxWidth: number,
) {
  ctx.fillText(truncateToWidth(ctx, text, maxWidth), x, y);
}

export function renderListingCardCanvas(
  report: SystemReport,
  verdict: Verdict,
  theme: "dark" | "light",
): HTMLCanvasElement {
  const width = 1200;
  const height = 675;
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext("2d");
  if (!ctx) return canvas;

  const pal = theme === "dark" ? DARK_PALETTE : LIGHT_PALETTE;
  const statusAccent =
    verdict.zone === "green" ? pal.green : verdict.zone === "yellow" ? pal.yellow : pal.red;

  // Canvas background
  ctx.fillStyle = pal.bg;
  ctx.fillRect(0, 0, width, height);

  const pad = 40;
  const innerW = width - pad * 2;

  // Top bench header — matching open-ring + emerald-check squircle mark
  ctx.fillStyle = pal.surface;
  ctx.strokeStyle = pal.borderStrong;
  ctx.lineWidth = 1.5;
  roundRect(ctx, pad, 32, 32, 32, 8);
  ctx.fill();
  ctx.stroke();

  ctx.strokeStyle = pal.secondary;
  ctx.lineWidth = 2.2;
  ctx.lineCap = "butt";
  ctx.beginPath();
  ctx.arc(pad + 16, 48, 8.5, -0.15, Math.PI * 1.62, false);
  ctx.stroke();

  ctx.strokeStyle = pal.green;
  ctx.lineWidth = 2.8;
  ctx.lineCap = "round";
  ctx.lineJoin = "round";
  ctx.beginPath();
  ctx.moveTo(pad + 12, 47.5);
  ctx.lineTo(pad + 15.2, 50.8);
  ctx.lineTo(pad + 23.5, 42.2);
  ctx.stroke();

  ctx.fillStyle = pal.text;
  ctx.font = `500 17px ${SANS}`;
  ctx.fillText("GoodAsNew", pad + 44, 54);

  const dateStr = report.collected_at.slice(0, 10);
  const privacyTxt = report.probe_meta.redacted
    ? `Privacy shield ON · ${dateStr}`
    : `Unredacted · ${dateStr}`;
  ctx.font = `500 13px ${MONO}`;
  ctx.fillStyle = pal.secondary;
  const privW = ctx.measureText(privacyTxt).width;
  ctx.fillText(privacyTxt, width - pad - privW, 53);

  // Calibrated Verdict Header Strip
  const bannerY = 84;
  const bannerH = 128;
  ctx.fillStyle = pal.surface;
  ctx.strokeStyle = pal.border;
  ctx.lineWidth = 1;
  roundRect(ctx, pad, bannerY, innerW, bannerH, 12);
  ctx.fill();
  ctx.stroke();

  const zoneText = `${verdict.zone[0].toUpperCase()}${verdict.zone.slice(1)} zone`;
  ctx.font = `500 13px ${SANS}`;
  ctx.fillStyle = statusAccent;
  ctx.fillText(zoneText, pad + 24, bannerY + 34);

  const modelTitle = formatIdentityTitle(report.identity);
  ctx.font = `500 13px ${SANS}`;
  ctx.fillStyle = pal.muted;
  const textAreaW = innerW - 180;
  const zoneW = ctx.measureText(zoneText).width;
  const clippedModel = truncateToWidth(ctx, `·  ${modelTitle}`, textAreaW - zoneW - 24);
  ctx.fillText(clippedModel, pad + 24 + zoneW + 14, bannerY + 34);

  ctx.font = `500 32px ${SANS}`;
  ctx.fillStyle = pal.text;
  drawTruncatedText(ctx, verdict.headline, pad + 24, bannerY + 74, textAreaW);

  ctx.font = `400 14px ${SANS}`;
  ctx.fillStyle = pal.secondary;
  drawTruncatedText(ctx, verdict.summary, pad + 24, bannerY + 104, textAreaW);

  // Clean minimal score ring on right side of banner (zero radial ticks / dots)
  const dialCx = width - pad - 74;
  const dialCy = bannerY + bannerH / 2 + 4;
  const ringR = 40;
  const startAngle = (150 * Math.PI) / 180;
  const sweep = (240 * Math.PI) / 180;
  const progressEnd = startAngle + sweep * (Math.max(0, Math.min(100, verdict.score)) / 100);

  ctx.lineWidth = 4.5;
  ctx.lineCap = "round";
  ctx.beginPath();
  ctx.arc(dialCx, dialCy, ringR, startAngle, startAngle + sweep);
  ctx.strokeStyle = pal.borderStrong;
  ctx.stroke();

  if (verdict.score > 0) {
    ctx.beginPath();
    ctx.arc(dialCx, dialCy, ringR, startAngle, progressEnd);
    ctx.strokeStyle = statusAccent;
    ctx.stroke();
  }

  ctx.fillStyle = pal.text;
  ctx.font = `500 24px ${SANS}`;
  const scoreTxt = `${verdict.score}`;
  const scoreW = ctx.measureText(scoreTxt).width;
  ctx.fillText(scoreTxt, dialCx - scoreW / 2, dialCy + 7);

  ctx.fillStyle = pal.muted;
  ctx.font = `400 11px ${SANS}`;
  const denomTxt = "/100";
  const denomW = ctx.measureText(denomTxt).width;
  ctx.fillText(denomTxt, dialCx - denomW / 2, dialCy + 23);

  // 2x3 Hardware & Health Grid
  const gridY = 232;
  const cols = 3;
  const gap = 16;
  const cellW = (innerW - gap * (cols - 1)) / cols;
  const cellH = 148;

  const batVal = report.battery
    ? report.battery.present
      ? report.battery.health_percent !== null
        ? `${report.battery.health_percent.toFixed(1)}%`
        : "Present"
      : "Missing"
    : "AC / Desktop";
  const batSub = report.battery?.present
    ? `${report.battery.cycle_count ?? "?"} cycles · ${report.battery.status.replace(/_/g, " ")}`
    : "No internal battery";

  const d0 = report.storage[0];
  const storVal = d0
    ? `${formatStorageCapacity(d0.capacity_bytes)} ${d0.protocol.toUpperCase()}`
    : "None";
  const storSub = d0?.smart
    ? `${d0.smart.remaining_life_percent !== null ? `${d0.smart.remaining_life_percent}% life` : "SMART OK"} · ${formatTbw(d0.smart.total_bytes_written)}`
    : d0
      ? "SMART unverified"
      : "No internal drive";

  const memVal = `${formatBytes(report.memory.total_bytes)}${report.memory.memory_type ? ` ${report.memory.memory_type}` : ""}`;
  const memSub = report.memory.is_soldered_only
    ? "Soldered · 0 free slots"
    : report.memory.total_slots !== null && report.memory.occupied_slots !== null
      ? `${report.memory.occupied_slots}/${report.memory.total_slots} slots · ${report.memory.free_slots ?? Math.max(0, report.memory.total_slots - report.memory.occupied_slots)} free`
      : report.memory.channel_mode ?? "Slot map unverified";

  const cpuVal = report.cpu.model ?? "Unknown CPU";
  const cpuSub = `${report.cpu.physical_cores ?? "?"}C / ${report.cpu.logical_threads ?? "?"}T${report.thermals.cpu_temp_c !== null ? ` · ${report.thermals.cpu_temp_c.toFixed(0)}°C idle` : ""}`;

  const primaryDisp = report.displays.find((d) => d.is_internal) ?? report.displays[0];
  const gpuFault = report.gpus.find((g) => !g.healthy);
  const dispGpuVal = gpuFault
    ? `GPU Fault (Code ${gpuFault.error_code ?? "?"})`
    : primaryDisp?.resolution_px
      ? `${primaryDisp.resolution_px[0]}x${primaryDisp.resolution_px[1]}${primaryDisp.refresh_hz ? ` @${primaryDisp.refresh_hz.toFixed(0)} Hz` : ""}`
      : report.gpus[0]?.name ?? "Display / GPU";
  const gpuNames = report.gpus.map((g) => g.name).filter(Boolean).join(" + ");
  const dispGpuSegments = [primaryDisp?.panel_model_id, gpuNames].filter(
    (s): s is string => Boolean(s && s.length > 0),
  );
  const dispGpuSub = gpuFault
    ? gpuFault.name
    : dispGpuSegments.length > 0
      ? dispGpuSegments.join(" · ")
      : "Graphics unverified";

  const lockDetected =
    report.security.mdm_enrolled ||
    report.security.autopilot_or_dep ||
    report.security.activation_lock;
  const secVal = lockDetected ? "Lock Detected" : "Clear Ownership";
  const secSub = `TPM ${report.security.tpm_present ? "Yes" : "No"} · Secure Boot ${report.security.secure_boot ? "On" : "Off"}`;

  const cells = [
    { label: "Battery health", val: batVal, sub: batSub, color: pal.text },
    { label: "Storage & endurance", val: storVal, sub: storSub, color: pal.text },
    { label: "Memory & upgradeability", val: memVal, sub: memSub, color: pal.text },
    { label: "Processor & thermals", val: cpuVal, sub: cpuSub, color: pal.text },
    {
      label: "Graphics & display",
      val: dispGpuVal,
      sub: dispGpuSub,
      color: gpuFault ? pal.red : pal.text,
    },
    {
      label: "Ownership & security",
      val: secVal,
      sub: secSub,
      color: lockDetected ? pal.red : pal.green,
    },
  ];

  cells.forEach((cell, i) => {
    const col = i % cols;
    const row = Math.floor(i / cols);
    const x = pad + col * (cellW + gap);
    const y = gridY + row * (cellH + gap);

    ctx.fillStyle = pal.surface;
    ctx.strokeStyle = pal.border;
    ctx.lineWidth = 1;
    roundRect(ctx, x, y, cellW, cellH, 12);
    ctx.fill();
    ctx.stroke();

    ctx.font = `400 13px ${SANS}`;
    ctx.fillStyle = pal.muted;
    ctx.fillText(cell.label, x + 20, y + 32);

    ctx.font = `500 21px ${MONO}`;
    ctx.fillStyle = cell.color;
    drawTruncatedText(ctx, cell.val, x + 20, y + 76, cellW - 40);

    ctx.font = `400 13px ${MONO}`;
    ctx.fillStyle = pal.secondary;
    drawTruncatedText(ctx, cell.sub, x + 20, y + 114, cellW - 40);
  });

  // Physical Meetup Checklist Bar
  const chk = report.physical_checklist;
  const barY = 560;
  ctx.fillStyle = pal.surface;
  ctx.strokeStyle = pal.border;
  ctx.lineWidth = 1;
  roundRect(ctx, pad, barY, innerW, 56, 12);
  ctx.fill();
  ctx.stroke();

  ctx.font = `400 13px ${SANS}`;
  ctx.fillStyle = pal.muted;
  ctx.fillText("Physical meetup checks", pad + 20, barY + 33);

  let chkSummary = "Not recorded on this machine yet";
  if (chk) {
    const badges: string[] = [];
    if (chk.dead_pixels_passed !== null) {
      badges.push(`Display: ${chk.dead_pixels_passed ? "Pass" : "Issue"}`);
    }
    if (chk.keyboard_passed !== null) {
      badges.push(`Keyboard: ${chk.keyboard_passed ? "Pass" : "Issue"}`);
    }
    if (chk.audio_mic_passed !== null) {
      badges.push(`Audio/Mic: ${chk.audio_mic_passed ? "Pass" : "Issue"}`);
    }
    if (chk.webcam_passed !== null) {
      badges.push(`Webcam: ${chk.webcam_passed ? "Pass" : "Issue"}`);
    }
    if (chk.storage_bench) {
      badges.push(`SSD: ${Math.round(chk.storage_bench.seq_read_mb_s)} MB/s`);
    }
    if (chk.gpu_sanity) {
      badges.push(`GPU 3D: ${chk.gpu_sanity.passed ? "Pass" : "Issue"}`);
    }
    if (chk.thermal_stress) {
      badges.push(`Thermal: ${chk.thermal_stress.passed ? "Pass" : "Warn"}`);
    }
    if (chk.ports_checked.length > 0) {
      badges.push(`Ports: ${chk.ports_checked.join(", ")}`);
    }
    if (badges.length > 0) chkSummary = badges.join("  ·  ");
  }
  ctx.font = `500 13px ${MONO}`;
  ctx.fillStyle = pal.text;
  drawTruncatedText(ctx, chkSummary, pad + 196, barY + 33, innerW - 216);

  // Footer
  ctx.font = `400 12px ${MONO}`;
  ctx.fillStyle = pal.muted;
  const receiptSuffix = report.fingerprint?.short_code
    ? ` · Receipt ${report.fingerprint.short_code}`
    : "";
  ctx.fillText(
    `Inspected offline with GoodAsNew v${report.schema_version}${receiptSuffix} · Zero telemetry`,
    pad,
    height - 24,
  );

  return canvas;
}

export function canvasToPngBlob(canvas: HTMLCanvasElement): Promise<Blob> {
  return new Promise((resolve, reject) => {
    canvas.toBlob((blob) => {
      if (blob) resolve(blob);
      else reject(new Error("Canvas PNG encoding failed"));
    }, "image/png");
  });
}

export async function downloadCanvasPng(
  canvas: HTMLCanvasElement,
  filename: string,
): Promise<void> {
  const blob = await canvasToPngBlob(canvas);
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
