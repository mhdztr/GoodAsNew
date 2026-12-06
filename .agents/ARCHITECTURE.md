# ARCHITECTURE.md — Technical Architecture

## 1. Design Goals

- **Tiny Portable Footprint:** `< 10 MB` release desktop binary, `< 4 MB` CLI binary, zero external runtime dependencies (no Python, no Node runtime, no `smartmontools` required to run).
- **Zero-Install Meetup UX:** Runs directly from a USB drive or Downloads folder without writing registry keys or config files unless the user exports a report.
- **Strict Separation of Concerns:** Hardware telemetry (`probe-*`) is cleanly decoupled from scoring/verdicts/exporters (`core`) and presentation (`apps/desktop`, `crates/cli`).

---

## 2. Monorepo Workspace Layout

```text
GoodAsNew/
├── .agents/                    # Living project specs, phases, design system, changelog, local skills
├── .github/                    # CI, release, security workflows & issue/PR templates
├── crates/
│   ├── core/                   # OS-agnostic schema, Verdict Engine, privacy redactor, report exporters
│   ├── probe-linux/            # Linux native probes (sysfs, DMI/SMBIOS, EDID, NVMe/SATA ioctls, hwmon)
│   ├── probe-windows/          # Windows native probes (Win32 IOCTLs, SMBIOS, DXGI, Registry EDID/MDM)
│   ├── probe-macos/            # macOS native probes (IOKit, sysctl, profiles/Activation Lock)
│   └── cli/                    # Companion standalone CLI (`goodasnew`)
├── apps/
│   └── desktop/                # Tauri v2 + Svelte 5 + Vite + Tailwind v4 desktop app
├── fixtures/                   # Anonymized SystemReport JSON fixtures for CI & UI testing
├── Cargo.toml                  # Shared workspace & size-optimized release profile
└── README.md
```

---

## 3. Core Probe Contract (`HardwareProbe`)

Defined in `crates/core/src/probe.rs`:

```rust
pub trait HardwareProbe: Send + Sync {
    fn os_name(&self) -> &'static str;
    fn current_privilege(&self) -> PrivilegeTier;
    fn probe_all(&self) -> Result<SystemReport, ProbeError>;
}
```

### Two-Tier Privilege Model
GoodAsNew **never** demands an admin/UAC/sudo wall just to launch:
1. **`PrivilegeTier::Standard` (Default):**
   - Runs immediately on launch.
   - Reads CPU, RAM totals (and slot info where readable without root), GPU, Display/EDID, Battery, OS/Security basics, Network adapters, and runs all interactive physical tests.
2. **`PrivilegeTier::Elevated` (Optional One-Click Deep Scan):**
   - Unlocks raw NVMe/SATA SMART ioctls (`/dev/nvme*`, `\\.\PhysicalDrive*`) and full SMBIOS tables (`/sys/firmware/dmi/tables/DMI`) when blocked by OS permissions.
   - Locked metrics display an honest `requires_elevation: true` status with a single button to re-run elevated if desired.

---

## 4. Per-OS Native Telemetry Strategy

| Subsystem | Linux (`probe-linux`) | Windows (`probe-windows`) | macOS (`probe-macos`) |
| :--- | :--- | :--- | :--- |
| **Identity & BIOS** | `/sys/class/dmi/id/*`, `/sys/firmware/dmi/tables/SMBIOS` | `GetSystemFirmwareTable('RSMB', ...)` | `sysctl hw.model`, `IOPlatformExpertDevice` |
| **Battery & AC** | `/sys/class/power_supply/BAT*`, `AC*`/`ACAD*` | `SetupDiGetClassDevs` + `IOCTL_BATTERY_QUERY_INFORMATION` | `IOKit` `AppleSmartBattery` |
| **Storage & SMART** | `/sys/block/*`, `/dev/nvme*` ioctls, `SG_IO` ATA pass-through | `CreateFile` + `IOCTL_STORAGE_QUERY_PROPERTY` / NVMe / ATA | `IOKit` `IONVMeSMARTInterface` / `diskutil` fallback |
| **Memory & Slots** | Raw SMBIOS Type 16 & Type 17 parsing | Raw SMBIOS Type 16 & Type 17 parsing | `sysctl hw.memsize`, `system_profiler SPMemoryDataType` |
| **Expansion Slots** | SMBIOS Type 9 + `/sys/bus/pci/devices` | SMBIOS Type 9 + SetupAPI PCIe | `system_profiler SPNVMeDataType` / `SPPCIeDataType` |
| **CPU & Thermals** | `/proc/cpuinfo`, `cpuid`, `/sys/class/hwmon/*`, `/sys/class/thermal/*` | Registry + `cpuid` + WMI/PDH/MSR-free thermal zones | `sysctl machdep.cpu.*`, `IOHIDEventSystem` / `powermetrics` |
| **GPU** | `/sys/class/drm/card*`, PCI vendor/device + `drm` | DXGI (`IDXGIAdapter1`) + SetupAPI device status (`CM_Get_DevNode_Status` for Code 43) | `IOAccelerator` / Metal device properties |
| **Display (EDID)** | `/sys/class/drm/*/edid` (128/256-byte EDID parser in `core`) | Registry `DISPLAY\*\Device Parameters\EDID` | `IOKit` `IODisplayConnect` / `AppleCLCD2` EDID |
| **Locks & Security** | `/sys/class/tpm/tpm0`, `/sys/firmware/efi/efivars/SecureBoot-*` | Registry `Enrollments`/Autopilot, `manage-bde`, TPM WMI, SoftwareLicensing | `profiles status -type enrollment`, `fdesetup status`, `nvram` |

Note: The **128-byte EDID parser** and **SMBIOS Type 0/1/2/9/16/17 decoder** live in `crates/core` so Windows and Linux share one battle-tested parser!

---

## 5. Desktop App & IPC Architecture

- **Backend (`apps/desktop/src-tauri`):**
  - Thin Tauri v2 command layer calling `goodasnew_core` and the OS-specific `probe-*` crate selected via Cargo target dependencies.
  - Commands:
    - `get_app_info() -> AppInfo`
    - `run_scan(redact: bool) -> ScanResult` (returns `SystemReport` + `Verdict`)
    - `load_fixture(name: String) -> ScanResult` (dev/demo/test mode)
    - `run_stress_burst(seconds: u8) -> ThermalBurstResult`
    - `export_report(format: ExportFormat, path: String, redact: bool) -> Result<(), String>`
- **Frontend (`apps/desktop/src`):**
  - Svelte 5 (`$state`, `$derived`) + TypeScript + Tailwind CSS v4 + `lucide-svelte`.
  - Zero heavy charting libraries; custom lightweight SVG gauges and clean slot visualizations following `.agents/DESIGN.md`.

---

## 6. Binary Size & Performance Budget

- Workspace `[profile.release]` uses `lto = true`, `codegen-units = 1`, `opt-level = "z"`, `strip = true`, `panic = "abort"`.
- Avoid pulling heavy crates (`tokio` full features, `reqwest`, `rusqlite`, `image` bloated codecs where unneeded). Prefer `std::thread`, direct OS APIs, and minimal dependencies.
- Target cold scan latency: `< 500 ms` on SSD laptops in Tier-1 Standard mode.
