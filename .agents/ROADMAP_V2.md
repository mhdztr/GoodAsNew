# ROADMAP_V2.md — GoodAsNew Expansion Plan (Tracks A, B & C)

> **Status:** Planned (`v1.2.0` -> `v1.4.0` / Phases 11–13)
> **Core Constraint:** Every feature below MUST preserve GoodAsNew's non-negotiable guarantees: **100% offline, zero telemetry, zero admin wall on startup, portable-first, `< 6 MB` desktop binary budget (`< 10 MB` hard cap), and zero AI-slop UI.**

---

## Track A — Meetup & Buyer Trust (`Phase 11` / `v1.2.0`)

Goal: Give buyers and sellers ironclad proof, side-by-side decision clarity, and real-time negotiation math during an in-person meetup.

### A1. Side-by-Side Laptop Comparison (`Compare` Mode)
- **User Story:** A buyer inspecting Laptop B wants to compare it directly against a `.json` snapshot saved earlier from Laptop A (or against any built-in sample fixture).
- **Architecture:**
  - `crates/core/src/compare.rs`: Pure `compare_reports(left: &SystemReport, right: &SystemReport) -> ReportComparison` computing per-subsystem deltas:
    - Verdict score delta (`+18 pts`, zone transition)
    - Battery health % delta, design/full Wh delta, cycle count delta
    - Storage total capacity, remaining SMART life %, TBW, idle temp delta, open bays
    - Memory total GB, DDR generation/MT/s, soldered vs. open SODIMM slots
    - Display EDID resolution, refresh Hz, bit depth
    - Ownership & locks parity (flags immediately if one is MDM/Activation locked)
  - Desktop UI (`apps/desktop/src/lib/components/CompareView.svelte` + `Compare` nav entry or modal):
    - Load `.json` snapshot via native file picker or drag-and-drop (validates `SystemReport` JSON cleanly; shows clear error on malformed files).
    - Clean two-column tabular comparison ledger with subtle green/yellow/red text delta highlights (no colored dots, no cluttered mini-charts).
  - Tauri command: `compare_with_snapshot(json_content: String, redact: bool)` returning `ReportComparison`.

### A2. Signed Tamper-Evident Receipt & Verification Fingerprint
- **User Story:** A marketplace buyer sees a GoodAsNew Listing Card PNG posted by a seller and wants to confirm the PNG was not Photoshopped relative to the attached `.json` dossier.
- **Architecture:**
  - `crates/core/src/fingerprint.rs`: Canonical JSON serialization of raw hardware fields (excluding transient UI notes) hashed with `SHA-256` (zero heavy crypto crate needed — `sha2` is already in the workspace dependency tree via Tauri, or add minimal `sha2` to `crates/core`).
  - Produces a short human-readable receipt code (`GAN-7F3A-9C21-4E8B`) plus full 64-char hex digest stored in `ReportFingerprint`.
  - **Verification flow:**
    - Printed cleanly in the footer of **Listing Card PNG** (`listingCard.ts`), offline **HTML** (`html.rs`), and **Markdown** (`markdown.rs`).
    - In-app & CLI verifier (`goodasnew verify report.json <GAN-XXXX-...>` and a `"Verify report"` button in the desktop app): recomputes the canonical SHA-256 hash and states clearly **Verified match** or **Modified / mismatch**.
  - **Privacy note:** Fingerprint is computed over the *exported* report payload (redacted when Privacy Shield is ON) so verifying a redacted JSON never leaks hidden serials.

