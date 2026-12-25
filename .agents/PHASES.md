# PHASES.md — GoodAsNew Master Roadmap (Phases 0–10)

> **Rule:** Every iteration MUST check this file at start, work against the active phase, and update checkboxes + blockers + `.agents/CHANGELOG.md` before finishing.

**Active Phase:** `All Phases 0–14 Complete (Mic/Webcam AppImage Fix & Automated Meetup Suite Verified)`

---

## Phase 0 — Repository, Skills, Governance & Compiling Skeleton
**Goal:** Establish a rock-solid, MIT-licensed monorepo in `~/Projects/GoodAsNew` with all design/engineering skills, `.agents/` living documentation, GitHub CI/Release/Security automation, and a compiling Rust + CLI + Tauri v2 + Svelte 5 skeleton.

- [x] Create project directory & copy all 46+ skills + workflows from `Nakhoda` into `.agents/skills/`, `.agents/workflows/`, `skills/`
- [x] Write core `.agents/*.md` specs (`AGENTS.md`, `PRD.md`, `SCORING.md`, `ARCHITECTURE.md`, `DATA_SCHEMA.md`, `DESIGN.md`, `PRIVACY.md`, `PHASES.md`, `CHANGELOG.md`)
- [x] Create AI entry pointers (`AGENTS.md`, `CLAUDE.md`, `.github/copilot-instructions.md`, `.agents/rules/always-read-agents.md`)
- [x] Create GitHub governance & automation (`.github/workflows/{ci,release,security}.yml`, issue/PR templates, `dependabot.yml`, `LICENSE`, `README.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `.gitignore`)
- [x] Scaffold Cargo workspace (`crates/core`, `crates/probe-{linux,windows,macos}`, `crates/cli`, `apps/desktop/src-tauri`) with `< 10 MB` release tuning
- [x] Scaffold Tauri v2 + Svelte 5 + Tailwind v4 anti-slop shell (`apps/desktop`) with valid RGBA PNG icon
- [x] Initialize `git init -b main` and pass full verification gate (`pnpm check`, `pnpm build`, `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace`, `goodasnew --version`)

---

## Phase 1 — Canonical `SystemReport` Schema, Privacy Redactor & Hardware Fixtures
**Goal:** Flesh out the complete cross-platform data contract in `crates/core` and build deterministic real-world JSON fixtures so every downstream phase (scoring, CLI, UI) can be tested without physical machines.

- [x] Implement full `SystemReport` structs in `crates/core/src/schema.rs` matching `.agents/DATA_SCHEMA.md` 1:1 (Identity, Battery, Adapter, Storage/SMART, Memory/Slots, ExpansionSlots, CPU, Thermals, GPU, Display/EDID, Network, Security, PhysicalChecklist)
- [x] Implement shared SMBIOS binary table parser (`Type 0, 1, 2, 9, 16, 17`) in `crates/core`
- [x] Implement shared 128/256-byte EDID parser in `crates/core` (panel model ID, manufacturer, native resolution, Hz, physical inches, bit depth)
- [x] Implement `PrivacyRedactor` (`redact_report()`) masking serials, MACs, hostnames, and OS license keys
- [x] Author 6 anonymized JSON fixtures in `fixtures/`:
  1. `mint_thinkpad_t14.json` (Green — 95% battery, 1 free RAM slot, healthy Gen4 NVMe)
  2. `needs_heavy_work_xps.json` (Yellow — cooked 48% battery, 68% SSD wear, dirty thermals, socketed parts)
  3. `corporate_brick_autopilot.json` (Red — Intune/Autopilot MDM locked)
  4. `gaming_dead_dgpu_code43.json` (Red — disabled/Code-43 RTX GPU + throttled NVMe)
  5. `macbook_m2_8gb_soldered.json` (Yellow — 8GB soldered dead-end + 87% battery)
  6. `failing_ssd_budget_laptop.json` (Red — failing SSD with media errors, 6-bit budget panel, 52% battery, locked Tier-2 metric)
- [x] Add serialization round-trip & redaction unit tests for all 6 fixtures

---

## Phase 2 — Selective & Judgmental Verdict Engine (`crates/core`)
**Goal:** Turn raw hardware metrics into the candid, persuasive **Green / Yellow / Red** Verdict Banner and prioritized findings list defined in `.agents/SCORING.md`.

- [x] Implement rule engine covering Security/Locks, Storage SMART, Battery/Adapter, Memory & Slot Upgradeability, Thermals/Fans, GPU health, Display/EDID, and Connectivity
- [x] Implement fixability weighting (`CheapAndEasy` vs `ModerateRepair` vs `PermanentOrExpensive` vs `DealbreakerLock`)
- [x] Implement compound "Money Pit" escalation rule (`>= 3` multi-subsystem warnings)
- [x] Generate dynamic, persuasive Verdict headlines & leverage notes (e.g., `"Needs heavy work"`, `"Solid bones, needs love"`, `"Corporate brick"`, `"Actually Good As New"`)
- [x] Achieve 100% test coverage across all 6 fixtures + boundary edge cases (missing battery on desktop, locked Tier-2 SMART fields, 0% battery false positives)

---

## Phase 3 — Companion CLI (`crates/cli`) & Text/HTML/JSON Exporters
**Goal:** Ship a fast, scriptable terminal tool (`goodasnew`) for refurbishers and early Linux live testing before touching GUI polish.

- [x] Implement CLI flags: `--concise` (default), `--full`, `--json`, `--fixture <name>`, `--export <html|md|json>`, `--no-redact`, `--elevate-hint`
- [x] Build crisp ANSI-colored terminal Verdict + Health Cards + Deep Dive tables (respecting `NO_COLOR`)
- [x] Implement self-contained offline HTML & Markdown report exporters in `crates/core/src/export/`
- [x] Verify CLI release binary stays `< 4 MB` (`666 KB` / `680,992 bytes` on Linux x64)

---

## Phase 4 — Deep Native Linux Hardware Probes (`crates/probe-linux`)
**Goal:** Achieve full, zero-external-dependency hardware inspection on Linux (live-tested on the host machine).

- [x] Identity & SMBIOS: `/sys/class/dmi/id/*` (Tier 1) + raw `/sys/firmware/dmi/tables/DMI` (Tier 2) fed to `core` SMBIOS parser
- [x] Battery & AC Adapter: `/sys/class/power_supply/BAT*` & `AC*` (energy & charge/voltage fallback, cycle_count, status, peripheral battery filtering)
- [x] Storage & SMART: `/sys/block/*`, PCIe link speed/width from sysfs, Tier-1 hwmon temps, direct `NVME_IOCTL_ADMIN_CMD` Smart Log (gracefully flagging Tier-2 elevation if `EACCES`; SATA `SG_IO` ATA pass-through deferred as optional follow-up)
- [x] Memory & Expansion Slots: `/proc/meminfo` (Tier 1) + SMBIOS Type 9/16/17 (Tier 2)
- [x] CPU & Thermals: `/proc/cpuinfo`, cpufreq clocks, `/sys/class/hwmon/*` temps + fan RPM
- [x] GPU & Display EDID: `/sys/class/drm/card*` PCIe vendor/device/driver + `/sys/class/drm/*/edid` parsed via `core`
- [x] Network & Security: physical `/sys/class/net/*` (`pci.ids` lookup, ignoring virtual bridges/veth), `/sys/class/tpm/tpm0`, `/sys/firmware/efi/efivars/SecureBoot-*`, LUKS `dm-*` check

---

## Phase 5 — Deep Native Windows Hardware Probes (`crates/probe-windows`)
**Goal:** Complete native Win32 probing (zero external `.exe` dependencies) compiled & tested via Windows CI.

- [x] SMBIOS via `GetSystemFirmwareTable(RSMB)` (works in Tier 1 without admin!) + `GlobalMemoryStatusEx` + `GetTokenInformation` elevation check
- [x] Battery & AC via `GetSystemPowerStatus` + WMI `BatteryStaticData` / `BatteryFullChargedCapacity` / `BatteryCycleCount`
- [x] Storage & SMART via `IOCTL_STORAGE_QUERY_PROPERTY` (`StorageDeviceProtocolSpecificProperty` / `StorageAdapterProtocolSpecificProperty` for NVMe SMART) + `Get-PhysicalDisk` / `Get-StorageReliabilityCounter` fallback
- [x] GPU & Dead dGPU Catch via `Win32_VideoController` + `Win32_PnPEntity` `ConfigManagerErrorCode` (detecting Code 43 / disabled discrete GPUs)
- [x] Display EDID via `HKLM\SYSTEM\CurrentControlSet\Enum\DISPLAY\*\*\Device Parameters\EDID` decoded with `core::parse_edid`
- [x] Ownership & Locks via Registry (`Enrollments`, Autopilot), Domain Join, Computrace (`rpcnet`), TPM, Secure Boot, BitLocker, and `SoftwareLicensingProduct` activation status

---

## Phase 6 — Deep Native macOS Hardware Probes (`crates/probe-macos`)
**Goal:** Complete native Apple Silicon & Intel probing via `sysctl`, `ioreg`, `system_profiler`, and system security CLIs compiled & tested via macOS CI.

- [x] Identity, CPU & Unified Memory via `sysctl` (`hw.model`, `machdep.cpu.*`, `hw.memsize`, `hw.l3cachesize`), `sw_vers`, and `scutil`
- [x] Battery & Adapter via `ioreg -r -c AppleSmartBattery` (Apple Silicon `AppleRawMaxCapacity` + Intel `MaxCapacity`, `CycleCount`, `Voltage`, `InstantAmperage`, `AdapterDetails` Watts)
- [x] Storage, Displays, GPUs & Wi-Fi via single batched `system_profiler -json` (`SPHardwareDataType`, `SPDisplaysDataType`, `SPNVMeDataType`, `SPSerialATADataType`, `SPMemoryDataType`, `SPAirPortDataType`; IOKit `IONVMeSMARTInterface` percentage-used remains optional follow-up beyond `smart_status`)
- [x] Ownership & Locks via `profiles status -type enrollment` (MDM/DEP), `system_profiler` Activation Lock status, and `fdesetup status` (FileVault)

---

## Phase 7 — Desktop UI Foundation & "10-Second Meetup" Screen (`apps/desktop`)
**Goal:** Build the primary Concise Verdict Dashboard using `.agents/DESIGN.md` and `.agents/skills/{unslop,apple-design,emil-design-eng}`.

- [x] Implement Graphite Dark & Light Lab Sheet themes + 4px spacing + tabular mono design tokens (`app.css`)
- [x] Build Top **Verdict Inspection Seal** (`VerdictSeal.svelte`: Green / Yellow / Red banner with persuasive copy, score, copy summary, and MD/HTML export)
- [x] Build Chassis Identity Bar + **Privacy Shield** toggle (`TopBar.svelte`: instant redaction via `set_redaction` without re-probing)
- [x] Build asymmetric Concise Meetup Dashboard (`ConciseView.svelte`: Findings & leverage notes, Battery & power, Ownership & locks, Memory & slot map, Storage & expansion bays, Platform summary strip)
- [x] Build Fixture Switcher (Dev/Demo mode) embedding all 6 laptop scenarios in both Tauri backend and browser preview

---

## Phase 8 — Super Detailed Deep Dive, Search & Privilege Elevation UX
**Goal:** Give power users, flippers, and repair techs every raw detail with zero clutter in the Concise view.

- [x] Build Deep Dive tabbed inspector (`DeepDiveView.svelte`: Identity & BIOS, Battery, Storage & SMART, Memory & slots, CPU & thermals, GPU, Display EDID, Connectivity, Security, Locked metrics)
- [x] Add instant search/filter across all hardware attributes (`/` shortcut, `Esc` clears) + one-click row copy
- [x] Add plain-English click/expand glossary explanations on technical fields (`HARDWARE_GLOSSARY`: `Unsafe shutdowns`, `Code 43`, `EDID panel ID`, `Row of chips`, `MDM / Autopilot / DEP`, etc.)
- [x] Implement Tier-2 Elevation UX (transparent lock disclosures + collapsible OS-specific elevated rescan command with one-click copy)

---

## Phase 9 — Interactive Meetup Tests & Marketplace / Report Exports
**Goal:** Complete the in-person buyer/seller toolkit and shareable proof artifacts.

- [x] **Dead Pixel & Backlight Bleed Tester:** Fullscreen solid-color & 8-step grayscale cycler (`DeadPixelModal.svelte`, `ESC` / click / arrow navigation)
- [x] **Keyboard Tester:** Live visual ANSI keymap (`KeyboardTester.svelte`) highlighting pressed/tested keys + `< 35 ms` chatter detector
- [x] **Audio & Mic Check:** Web Audio L/R stereo tone sweep + rattle test + live microphone input meter (`AudioMicTester.svelte`)
- [x] **Webcam & Trackpad Check:** Live camera preview + pointer/click/scroll pad (`WebcamTrackpadTester.svelte`)
- [x] **20-Second Stress & Fan Check:** Bounded Rust CPU stress threads + 1 Hz thermal & fan curve SVG plot (`ThermalStressTester.svelte`, `start_stress_burst`)
- [x] **Physical Port & Body Checklist:** Tap-to-record physical condition saved into `SystemReport` and Markdown/HTML/JSON/PNG exports (`MeetupTestsView.svelte`, `update_physical_checklist`)
- [x] **Marketplace Listing Card (PNG) + Full HTML/MD/JSON Export:** Crisp `1200x675` redacted-by-default canvas PNG generator (`listingCard.ts`, `ListingCardModal.svelte`) + MD/HTML/JSON downloads (HTML print-to-PDF ready)

---

## Phase 10 — Hardening, Anti-Slop Audit, Size Optimization & v1.0 Release
**Goal:** Polish to flagship quality, crush binary size, and ship signed/checksummed cross-platform portable releases.

- [x] Run full design & UI audits using `.agents/skills/unslop`, `anti-ui-slop-reviewer`, `break-ui`, `review-animations`, and `ponytail-audit`
- [x] Audit & trim release binary size (`< 10 MB` Tauri portable, `< 4 MB` CLI — `3.6 MB` desktop / `674 KB` CLI on Linux x64)
- [x] Verify end-to-end GitHub Actions Release workflow producing Windows `.exe`, macOS `.dmg`, Linux `.AppImage` + `.tar.gz`, and `SHA256SUMS.txt`
- [x] Write package manager manifests (Scoop, Winget, Homebrew Cask/Tap, AUR `PKGBUILD`)
- [x] Tag `v1.0.0` release
- [x] Ship `v1.1.0` (Studio Instrument UI redesign, DM Sans typography, zero colored dots, in-app OS-native elevated scan via `pkexec`/Touch ID/UAC, verified `SHA256` packaging manifests, and Apple HIG app icon)

---

## Phase 11 — Track A: Meetup & Buyer Trust (`v1.2.0`)
**Goal:** Deliver tamper-evident proof, side-by-side laptop comparison, offline repair-cost negotiation math, and live battery/charger testing. Detailed spec: `.agents/ROADMAP_V2.md` (Track A).

- [x] **A1. Side-by-Side Laptop Comparison (`Compare` Mode):** Implement `crates/core/src/compare.rs`, Tauri `compare_with_fixture`/`compare_with_json`, and desktop `CompareView.svelte` (load `.json` or sample fixture to compare battery, SSD, RAM, EDID, locks, and score delta)
- [x] **A2. Tamper-Evident Verification Fingerprint:** Implement canonical SHA-256 receipt code (`GAN-XXXX-XXXX-XXXX`) in `crates/core/src/fingerprint.rs`, print on PNG listing card / HTML / Markdown exports, and add `goodasnew verify` + in-app verifier
- [x] **A3. Offline Negotiation & Repair-Cost Calculator:** Implement `crates/core/src/negotiation.rs` mapping active findings to user-editable repair deductions + suggested counter-offer and copyable buyer message (blocks negotiation on hard dealbreakers)
- [x] **A4. Live 60s Battery Drain & USB-C PD Charger Test:** Add `HardwareProbe::probe_power()`, bounded 1 Hz power/voltage/wattage sampler commands, and `PowerDrainTester.svelte` catching voltage sag and fake/under-wattage chargers

---

## Phase 12 — Track B: Deeper Hardware & Scammer Traps (`v1.3.0`)
**Goal:** Eliminate remaining hardware blind spots across Linux, macOS, and Windows without adding external binaries. Detailed spec: `.agents/ROADMAP_V2.md` (Track B).

- [x] **B1. Native Linux SATA SMART (`SG_IO`) & Shared ATA SMART Parser:** Added zero-unsafe `crates/core/src/parsers/ata_smart.rs` (`Reallocated_Sector_Ct`, `Power_On_Hours`, `SSD_Life_Left`, `Temperature`, `Current_Pending_Sector`, `Offline_Uncorrectable`, `Total_LBAs_Written`) and native Linux `SG_IO` (`0x2285`) SAT ATA PASS-THROUGH(16) `SMART READ DATA` in `crates/probe-linux/src/storage.rs`
- [x] **B2. Display Refresh/Motion & Touchscreen Digitizer Tester:** Added `DisplayMotionModal.svelte` (measured rAF Hz + frame jitter + dual-speed motion tracks) and `TouchscreenModal.svelte` (12×8 Pointer Events drag-grid dead-zone detector)
- [x] **B3. BIOS Supervisor Password & Firmware Lock Check:** Probed Linux `/sys/class/firmware-attributes/*/authentication/*/is_enabled` (`think-lmi`/`dell-wmi-sysman`/`hp-bioscfg`), Windows OEM WMI (`Lenovo_BiosPasswordSettings`, `DCIM_BIOSPassword`), and macOS `firmwarepasswd -check`; promoted `SEC_BIOS_PASSWORD` to `Critical` + `DealbreakerLock` in `verdict.rs`
- [x] **B4. Wi-Fi Signal Strength (RSSI) & Bluetooth Radio Sanity Check:** Read RSSI dBm + link speed and Bluetooth controller health across Linux (`/proc/net/wireless`, `/sys/class/bluetooth` + `rfkill`), Windows (`netsh wlan show interfaces`, Bluetooth PnP), and macOS (`SPAirPortDataType`, `SPBluetoothDataType`); wired `NET_WIFI_WEAK_SIGNAL` and `NET_BLUETOOTH_FAULT` into `verdict.rs`
- [x] **B5. Lightweight RAM Integrity Sweep:** Implemented bounded (`32–256 MiB`) 3-pass pattern/walking-ones/SplitMix64 memory sweep in `apps/desktop/src-tauri` (`start_ram_sweep`/`get_ram_sweep_status`/`stop_ram_sweep`) + `RamSweepTester.svelte` + `RAM_SWEEP_ERRORS` verdict rule

---

## Phase 13 — Track C: Flipper, Refurbisher & Power-User Workflow (`v1.4.0`)
**Goal:** Streamline multi-laptop testing, before/after refurbishment proof, and single-USB cross-OS portability. Detailed spec: `.agents/ROADMAP_V2.md` (Track C).

- [x] **C1. Opt-In Local Inspection History & Batch CSV Export:** Implemented `crates/core/src/export/csv.rs` (`export_inventory_csv`), opt-in `save_to_history`/`list_history`/`compare_with_history`/`delete_history_entry`/`export_history_csv` Tauri commands, CLI `--save-log <DIR>` + `export-csv <DIR>`, and the Saved inspection log panel in `CompareView.svelte`
- [x] **C2. CLI Diff & Refurbishment Proof (`goodasnew diff`):** Added `export_comparison_markdown`/`export_comparison_html` in `crates/core` and `goodasnew diff <before.json> <after.json> [--export md|html|json] [-o proof.html]` in `crates/cli`
- [x] **C3. Multi-OS USB Portable Kit (`GoodAsNew-USB-Kit.zip`):** Added `Assemble Multi-OS USB Portable Kit` step in `.github/workflows/release.yml` bundling Windows, macOS, and Linux binaries + `reports/` + `START_HERE.txt` into one checksummed release zip

---

## Phase 14 — Linux AppImage Media Fix & Automated Meetup Test Suite
**Goal:** Eliminate Linux AppImage `Invalid constraint` failures on microphone and webcam tests, automate manual meetup checks, and add lightweight offline hardware verification tests.

- [x] **Mic & Webcam Linux AppImage Fix:** Enabled WebKitGTK `set_enable_media_stream`/`UserMediaPermissionRequest` in `apps/desktop/src-tauri/src/lib.rs`, added progressive `getUserMedia` fallbacks, and implemented zero-crate native Linux audio (`pw-record --raw`/`parec`/`arecord` with sanitized `LD_LIBRARY_PATH`) and pure-Rust V4L2 (`/dev/video*` `MJPEG`/`YUYV→BMP`) backends in `apps/desktop/src-tauri/src/meetup_hw.rs`
- [x] **Automate Existing Meetup Tests:** Added 3.5s Goertzel acoustic speaker-to-mic loopback (`AudioMicTester.svelte`), automated non-black webcam liveness & trackpad milestone tracking (`WebcamTrackpadTester.svelte`), auto-scored persisted `ThermalStressResult` (`ThermalStressTester.svelte`), inline EDID refresh comparison (`MeetupTestsView.svelte`), auto-flagged chatter/stuck keys (`KeyboardTester.svelte`), and auto-assessed `PowerDrainTester.svelte`
- [x] **New Lightweight Meetup Tests & Suite Runner:** Added `StorageBenchTester.svelte` (32 MiB seq/4K/stall bench), `GpuSanityTester.svelte` (3s WebGL2 hardware/artifact check), `PortHotplugTester.svelte` (live USB link-speed/display/SD/AC hot-plug watcher), `WirelessLiveTester.svelte` (100% offline Wi-Fi RSSI/AP/Bluetooth check), and the one-click **Automated meetup suite** bar in `MeetupTestsView.svelte`
- [x] **Schema, Verdict & Exports:** Extended `PhysicalChecklist` in `.agents/DATA_SCHEMA.md` & `crates/core/src/schema.rs`, added automated failure rules in `crates/core/src/verdict.rs`, and surfaced results in Markdown/HTML/PNG exports
