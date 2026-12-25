# CHANGELOG.md — GoodAsNew

All notable changes to this project will be documented in this file.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Conventional Commits](https://www.conventionalcommits.org/).

---

## [Unreleased]

---

## [1.3.0] - 2026-12-25

### Fixed (2026-12-25 — Linux AppImage & WebKitGTK 2.54 Mic/Webcam Crash + Cross-Platform Clippy)
- **WebKitGTK 2.54 `SIGABRT` Black-Screen Fix:** Diagnosed `WebKitWebProcess` `SIGABRT` inside `GStreamerCaptureDeviceManager` (`WTF::checkAuxiliaryProcessType` / `gst_object_ref_sink`) triggered by WebView `getUserMedia` on Linux. Added `prefer_native_media` in `apps/desktop/src-tauri/src/lib.rs` so Linux desktop routes microphone and webcam capture directly to our zero-crate native PipeWire/PulseAudio/ALSA and V4L2 backends (never calling WebKitGTK `getUserMedia`), removed the `webkit2gtk` permission hook, and hardened `GpuSanityTester.svelte` WebGL resource cleanup.
- **Cross-Platform CI Lints:** Scoped Linux-only `tauri::Manager`, `Ordering`, `Duration`, and native-fallback helpers (`encode_base64`, `goertzel_tone_ratio`, `yuyv_to_bmp`) so `cargo clippy --workspace --all-targets -- -D warnings` passes cleanly on Windows and macOS CI runners as well as Linux.
- **WebKitGTK MediaStream + Progressive Constraints:** Enabled Linux WebKitGTK `set_enable_media_stream(true)` / `set_enable_webrtc(true)` and automatic `UserMediaPermissionRequest` approval in `apps/desktop/src-tauri/src/lib.rs`, plus progressive `getUserMedia` constraint fallbacks in `AudioMicTester.svelte` and `WebcamTrackpadTester.svelte`.
- **Zero-Crate Native Linux Audio & V4L2 Webcam Fallbacks:** Added `apps/desktop/src-tauri/src/meetup_hw.rs` providing native Linux microphone capture (`pw-record --raw` / `parec` / `arecord` with sanitized `LD_LIBRARY_PATH` for AppImages + pure-Rust Goertzel tone detector) and pure-Rust Linux V4L2 `/dev/video*` live webcam streaming (`MJPEG` + `YUYV`-to-`BMP`), seamlessly catching WebKitGTK AppImage `Invalid constraint` failures.

### Added (2026-12-25 — Automated Meetup Tests & Expanded Meetup Suite)
- **One-Click Automated Meetup Suite:** Added a unified runner at the top of `MeetupTestsView.svelte` orchestrating inline display refresh-rate vs EDID measurement, storage speed/stall bench, 64 MiB RAM sweep, WebGL2 GPU sanity check, offline wireless/Bluetooth radio check, quick webcam liveness, and optional acoustic loopback + 15s thermal burst.
- **New Lightweight Automated Tests:**
  - `StorageBenchTester.svelte` (`run_storage_bench`): 32 MiB incompressible temp-file sequential read/write + 256 random 4K read latency & stall detector (`std::fs`, RAII cleanup).
  - `GpuSanityTester.svelte`: 3-second vanilla WebGL2 shader & stability check catching driver crashes, context loss, or software rendering fallbacks.
  - `PortHotplugTester.svelte` (`probe_ports_snapshot`): Live hot-plug watcher automatically verifying USB ports (with negotiated link speed), external displays, SD cards, and AC/USB-C charger connections.
  - `WirelessLiveTester.svelte` (`probe_wireless_live`): 100% offline Wi-Fi RSSI, visible nearby AP count, and Bluetooth controller live sanity check.
- **Automated Upgrades to Existing Tests:** Added 3.5s automated speaker-to-mic acoustic loopback (`AudioMicTester.svelte`), automatic non-black webcam liveness & trackpad milestone tracking (`WebcamTrackpadTester.svelte`), persisted auto-scored `ThermalStressResult` (`ThermalStressTester.svelte`), automatic `PowerDrainTester.svelte` status classification, and automatic stuck-key/chatter failure flagging (`KeyboardTester.svelte`).
- **Schema, Verdict & Export Integration:** Extended `PhysicalChecklist` (`crates/core/src/schema.rs` and `.agents/DATA_SCHEMA.md`) with backward-compatible `thermal_stress`, `storage_bench`, `gpu_sanity`, `audio_loopback`, `wireless_check`, and `usb_ports_verified`, wired `THERMAL_STRESS_THROTTLE`, `STORAGE_BENCH_SLOW_OR_STALLED`, `GPU_SANITY_FAILED`, and `GPU_SANITY_SOFTWARE_FALLBACK` into `crates/core/src/verdict.rs`, and updated Markdown/HTML/PNG exports.

---

## [1.2.0] - 2026-12-13

### Added (2026-12-13 — Phase 13 / Track C: Flipper, Refurbisher & Power-User Workflow)
- **C1. Opt-In Local Inspection Log & RFC-4180 Inventory CSV Export:** Added `crates/core/src/export/csv.rs` (`export_inventory_csv`), opt-in desktop commands (`save_to_history`, `list_history`, `compare_with_history`, `delete_history_entry`, `export_history_csv`) saving to `~/GoodAsNew-Inspections/` only on explicit user action, CLI `--save-log <DIR>` and `goodasnew export-csv <DIR>`, and the **Saved inspection log** panel inside `CompareView.svelte`.
- **C2. CLI Diff & Refurbishment Proof (`goodasnew diff`):** Added `export_comparison_markdown` and `export_comparison_html` in `crates/core/src/export/csv.rs` and `goodasnew diff <before.json> <after.json> [--export md|html|json] [-o PATH]` in `crates/cli/src/main.rs`.
- **C3. Multi-OS USB Portable Kit (`GoodAsNew-USB-Kit-<tag>.zip`):** Added `Assemble Multi-OS USB Portable Kit` to `.github/workflows/release.yml`, packaging Windows, macOS, and Linux desktop + CLI binaries alongside `reports/` and `START_HERE.txt`, automatically hashed in `SHA256SUMS.txt`.

### Added (2026-12-13 — Phase 12 / Track B: Deeper Hardware & Scammer Traps)
- **B1. Native Linux SATA SMART (`SG_IO`) & Shared ATA Parser:** Implemented zero-unsafe 512-byte ATA SMART decoder in `crates/core/src/parsers/ata_smart.rs` and raw Linux `SG_IO` (`0x2285`) SAT ATA PASS-THROUGH(16) `SMART READ DATA` (`0xB0/0xD0`) in `crates/probe-linux/src/storage.rs` (zero `smartctl` dependency; gracefully reports `LockedMetric` on `EACCES`).
- **B2. Display Motion / Refresh Rate & Touchscreen Digitizer Testers:** Built `DisplayMotionModal.svelte` (live `requestAnimationFrame` Hz + frame-jitter readout + high-contrast dual-speed bars) and `TouchscreenModal.svelte` (`12x8` Pointer Events drag-grid dead-zone detector), persisting `display_measured_hz` and `touchscreen_passed` in `PhysicalChecklist` and Markdown/HTML exports.
- **B3. BIOS Supervisor Password & Firmware Lock Detection:** Added native Linux `firmware-attributes` (`/sys/class/firmware-attributes/*/authentication/*/is_enabled`), Windows OEM WMI (`Lenovo_BiosPasswordSettings`, `DCIM_BIOSPassword`), and macOS `firmwarepasswd -check` probes, promoting `SEC_BIOS_PASSWORD` to `Critical` + `DealbreakerLock` in `crates/core/src/verdict.rs` and surfacing `bios_lock_source` in Deep Dive.
- **B4. Wi-Fi Signal Strength (RSSI) & Bluetooth Radio Sanity Check:** Populated `wifi_rssi_dbm`, `wifi_link_speed_mbps`, and `bluetooth_healthy` across Linux (`/proc/net/wireless` + `/sys/class/bluetooth` + `rfkill`), Windows (`netsh wlan show interfaces` + Bluetooth PnP), and macOS (`SPAirPortDataType` + `SPBluetoothDataType`), wiring `NET_WIFI_WEAK_SIGNAL` (`<= -80 dBm`) and `NET_BLUETOOTH_FAULT` into `verdict.rs` and `DeepDiveView.svelte`.
- **B5. Bounded 3-Pass RAM Integrity Sweep:** Added `start_ram_sweep`, `get_ram_sweep_status`, and `stop_ram_sweep` Tauri commands (64–256 MiB alternating `0xAA55`, walking-ones, and SplitMix64 passes), `RamSweepTester.svelte` inside `MeetupTestsView.svelte`, and the `RAM_SWEEP_ERRORS` critical verdict rule.

### Added (2026-12-13 — Phase 11 / Track A: Meetup & Buyer Trust)
- **A1. Side-by-Side Laptop Comparison (`Compare` View, shortcut `4`):** Implemented `crates/core/src/compare.rs`, Tauri `compare_with_fixture` & `compare_with_json`, and `CompareView.svelte` to compare the active machine against any sample fixture or uploaded `.json` snapshot across condition score, battery, memory, storage, CPU, GPU, display EDID, and ownership locks.
- **A2. Tamper-Evident SHA-256 Verification Fingerprint:** Implemented deterministic `crates/core/src/fingerprint.rs` (`GAN-XXXX-XXXX-XXXX` receipt code), attached it automatically to every CLI & desktop `ScanResult` and JSON/HTML/Markdown/PNG export, added `goodasnew verify <report.json> [RECEIPT_CODE]`, and built the offline receipt verifier inside `CompareView.svelte` + click-to-copy receipt display in `VerdictInstrument.svelte`.
- **A3. Offline Negotiation & Repair-Cost Calculator:** Implemented `crates/core/src/negotiation.rs` and `NegotiationCard.svelte` inside Overview with multi-currency support (`USD`, `EUR`, `GBP`, `IDR`), editable repair deductions, walk-away blocking on hard ownership locks / dead dGPUs, and one-click **Copy buyer message**.
- **A4. Live 60-Second Battery Drain & USB-C PD Charger Check:** Added lightweight `HardwareProbe::probe_power()` (overridden on `LinuxProbe`), bounded 1 Hz sampler commands (`start_power_test`, `get_power_test_status`, `stop_power_test`), and `PowerDrainTester.svelte` inside `MeetupTestsView.svelte` with a smooth Bezier wattage curve and automatic persistence into `PhysicalChecklist.power_drain` and HTML/Markdown exports.

### Planned (2026-12-13 — Tracks A, B & C Expansion Roadmap)
- Authored `.agents/ROADMAP_V2.md` detailing Phases 11–13 (`v1.2.0` Track A: Meetup & Buyer Trust, `v1.3.0` Track B: Deeper Hardware & Scammer Traps, `v1.4.0` Track C: Flipper & Refurbisher Workflow).
- Updated `.agents/PHASES.md`, `.agents/AGENTS.md`, `.agents/PRD.md`, `.agents/DATA_SCHEMA.md`, and `.agents/SCORING.md` with checklists, backward-compatible schema extensions, and verdict scoring rules for all 12 planned features.

### Changed (2026-12-13 — Modern Apple HIG App Icon & Matching Emblem)
- Added a studio-lit Space Black anodized aluminum squircle app icon (`assets/app-icon.png`, transparent `1024x1024` RGBA) featuring a satin silver open ring and dimensional emerald checkmark, and regenerated all Tauri desktop icon assets (`icon.icns`, `icon.ico`, `icon.png`, `32x32.png`, `64x64.png`, `128x128.png`, `128x128@2x.png`).
- Updated `assets/emblem.svg`, `README.md`, `Sidebar.svelte`, and `listingCard.ts` to share the matching open-ring + emerald-checkmark squircle brand mark.

### Changed (2026-12-10 — DM Sans Typography & Zero Colored Dots)
- Swapped `@fontsource/ibm-plex-sans` and `@fontsource/ibm-plex-mono` for offline `@fontsource/dm-sans` (`400`/`500`/`600`) and `@fontsource/jetbrains-mono` (`400`/`500`), adding a `.tabular-nums` utility in `app.css` so UI figures render in clean tabular `DM Sans` while technical IDs/keycaps keep `JetBrains Mono`.
- Removed every colored `rounded-full` status dot and SVG/Canvas dot across `Sidebar.svelte`, `MachineSwitcher.svelte`, `VerdictInstrument.svelte`, `ConciseView.svelte`, `ThermalStressTester.svelte`, and `listingCard.ts`.
- Replaced forced-tactical gauge tick marks, track ruler lines, and labels (`Subsystem calibration`, `Bench`, `Lab sheet`) with clean minimal progress arcs/bars and plain typography across the desktop UI and PNG card.

---

## [1.1.0] - 2026-12-10

### Added (Packaging & Release Hygiene)
- Bumped workspace, desktop app, CLI, README download links, and package manager manifests (`packaging/{scoop,winget,homebrew,aur}`) to `1.1.0`.
- Filtered internal `linuxdeploy*` helper AppImages out of `.github/workflows/release.yml` artifact collection and added `polkit` as an optional dependency for in-app elevation in `packaging/aur/PKGBUILD`.

### Added (2026-12-10 — In-App OS-Native Elevated Scan)
- Added headless `--probe-json` and `--probe-json-out <path>` self-probe modes to `apps/desktop/src-tauri/src/{main,lib}.rs` so `goodasnew-desktop` executes elevated Tier-2 hardware probes on demand without leaving the GUI or invoking an external CLI.
- Implemented cross-platform OS-native privilege escalation in `run_elevated_scan`: `pkexec` (Polkit) on Linux (handling AppImage FUSE paths and cancel/agent errors), `osascript` administrator prompt (Touch ID / password) on macOS, and hidden PowerShell `Start-Process -Verb RunAs` (UAC) with RAII temp-file cleanup on Windows.
- Added `runElevatedScan` in `apps/desktop/src/lib/api.ts` and one-click **Run elevated scan** controls in `VerdictInstrument.svelte` and `DeepDiveView.svelte` (preserving physical meetup checklists and keeping CLI fallback commands collapsible).

### Changed (2026-12-10 — Studio Instrument & Tactile Delight Pass via `/unslop` + `/delight`)
- Upgraded surfaces to lit Studio Instrument depth in `app.css` (`#0b0b0d` rail, `#101012` canvas, `#151518` `.surface-lit` plates with specular top highlight, `.nav-active-pill` vertical neutral tone shift, and Light Lab Sheet warm paper equivalents) and added `@fontsource/ibm-plex-sans/latin-300.css` for split-tone display headers.
- Replaced the boxed sidebar and native `<select>` with a serene `240px` rail (`Sidebar.svelte`: Search trigger, `Inspect` nav, live color-coded `Subsystems` health rows) paired with a `56px` utility bar containing a custom `MachineSwitcher.svelte` popover.
- Removed CSS box-art battery/SODIMM toys in `ConciseView.svelte`, replacing them with 3 pure stat plates (`Battery health`, `Memory`, `Ownership`), a 5-axis calibrated `Subsystem calibration` track chart, a clean typographic drive & bay ledger, and open `Inspection notes`.
- Added `/delight` polish: `VerdictInstrument.svelte` animated score sweep & `ease-out-quart` count-up, `Toast.svelte` SVG stroke-drawn checkmark feedback, `ShortcutSheet.svelte` (`?`), opt-in Web Audio tactile cues (`sound.ts`, default muted), smooth quadratic Bezier thermal oscilloscope (`ThermalStressTester.svelte`), and keydown audio ticks in `KeyboardTester.svelte`.

### Changed (2026-12-09 — Hardware Bench UI Redesign via `/unslop`)
- Replaced the centered top-bar web layout (`TopBar.svelte`, `VerdictSeal.svelte`) with a full-viewport desktop Hardware Bench shell (`Sidebar.svelte` at `248px` with machine selector, `1`/`2`/`3` keycap nav, compact verdict indicator on secondary tabs, Privacy Shield, theme toggle, and Rescan control).
- Bundled offline Latin subsets of `@fontsource/ibm-plex-sans` and `@fontsource/ibm-plex-mono` in `apps/desktop/src/main.ts` and updated Tauri CSP (`font-src 'self' data:`) for zero external network calls (`goodasnew-desktop` standalone binary at `3.8M` / `3,982,848 bytes`).
- Built `VerdictInstrument.svelte` (Overview only) with a calibrated 24-tick radial condition dial, strict 1 primary (`Listing card`) + 1 secondary (`Export` popover) action row, and clean `14px`/`32px` typography.
- Rebuilt `ConciseView.svelte` into an open typographic findings ledger, a unified Battery & Ownership bench plate with a 10-cell physical battery pack schematic, notched PCB SODIMM memory stick diagrams, M.2 NVMe endurance bench, and a borderless ruled platform strip.
- Standardized spacing onto the 4px grid, icons to `16px` stroke `1.5`, plurals via `plural()` (eliminating `(s)` labels), GPU/SVG plots in `ThermalStressTester.svelte`, tactile keycaps in `KeyboardTester.svelte`, and the 24-tick dial inside `listingCard.ts` PNG exports.

---

## [1.0.0] - 2026-12-09

### Hardened & Added (Phase 10 — Hardening, Size Optimization & v1.0 Release)
- Replaced `<div role="application">` with a semantic `<button>` trackpad pad in `WebcamTrackpadTester.svelte`, eliminating the last 2 Svelte accessibility warnings (`svelte-check`: 0 errors, 0 warnings).
- Hardened worst-case rendering and overflow across `listingCard.ts` (truncating long OEM names cleanly against the zone header and guarding empty GPU/panel arrays) and `VerdictSeal.svelte` (`break-words` / `break-all`).
- Expanded Tauri CSP in `apps/desktop/src-tauri/tauri.conf.json` (`img-src 'self' data: blob:; media-src 'self' blob: mediastream:`) for production PNG/report downloads and live webcam previews.
- Added lightweight `HardwareProbe::probe_thermals` (overridden on `LinuxProbe` to avoid full PCI/DMI/NVMe scans during the 20s thermal check) and 100ms cancellation polling in `start_stress_burst`.
- Added `worst_case_sparse_and_long_fields_never_panic` edge test (`40` workspace unit tests total).
- Bumped workspace, desktop app, Tauri config, and all 6 fixtures from `0.1.0` to `1.0.0` (`goodasnew 1.0.0`).
- Measured stripped LTO release binaries on Linux x64: `goodasnew` CLI at `674 KB` (`690,176 bytes`, `< 4 MB` budget) and `goodasnew-desktop` at `3.6 MB` (`3,724,840 bytes`, `< 10 MB` budget).
- Fixed `.github/workflows/release.yml` (universal macOS CLI via `lipo -create`, workspace-root `target/` bundle search, portable desktop & CLI archives, `APPIMAGE_EXTRACT_AND_RUN=1`) and added `SHA256SUMS.txt`.
- Added package manager manifests under `packaging/` (`scoop/goodasnew.json`, `winget/mhdztr.GoodAsNew.yaml`, `homebrew/goodasnew.rb`, `aur/PKGBUILD`) and a public Downloads section in `README.md`.

---

## [0.1.0] - 2026-12-09

### Added (2026-12-09 — Phase 9 Interactive Meetup Tests & PNG Listing Card Export)
- Extended `crates/core/src/export/{markdown,html}.rs` to render `PhysicalChecklist` results and notes cleanly (with HTML escaping and unit tests).
- Added `update_physical_checklist`, `start_stress_burst`, `get_stress_status`, and `stop_stress_burst` Tauri commands in `apps/desktop/src-tauri/src/lib.rs` (bounded CPU stress threads + 1 Hz thermal/fan sampler).
- Built `listingCard.ts` (`1200x675` 16:9 canvas PNG renderer in dark/light themes) and `ListingCardModal.svelte` (preview, copy PNG, download PNG).
- Built interactive meetup test suite in `MeetupTestsView.svelte`: `DeadPixelModal.svelte` (fullscreen 7-pattern cycler), `KeyboardTester.svelte` (ANSI keymap + `< 35 ms` chatter detector), `AudioMicTester.svelte` (Web Audio L/R sweep + live mic meter), `WebcamTrackpadTester.svelte` (camera preview + trackpad click/scroll pad), `ThermalStressTester.svelte` (20s CPU burst + SVG thermal curve), and tap-to-save port/body checklist.
- Wired `Meetup tests` (`3`) tab into `TopBar.svelte` and `Listing card PNG` / `HTML` / `MD` / `JSON` exports into `VerdictSeal.svelte`.

### Added (2026-12-09 — Phases 7 & 8 Desktop Concise Meetup UI & Deep Dive Explorer)
- Expanded `apps/desktop/src-tauri/src/lib.rs` with `AppState` caching, embedded 6-fixture loader (`list_fixtures`, `load_fixture`), async `run_scan`, instant `set_redaction`, `export_text_report`, and `get_elevate_command`.
- Implemented Graphite Dark & Light Lab Sheet design tokens in `apps/desktop/src/app.css` following `.agents/DESIGN.md`, `unslop`, `apple-design`, and `emil-design-eng` (4px scale, `tabular-nums`, critically damped ease-out curve, `prefers-reduced-motion` support, zero gradients/glows/emoji).
- Built `TopBar.svelte`, `VerdictSeal.svelte`, `ConciseView.svelte` (asymmetric findings + battery/security + Memory & Storage Slot Map + platform strip), and `DeepDiveView.svelte` (subsystem rail, `/` instant search, row copy, `HARDWARE_GLOSSARY`, locked Tier-2 elevation disclosures).
- Added browser-preview fixture fallback in `apps/desktop/src/lib/api.ts` and `vite.config.ts` (`server.fs.allow`).
- Verified `svelte-check` (0 errors, 0 warnings), `vite build`, anti-slop grep, `cargo clippy --workspace --all-targets -- -D warnings`, and `37` workspace unit tests.

### Changed (2026-12-07 — README & Brand Polish)
- Added flat geometric vector emblem (`assets/emblem.svg`) aligned with `.agents/DESIGN.md`.
- Polished `README.md` with hero emblem, Shields.io CI/security/platform/offline badges, Verdict System overview, inspected hardware matrix, CLI examples, tech stack, and clean public-only repo structure (removed internal `.agents/` and roadmap/progress links), and documented the Public README rule in `.agents/AGENTS.md`.

### Added (2026-12-07 — Phases 5 & 6 Windows & macOS Hardware Probes)
- Moved `decode_nvme_smart_log` into shared `crates/core/src/parsers/nvme.rs` so Linux and Windows share one NVMe SMART LID `0x02` decoder.
- Implemented native Windows probes (`crates/probe-windows`): `GetSystemFirmwareTable('RSMB')` SMBIOS, `GlobalMemoryStatusEx`, `GetSystemPowerStatus`, `GetTokenInformation` elevation check, `IOCTL_STORAGE_QUERY_PROPERTY` NVMe SMART, and hidden `CREATE_NO_WINDOW` CIM/Registry snapshot (Battery WMI, PhysicalDisk reliability counters, GPU `ConfigManagerErrorCode` / Code 43, Registry EDID, MDM/Autopilot/Domain/Computrace/BitLocker/TPM/SecureBoot/License checks).
- Implemented native macOS probes (`crates/probe-macos`): `sysctl`/`sw_vers`/`scutil`, `ioreg` `AppleSmartBattery` (Apple Silicon & Intel + adapter wattage), batched `system_profiler -json` (Hardware + Activation Lock, Displays, GPUs, NVMe/SATA, Intel DIMMs, AirPort Wi-Fi), and `profiles`/`fdesetup` MDM/DEP/FileVault checks.
- Verified `36` workspace unit tests pass locally (`17` core, `7` probe-linux, `6` probe-macos, `3` probe-windows, `3` cli).

### Changed (2026-12-06 — Workspace Cleanup)
- Consolidated `.agent/` (rules and workflows) into `.agents/` and removed the duplicate `.agent/` directory.

### Added (2026-12-06 — Phases 3 & 4 CLI, Exporters & Native Linux Probes)
- Implemented offline Markdown (`export_markdown`) and self-contained HTML (`export_html`, zero external requests, print stylesheet, HTML-escaped) exporters in `crates/core/src/export/`.
- Expanded companion CLI (`goodasnew`) in `crates/cli/src/main.rs` with `--concise`, `--full`, `--json`, `--fixture`, `--export <html|md|json>`, `-o/--output`, `--no-redact`, and `--elevate-hint` (release binary `666 KB` / `680,992 bytes`).
- Implemented native Linux hardware probes in `crates/probe-linux` (`pci`, `dmi`, `power`, `storage`, `memory`, `cpu`, `gpu_display`, `network`, `security`), including peripheral battery filtering, `charge_full`×`voltage` mWh fallback, `pci.ids` lookup, DRM EDID panel parsing, `NVME_IOCTL_ADMIN_CMD` SMART log decoding, and Tier-1/Tier-2 locked metric reporting.
- Live-tested on host Linux laptop (`ASUS TUF Gaming F15 FX506HC`, RTX 3050 + Intel UHD, `N156HRA-EA1` 144Hz panel, TPM 2.0, dual NVMe); all 29 workspace unit tests pass.
- Fixed cross-platform clippy `dead_code` lints in `crates/probe-linux` on non-Linux targets and removed unused `chrono` dependency in `crates/core`.

### Added (2026-12-06 — Phases 1 & 2 Core Schema, Parsers, Fixtures & Verdict Engine)
- Implemented full canonical `SystemReport` structs and enums in `crates/core/src/schema.rs` aligned 1:1 with `.agents/DATA_SCHEMA.md`.
- Implemented zero-unsafe `parse_smbios_table` (SMBIOS Types 0, 1, 2, 9, 16, 17) and `parse_edid` (128-byte EDID validation, resolution, Hz, diagonal inches, bit depth, panel model ID) in `crates/core/src/parsers/`.
- Implemented `redact_report`, `mask_serial`, and `mask_mac` in `crates/core/src/privacy.rs`.
- Authored 6 anonymized laptop fixtures in `fixtures/` (`mint_thinkpad_t14.json`, `needs_heavy_work_xps.json`, `corporate_brick_autopilot.json`, `gaming_dead_dgpu_code43.json`, `macbook_m2_8gb_soldered.json`, `failing_ssd_budget_laptop.json`).
- Implemented the selective, judgmental Green/Yellow/Red Verdict Engine in `crates/core/src/verdict.rs` covering security locks, SMART endurance/errors, battery/adapter, RAM slot upgradeability, dead dGPU, thermals, 6-bit panel alerts, and compound multi-subsystem escalation.
- Updated `probe-linux`, `probe-windows`, and `probe-macos` stubs to populate the expanded `SystemReport` and verified all 17 workspace unit tests pass.
- Generated full desktop Tauri icon set (`32x32.png`, `64x64.png`, `128x128.png`, `128x128@2x.png`, `icon.ico`, `icon.icns`, `icon.png`) so Windows/macOS/Linux CI builds succeed.

### Changed (2026-12-06 — CI & Dependency Maintenance)
- Updated GitHub Actions (`actions/checkout@v7`, `actions/setup-node@v7`, `pnpm/action-setup@v6` with pnpm `12`, `actions/upload-artifact@v7`, `actions/download-artifact@v8`) to resolve CI `pnpm` v9/v12 workspace mismatch.
- Upgraded desktop dependencies (`lucide-svelte` `1.0.1`, `typescript` `6.0.3`, `@sveltejs/vite-plugin-svelte` `6.2.4`, `vite` `6.4.6`) and added `apps/desktop/src/vite-env.d.ts` for TypeScript 6 strict side-effect CSS imports.

### Added (2026-12-06 — Phase 0 Initialization)
- Created `GoodAsNew` project workspace in `/home/pinefeast/Projects/GoodAsNew`.
- Copied 46+ design, animation, and review skills from `Nakhoda` into `.agents/skills/`, `.agent/`, and `skills/`.
- Authored living project documentation in `.agents/`: `AGENTS.md`, `PRD.md`, `SCORING.md`, `ARCHITECTURE.md`, `DATA_SCHEMA.md`, `DESIGN.md`, `PRIVACY.md`, `PHASES.md` (10-phase roadmap), and `CHANGELOG.md`.
- Added mandatory AI entry pointers (`AGENTS.md`, `CLAUDE.md`, `.github/copilot-instructions.md`, `.agent/rules/always-read-agents.md`) enforcing `.agents/` read/write discipline on every iteration.
- Added full GitHub repository setup: MIT `LICENSE`, `README.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `.gitignore`, issue/PR templates, `dependabot.yml`, and CI/Release/Security GitHub Actions workflows.
- Scaffolded size-optimized Rust workspace (`crates/core`, `crates/probe-linux`, `crates/probe-windows`, `crates/probe-macos`, `crates/cli`) and Tauri v2 + Svelte 5 + Tailwind v4 desktop app (`apps/desktop`) following `.agents/DESIGN.md`.
- Verified Phase 0 baseline: `pnpm check`, `pnpm build`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (5 unit tests), and `goodasnew --version` all pass.
- Updated Git workflow policy so agents commit and push strictly as the local Git user (`mhdztr`) with zero AI attribution/co-author trailers, and published `mhdztr/GoodAsNew` on GitHub.