### A3. Offline Negotiation & Repair-Cost Calculator
- **User Story:** A buyer enters the seller's asking price (e.g., `\$450`) and wants an instant, grounded counter-offer backed by actual detected faults.
- **Architecture:**
  - `crates/core/src/negotiation.rs`: Maps active `Finding` IDs + `Fixability` to editable default repair line items:
    - `BATTERY_WEAR_SEVERE` / `BATTERY_DEAD_OR_MISSING` -> Replacement battery pack (`\$45` default)
    - `BATTERY_WEAR_MODERATE` -> Aged battery wear allowance (`\$25` default)
    - `STORAGE_WEAR_HIGH` / `STORAGE_FAILING` -> 512 GB NVMe replacement (`\$35` default)
    - `THERMALS_HOT_IDLE` -> Fan clean & thermal repaste (`\$20` default)
    - `MEMORY_SOLDERED_8GB` -> Non-upgradable 8 GB ceiling adjustment (`\$40` default)
    - `ADAPTER_UNDERPOWERED` -> OEM wattage charger replacement (`\$30` default)
    - Hard `DealbreakerLock` or `Dead dGPU` -> Explicitly displays **"Do not negotiate — walk away"** instead of suggesting a fake discount.
  - Desktop UI (`NegotiationDrawer` / expandable section inside Overview):
    - Currency selector (`USD`, `IDR`, `EUR`, `GBP`, or custom symbol), asking price input, editable per-item repair costs, instant calculated **Suggested offer** + one-click **Copy negotiation message** (polite, factual buyer message referencing exact telemetry).
  - 100% offline, zero pricing APIs, user controls every number.

### A4. Live 60-Second Battery Drain & USB-C PD Charger Sanity Test
- **User Story:** Catch batteries that report "85% health" but drop 12% in 2 minutes under light load, or sellers handing over a cheap 45W phone brick with a 100W laptop.
- **Architecture:**
  - Rust backend (`start_power_test` / `get_power_test_status` / `stop_power_test` in `apps/desktop/src-tauri/src/lib.rs`, backed by a lightweight `HardwareProbe::probe_power()` method):
    - Samples `power_draw_mw`, `voltage_mv`, `charge_percent`, `adapter.connected`, and `adapter.wattage_w` at 1 Hz for up to 60 seconds.
    - Detects:
      1. **Voltage sag / sudden drop:** `charge_percent` drops `>= 5%` within 60s under light load or voltage plunges abnormally.
      2. **Adapter handshake check:** Prompts user to plug in the charger mid-test; records negotiated wattage (`W`) vs. expected platform wattage (`expected_wattage_w`) and confirms battery switches from `discharging` to `charging`.
  - UI (`PowerDrainTester.svelte` inside `MeetupTestsView.svelte`): Clean smooth SVG power/voltage curve + live `W` / `V` / `Charger status` readout, saved into `PhysicalChecklist`.

---

## Track B — Deeper Hardware & Scammer Traps (`Phase 12` / `v1.3.0`)

Goal: Close the remaining hardware blind spots across Linux, macOS, and Windows that flippers and scammers exploit.

### B1. Native Linux SATA SMART (`SG_IO`) & macOS NVMe SMART (`IONVMeSMARTInterface`)
- **Linux SATA/AHCI (`crates/probe-linux/src/storage.rs`):**
  - Implement raw `SG_IO` (`0x2285`) ATA PASS-THROUGH (16) `SMART READ DATA` (`0xB0 / 0xD0`) ioctl directly in Rust (zero `smartctl` dependency!).
  - Parse standard 512-byte ATA SMART attribute table in shared `crates/core/src/parsers/ata_smart.rs` (unit-testable across all OSes):
    - Attr `5` (`Reallocated_Sector_Ct`), Attr `9` (`Power_On_Hours`), Attr `12` (`Power_Cycle_Count`), Attr `177`/`231`/`233` (`Wear_Leveling_Count` / `SSD_Life_Left` / `Media_Wearout_Indicator`), Attr `194` (`Temperature_Celsius`), Attr `197` (`Current_Pending_Sector`), Attr `198` (`Offline_Uncorrectable`), Attr `241` (`Total_LBAs_Written`).
  - Gracefully report `LockedMetric` on `EACCES` (unlocked via in-app `pkexec` elevation).
