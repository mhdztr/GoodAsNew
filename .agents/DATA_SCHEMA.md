# DATA_SCHEMA.md — Canonical Data Schema

> **RULE:** Every crate (`core`, `probe-*`, `cli`, `desktop`) and fixture MUST use these exact struct and JSON field names (`snake_case`). Never invent ad-hoc field names; update this document first when extending the schema.

---

## 1. Root Payload: `SystemReport`

| Field | Type | Description |
| :--- | :--- | :--- |
| `schema_version` | `String` | Semver schema tag (e.g., `"0.1.0"`) |
| `collected_at` | `String` | ISO-8601 UTC timestamp |
| `probe_meta` | `ProbeMeta` | OS, privilege tier, scan duration, partial-read warnings |
| `identity` | `IdentityInfo` | Manufacturer, model, SKU, serial, BIOS/UEFI metadata |
| `battery` | `Option<BatteryInfo>` | Primary battery telemetry (`None` if absent/desktop) |
| `adapter` | `Option<AdapterInfo>` | AC adapter wattage & status |
| `storage` | `Vec<StorageDrive>` | All internal physical drives + SMART health |
| `memory` | `MemoryInfo` | RAM totals, speed, channel mode, slot breakdown |
| `expansion_slots` | `Vec<ExpansionSlot>` | M.2 / SATA / PCIe / SODIMM upgrade availability |
| `cpu` | `CpuInfo` | Processor identity, topology, clocks, virtualization |
| `thermals` | `ThermalSnapshot` | Sensor readings, fan RPMs, active throttle flags |
| `gpus` | `Vec<GpuInfo>` | Integrated & discrete GPUs + fault status |
| `displays` | `Vec<DisplayInfo>` | Connected panels + parsed EDID hardware IDs |
| `network` | `NetworkInfo` | Wi-Fi chipset, socketed vs soldered, BT, Ethernet |
| `security` | `SecurityInfo` | MDM, Autopilot/DEP, Activation Lock, BitLocker/FileVault, TPM, Secure Boot |
| `physical_checklist` | `Option<PhysicalChecklist>` | User-recorded meetup test results (optional) |

---

## 2. Sub-Structures (Phase 0 Baseline + Phase 1 Full Expansion)

### `ProbeMeta`
- `os_name`: `String` (`"linux" | "windows" | "macos"`)
- `os_version`: `String`
- `architecture`: `String` (`"x86_64" | "aarch64"`)
- `privilege_tier`: `PrivilegeTier` (`"standard" | "elevated"`)
- `scan_duration_ms`: `u64`
- `locked_metrics`: `Vec<LockedMetric>` (`field_path`, `reason`, `requires_elevation`)
- `redacted`: `bool`

### `IdentityInfo`
- `manufacturer`: `Option<String>`
- `model`: `Option<String>`
- `sku`: `Option<String>`
- `board_name`: `Option<String>`
- `serial_number`: `Option<String>` *(redacted when `redacted = true`)*
- `bios_vendor`: `Option<String>`
- `bios_version`: `Option<String>`
- `bios_date`: `Option<String>`
- `hostname`: `Option<String>` *(redacted when `redacted = true`)*

### `BatteryInfo` & `AdapterInfo`
- `BatteryInfo`:
  - `present`: `bool`
  - `manufacturer`: `Option<String>`
  - `chemistry`: `Option<String>`
  - `manufacture_date`: `Option<String>`
  - `design_capacity_mwh`: `Option<u32>`
  - `full_charge_capacity_mwh`: `Option<u32>`
  - `health_percent`: `Option<f32>`
  - `cycle_count`: `Option<u32>`
  - `charge_percent`: `Option<f32>`
  - `status`: `String` (`"charging" | "discharging" | "full" | "not_charging" | "unknown"`)
  - `voltage_mv`: `Option<u32>`
  - `power_draw_mw`: `Option<i32>`
  - `is_replaceable`: `Option<bool>`
- `AdapterInfo`:
  - `connected`: `bool`
  - `wattage_w`: `Option<u16>`
  - `expected_wattage_w`: `Option<u16>`
  - `usb_pd`: `Option<bool>`

### `StorageDrive`
- `device_id`: `String`
- `model`: `String`
- `serial_number`: `Option<String>` *(redacted when `redacted = true`)*
- `firmware`: `Option<String>`
- `capacity_bytes`: `u64`
- `protocol`: `String` (`"nvme" | "sata" | "emmc" | "ufs" | "unknown"`)
- `is_removable`: `Option<bool>`
- `is_soldered`: `Option<bool>`
- `pcie_gen`: `Option<u8>`
- `pcie_lanes_current`: `Option<u8>`
- `pcie_lanes_max`: `Option<u8>`
- `smart`: `Option<SmartHealth>`

