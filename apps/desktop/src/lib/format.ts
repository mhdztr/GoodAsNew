import type {
  FindingSeverity,
  Fixability,
  IdentityInfo,
  SystemReport,
} from "./types";

const GIB = 1024 * 1024 * 1024;
const MIB = 1024 * 1024;
const TB = 1000 * 1000 * 1000 * 1000;

export function plural(count: number, singular: string, pluralForm?: string): string {
  const form = count === 1 ? singular : (pluralForm ?? `${singular}s`);
  return `${count} ${form}`;
}

export function formatBytes(bytes: number | null | undefined): string {
  if (bytes === null || bytes === undefined || bytes <= 0) return "Unknown";
  if (bytes >= GIB) {
    const gb = bytes / GIB;
    return gb >= 100 ? `${gb.toFixed(0)} GB` : `${gb.toFixed(1)} GB`;
  }
  return `${(bytes / MIB).toFixed(0)} MB`;
}

export function formatStorageCapacity(bytes: number): string {
  if (bytes <= 0) return "Unknown";
  const gbDecimal = bytes / 1_000_000_000;
  if (gbDecimal >= 950) {
    return `${(gbDecimal / 1000).toFixed(1)} TB`;
  }
  return `${gbDecimal.toFixed(0)} GB`;
}

export function formatTbw(bytes: number | null | undefined): string {
  if (bytes === null || bytes === undefined) return "Unavailable";
  const tbw = bytes / TB;
  return tbw >= 10 ? `${tbw.toFixed(0)} TBW` : `${tbw.toFixed(1)} TBW`;
}

export function formatMwh(mwh: number | null | undefined): string {
  if (mwh === null || mwh === undefined) return "Unknown";
  return `${(mwh / 1000).toFixed(1)} Wh`;
}

export function formatHours(hours: number | null | undefined): string {
  if (hours === null || hours === undefined) return "Unavailable";
  if (hours >= 24) {
    return `${hours.toLocaleString()} hrs (${Math.round(hours / 24)} days)`;
  }
  return `${hours} hrs`;
}

export function formatIdentityTitle(identity: IdentityInfo): string {
  const mfr = identity.manufacturer?.trim();
  const mdl = identity.model?.trim();
  if (mfr && mdl) {
    if (mdl.toLowerCase().startsWith(mfr.toLowerCase())) return mdl;
    return `${mfr} ${mdl}`;
  }
  return mdl ?? mfr ?? "Unknown laptop";
}

export function formatSeverity(sev: FindingSeverity): string {
  switch (sev) {
    case "critical":
      return "Dealbreaker";
    case "warning":
      return "Attention";
    case "positive":
      return "Verified";
    case "info":
      return "Note";
  }
}

export function formatFixability(fix: Fixability): string | null {
  switch (fix) {
    case "cheap_and_easy":
      return "Cheap fix";
    case "moderate_repair":
      return "Moderate repair";
    case "permanent_or_expensive":
      return "Permanent";
    case "dealbreaker_lock":
      return "Lock";
    case "not_applicable":
      return null;
  }
}

export function formatBool(val: boolean | null | undefined, yes = "Yes", no = "No"): string {
  if (val === true) return yes;
  if (val === false) return no;
  return "Unverified";
}

export const HARDWARE_GLOSSARY: Record<string, string> = {
  "Unsafe shutdowns":
    "Count of sudden power losses or hard crashes before the SSD flushed its cache. High counts relative to power cycles warrant a stability check.",
  "Media errors":
    "Uncorrected read/write integrity errors detected by the SSD controller. Any non-zero count signals dying flash memory.",
  "Percentage used":
    "Manufacturer estimate of SSD flash endurance consumed (0% is brand new, 100%+ means rated write endurance is exhausted).",
  "Available spare":
    "Remaining reserve flash blocks the SSD controller uses to replace worn cells. Dropping below 20% signals near-end-of-life.",
  "PCIe link":
    "Negotiated bus generation and lane count. An x4 NVMe drive running at x2 or x1 is throttled by a slower slot or board issue.",
  "EDID panel ID":
    "Hardware model burned into the LCD panel firmware. Compare it against notebookcheck/OEM specs to confirm it was not swapped for a cheap TN screen.",
  "Bit depth":
    "Color bits per channel. Budget TN panels often report 6-bit; quality IPS/OLED panels typically report 8-bit or 10-bit.",
  "Row of chips":
    "SMBIOS code meaning RAM chips are soldered directly to the motherboard and cannot be swapped or upgraded.",
  "Code 43":
    "Windows Device Manager code indicating the GPU driver or firmware failed to initialize hardware — a common symptom of a dead discrete GPU.",
  "MDM / Autopilot / DEP":
    "Enterprise device management enrollment. Even after wiping the drive, the laptop can re-lock to a company tenant during setup.",
  "Activation Lock":
    "Apple Find My / hardware lock tied to a previous iCloud account. Requires the seller's credentials to erase or reactivate.",
  "Computrace":
    "Firmware-level theft recovery agent (Absolute) embedded in BIOS/UEFI that persists across OS reinstalls and drive swaps.",
  "TPM 2.0":
    "Hardware security module required for Windows 11 and hardware-backed disk encryption keys.",
  "Secure Boot":
    "UEFI signature verification ensuring only trusted bootloaders load at startup.",
};

export function maskSerialClient(raw: string): string {
  const trimmed = raw.trim();
  if (!trimmed) return "";
  if (trimmed.length <= 4) return "••••";
  return `••••-••••-${trimmed.slice(-4)}`;
}

export function redactReportClient(report: SystemReport): SystemReport {
  const clone: SystemReport = structuredClone(report);
  clone.probe_meta.redacted = true;
  if (clone.identity.serial_number) {
    clone.identity.serial_number = maskSerialClient(clone.identity.serial_number);
  }
  if (clone.identity.hostname) {
    clone.identity.hostname = "[Redacted Host]";
  }
  for (const drive of clone.storage) {
    if (drive.serial_number) {
      drive.serial_number = maskSerialClient(drive.serial_number);
    }
  }
  clone.network.mac_addresses = clone.network.mac_addresses.map((mac) => {
    const parts = mac.split(/[:\-]/);
    return parts.length === 6 ? `XX:XX:XX:XX:${parts[4]}:${parts[5]}` : "XX:XX:XX:XX:XX:XX";
  });
  return clone;
}

export function downloadTextFile(filename: string, content: string, mime: string): void {
  const blob = new Blob([content], { type: mime });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