- **macOS NVMe SMART (`crates/probe-macos/src/storage_smart.rs`):**
  - Query Apple `IONVMeSMARTInterface` via IOKit FFI (`IOServiceMatching("IONVMeController")` -> `IOCreatePlugInInterfaceForService` -> `SMARTReadData`) to populate exact `remaining_life_percent`, `percentage_used`, `available_spare_percent`, `total_bytes_written`, `power_on_hours`, `unsafe_shutdowns`, and `media_errors` on Apple Silicon & Intel Macs (beyond `system_profiler`'s coarse `smart_status: Verified`).

### B2. Display Motion / Refresh Rate & Touchscreen Digitizer Tester
- **Refresh Rate & Motion Smoothness (`DisplayMotionModal.svelte`):**
  - Uses `requestAnimationFrame` timestamp cadence to measure real delivered frame rate (`Hz`) and frame-time jitter, paired with a smooth high-contrast moving bar pattern to verify genuine 120Hz/144Hz/240Hz panels and spot severe ghosting or broken VSync.
- **Touchscreen & Stylus Grid Tester (`TouchscreenModal.svelte`):**
  - Fullscreen responsive grid of cells (e.g., `12 x 8`) responding to Pointer Events (`pointerdown` + `pointermove` with `pointerType === 'touch' | 'pen'`).
  - Cells illuminate as the finger/stylus drags across them, instantly exposing dead horizontal/vertical digitizer bands on 2-in-1s (ThinkPad Yoga, Surface, XPS 2-in-1) and recording `touchscreen_passed` in `PhysicalChecklist`.

### B3. BIOS Supervisor Password & Firmware Lock Detection
- **Why it matters:** A laptop that boots cleanly into Windows/Linux can still have a locked BIOS supervisor password, preventing OS reinstalls, virtualization toggles, or secure boot changes.
- **Per-OS Implementation:**
  - **Linux (`crates/probe-linux/src/security.rs`):** Read Linux kernel firmware attributes interface `/sys/class/firmware-attributes/*/authentication/Admin/is_enabled` (supported natively by `think-lmi`, `dell-wmi-sysman`, and `hp-bioscfg` drivers in modern kernels!).
  - **Windows (`crates/probe-windows/src/cim_parser.rs`):** Query vendor WMI classes where present (`root\wmi` `Lenovo_BiosPasswordSettings`, `root\dcim\sysman` Dell `DCIM_BIOSPassword`, `root\HP\InstrumentedBIOS` `HP_BIOSSetting` `Setup Password`).
  - **macOS (`crates/probe-macos/src/security.rs`):** Check Intel firmware password status (`firmwarepasswd -check` when elevated) and Apple Silicon Startup Security policy (`bputil` / `system_profiler` where readable).
  - Report `None` (`Unverified`) cleanly when OEM firmware does not expose the attribute — never guess.

### B4. Wi-Fi Signal Strength (RSSI) & Bluetooth Radio Sanity Check
- **Why it matters:** After a sloppy repair or repaste, technicians often forget to snap the tiny U.FL/IPEX Wi-Fi antenna wires back onto the M.2 card — Wi-Fi still "shows up" in Device Manager, but signal strength is `-82 dBm` two feet from the router!
- **Per-OS Implementation:**
  - **Linux:** Parse `/proc/net/wireless` (RSSI in dBm + link quality) and `/sys/class/bluetooth/hci0` (adapter presence + powered/rfkill state).
  - **Windows:** Read active WLAN signal % / RSSI via `netsh wlan show interfaces` (or Native Wi-Fi `WlanQueryInterface`) and Bluetooth adapter PnP status in the existing CIM snapshot.
  - **macOS:** Read `SPAirPortDataType` signal/noise (`spairport_signal_noise`) and `SPBluetoothDataType` controller state in the existing batched `system_profiler -json` call.
  - Populate `NetworkInfo.wifi_rssi_dbm`, `NetworkInfo.wifi_link_speed_mbps`, and `NetworkInfo.bluetooth_healthy`.

### B5. Lightweight 15-Second RAM Integrity Sweep
- **Why it matters:** Catches flaky/corrupted SODIMM sticks or bad motherboard memory channels before cash changes hands, without requiring a 2-hour bootable MemTest86 USB.
- **Architecture:**
  - Rust backend (`start_ram_sweep` / `get_ram_sweep_status` / `stop_ram_sweep` in `apps/desktop/src-tauri/src/lib.rs`):
    - Safely caps allocation to `min(512 MiB, 25% of available free RAM)` so the OS never OOMs or swaps.
    - Runs 3 fast deterministic passes over the buffer: **0xAA55 pattern**, **walking-ones bit flip**, and **PRNG address-seeded verification**.
    - Reports exact `bytes_tested`, `passes_completed`, `bit_errors`, and `duration_ms`. Any `bit_errors > 0` flags a critical hardware fault.
  - UI (`RamSweepTester.svelte` inside `MeetupTestsView.svelte`): Clean progress bar + live pass counter + verified/error result stored in `PhysicalChecklist`.

---

## Track C — Flipper, Refurbisher & Power-User Workflow (`Phase 13` / `v1.4.0`)

Goal: Make GoodAsNew the fastest daily tool for people who test, refurbish, and sell 5–50 laptops a week.

### C1. Opt-In Local Inspection History & Batch CSV Inventory Export
- **User Story:** A refurbisher tests 15 laptops in an afternoon and wants one clean spreadsheet for pricing and listing.
- **Architecture:**
  - Strictly **opt-in** (GoodAsNew writes zero files to disk unless the user explicitly clicks **"Save to log"** or passes `--save-log <dir>`).
  - Saves individual redacted or raw `.json` snapshots to a user-chosen local folder (default `./goodasnew-inspections/` next to portable binary or user-picked directory).
  - `crates/core/src/export/csv.rs`: Exports a folder of `.json` reports into a clean RFC-4180 CSV (`timestamp,model,serial,cpu,ram_gb,ram_slots,storage_gb,ssd_life_pct,battery_pct,battery_cycles,ownership_lock,verdict_zone,score,fingerprint`).
  - Desktop UI (`History` drawer/view): Browse saved inspections, click any entry to load or compare, and one-click **Export inventory CSV**.

### C2. CLI Diff & "Before / After Refurbishment" Proof (`goodasnew diff`)
- **User Story:** A seller buys a dirty laptop (`65°C` idle, `48%` battery, `8 GB` single-channel), repastes it, installs a new battery + second 8 GB stick, and wants a clean before/after proof card.
- **Architecture:**
  - Shared `crates/core/src/compare.rs` powers BOTH Desktop Compare Mode (A1) and CLI `goodasnew diff before.json after.json [--export md|html|json] [-o proof.html]`.
  - Highlights verified improvements (`Score 61 -> 96`, `Battery 48% -> 100%`, `Memory 8 GB -> 16 GB Dual-Channel`, `Idle temp 76°C -> 43°C`) in a clean side-by-side HTML/Markdown "Refurbishment Proof" sheet.

### C3. Multi-OS USB Portable Kit (`goodasnew-usb` Release Bundle)
- **User Story:** A buyer/flipper carries one FAT32/exFAT USB stick that works on *any* Windows, macOS, or Linux laptop they meet without downloading anything on the spot.
- **Architecture:**
  - Extend `.github/workflows/release.yml` with a lightweight `package-usb-kit` job (runs inside `publish-release` after downloading all 3 OS artifacts):
    - Builds `GoodAsNew-USB-Kit-vX.Y.Z.zip` containing:
      - `Windows/GoodAsNew.exe` + `Windows/goodasnew.exe`
      - `macOS/GoodAsNew.dmg` + `macOS/goodasnew`
      - `Linux/goodasnew-desktop` + `Linux/goodasnew`
      - `reports/` (empty folder for saving meetup dossiers)
      - `START_HERE.txt` (concise plain-text instructions for all 3 OSes)
    - Included in `SHA256SUMS.txt` automatically!
  - Keeps total zip ultra-compact (~12–14 MB for all 3 operating systems combined!).