### `SmartHealth`
- `passed`: `Option<bool>`
- `remaining_life_percent`: `Option<u8>`
- `percentage_used`: `Option<u8>`
- `available_spare_percent`: `Option<u8>`
- `power_on_hours`: `Option<u64>`
- `power_cycles`: `Option<u64>`
- `unsafe_shutdowns`: `Option<u64>`
- `total_bytes_written`: `Option<u64>`
- `temperature_c`: `Option<i16>`
- `critical_warning_flags`: `Option<u8>`
- `media_errors`: `Option<u64>`
- `reallocated_sectors`: `Option<u64>`
- `pending_sectors`: `Option<u64>`
- `raw_attributes`: `Vec<RawSmartAttr>`

### `MemoryInfo` & `MemorySlot`
- `MemoryInfo`:
  - `total_bytes`: `u64`
  - `usable_bytes`: `Option<u64>`
  - `speed_mts`: `Option<u32>`
  - `memory_type`: `Option<String>` (`"DDR4" | "DDR5" | "LPDDR5X" | ...`)
  - `channel_mode`: `Option<String>` (`"Single" | "Dual" | "Quad" | "Unified"`)
  - `total_slots`: `Option<u8>`
  - `occupied_slots`: `Option<u8>`
  - `free_slots`: `Option<u8>`
  - `is_soldered_only`: `Option<bool>`
  - `max_capacity_bytes`: `Option<u64>`
  - `slots`: `Vec<MemorySlot>`
- `MemorySlot`:
  - `locator`: `String`
  - `populated`: `bool`
  - `capacity_bytes`: `Option<u64>`
  - `speed_mts`: `Option<u32>`
  - `memory_type`: `Option<String>`
  - `form_factor`: `Option<String>` (`"SODIMM" | "Row of chips" | "Unknown"`)
  - `manufacturer`: `Option<String>`
  - `part_number`: `Option<String>`

### `CpuInfo` & `ThermalSnapshot`
- `CpuInfo`: `model`, `vendor`, `architecture`, `physical_cores`, `logical_threads`, `base_clock_mhz`, `boost_clock_mhz`, `l3_cache_kb`, `virtualization_supported`
- `ThermalSnapshot`: `cpu_temp_c`, `gpu_temp_c`, `fans: Vec<FanReading>`, `thermal_throttling`, `power_throttling`

### `GpuInfo`, `DisplayInfo`, `NetworkInfo`, `SecurityInfo`, `ExpansionSlot`, `PhysicalChecklist`
- `GpuInfo`: `name`, `vendor`, `kind` (`"integrated" | "discrete"`), `vram_bytes`, `driver_version`, `pcie_link`, `healthy`, `error_code`, `error_message`
- `DisplayInfo`: `name`, `panel_model_id`, `manufacturer_code`, `resolution_px`, `refresh_hz`, `diagonal_inches`, `bit_depth`, `hdr_supported`, `is_internal`
- `NetworkInfo`: `wifi_adapter`, `wifi_standard`, `wifi_socketed`, `bluetooth_version`, `ethernet_adapter`, `mac_addresses` *(redacted)*
- `SecurityInfo`: `secure_boot`, `tpm_present`, `tpm_version`, `disk_encryption_enabled`, `mdm_enrolled`, `autopilot_or_dep`, `activation_lock`, `computrace_active`, `bios_password_set`, `os_license_status`
- `ExpansionSlot`: `name`, `slot_type` (`"m2_nvme" | "sata_25" | "pcie" | "sodimm"`), `available`, `detail`
- `PhysicalChecklist`: `dead_pixels_passed`, `keyboard_passed`, `audio_mic_passed`, `webcam_passed`, `ports_checked`, `notes`

---

## 3. Verdict Output (`Verdict`)

| Field | Type | Description |
| :--- | :--- | :--- |
| `zone` | `VerdictZone` | `"green" | "yellow" | "red"` |
| `headline` | `String` | Candid title (e.g., `"Actually Good As New"`, `"Needs heavy work"`, `"Hard pass"`) |
| `summary` | `String` | Persuasive 1–2 sentence buyer/seller summary |
| `score` | `u8` | Internal 0–100 diagnostic index |
| `findings` | `Vec<Finding>` | Ordered list of dealbreakers, warnings, and strengths |

### `Finding`
- `id`: `String` (stable rule ID, e.g., `"BATTERY_WEAR_HIGH"`)
- `category`: `String` (`"battery" | "storage" | "memory" | "thermals" | "gpu" | "display" | "security" | "connectivity"`)
- `severity`: `FindingSeverity` (`"positive" | "info" | "warning" | "critical"`)
- `fixability`: `Fixability` (`"not_applicable" | "cheap_and_easy" | "moderate_repair" | "permanent_or_expensive" | "dealbreaker_lock"`)
- `title`: `String`
- `detail`: `String`
- `leverage_note`: `Option<String>` (actionable negotiation / repair note)

---

## 4. Planned Schema Extensions (`v1.2–v1.4` — Tracks A, B & C)

All additions below MUST be optional (`Option<T>` with `#[serde(default)]`) so existing `v1.0.0` / `v1.1.0` JSON snapshots and fixtures remain 100% backward-compatible.

### Track A Extensions (`v1.2.0`)
- **`ReportFingerprint`** (on `SystemReport.fingerprint: Option<ReportFingerprint>`):
  - `algorithm`: `String` (`"sha256"`)
  - `short_code`: `String` (e.g., `"GAN-7F3A-9C21-4E8B"`)
  - `digest_hex`: `String` (64-char lowercase hex)
  - `redacted_payload`: `bool`
- **`PowerDrainResult`** (on `PhysicalChecklist.power_drain: Option<PowerDrainResult>`):
  - `duration_secs`: `u16`
  - `start_charge_pct`: `Option<f32>`, `end_charge_pct`: `Option<f32>`
  - `min_voltage_mv`: `Option<u32>`, `max_draw_mw`: `Option<i32>`
  - `charger_negotiated_w`: `Option<u16>`, `charging_confirmed`: `Option<bool>`
- **`NegotiationEstimate`** (computed output, not stored in raw hardware probe):
  - `asking_price`: `f64`, `currency`: `String`
  - `line_items`: `Vec<RepairLineItem>` (`finding_id`, `label`, `estimated_cost`, `enabled`)
  - `suggested_offer`: `Option<f64>` (`None` when a hard `DealbreakerLock` blocks purchase)
- **`ReportComparison`** (computed by `crates/core/src/compare.rs`):
  - `left_title`, `right_title`, `score_delta: i16`, `rows: Vec<ComparisonRow>` (`subsystem`, `metric`, `left_val`, `right_val`, `winner: "left" | "right" | "tie" | "info"`)

### Track B Extensions (`v1.3.0`)
- **`NetworkInfo` additions:**
  - `wifi_rssi_dbm`: `Option<i32>`
  - `wifi_link_speed_mbps`: `Option<u32>`
  - `bluetooth_healthy`: `Option<bool>`
- **`SecurityInfo` additions:**
  - `bios_lock_source`: `Option<String>` (e.g., `"think-lmi"`, `"dell-wmi-sysman"`, `"hp-bioscfg"`, `"firmwarepasswd"`)
- **`PhysicalChecklist` additions:**
  - `touchscreen_passed`: `Option<bool>`
  - `display_measured_hz`: `Option<f32>`
  - `ram_sweep`: `Option<RamSweepResult>` (`bytes_tested: u64`, `passes_completed: u8`, `bit_errors: u64`, `duration_ms: u64`)

### Track C Extensions (`v1.4.0`)
- **`InventoryCsvRow`**: Flattened projection of `SystemReport` + `Verdict` + `ReportFingerprint` for RFC-4180 batch inventory CSV export.

### Automated Meetup Test Extensions (`v1.5.0`)
- **`PhysicalChecklist` additions** (all `Option<T>` / `#[serde(default)]` for backward compatibility):
  - `thermal_stress`: `Option<ThermalStressResult>` (`duration_secs`, `start_temp_c`, `peak_temp_c`, `max_fan_rpm`, `throttled`, `passed`)
  - `storage_bench`: `Option<StorageBenchResult>` (`seq_read_mb_s`, `seq_write_mb_s`, `random_4k_avg_ms`, `max_stall_ms`, `bytes_tested`, `passed`)
  - `gpu_sanity`: `Option<GpuSanityResult>` (`renderer`, `avg_fps`, `software_fallback`, `context_lost`, `gl_errors`, `passed`)
  - `audio_loopback`: `Option<AudioLoopbackResult>` (`backend`, `noise_floor_pct`, `left_detected`, `right_detected`, `bass_detected`, `peak_mic_pct`, `passed`)
  - `wireless_check`: `Option<WirelessCheckResult>` (`wifi_rssi_dbm`, `wifi_link_speed_mbps`, `visible_networks`, `bluetooth_healthy`, `passed`)
  - `usb_ports_verified`: `Vec<UsbPortCheck>` (`label`, `speed_mbps`)
