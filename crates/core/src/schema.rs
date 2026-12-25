use serde::{Deserialize, Serialize};

/// Privilege level used during hardware collection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrivilegeTier {
    Standard,
    Elevated,
}

/// Top-level inspection verdict color zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerdictZone {
    Green,
    Yellow,
    Red,
}

/// Severity of an individual inspection finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingSeverity {
    Positive,
    Info,
    Warning,
    Critical,
}

/// Repairability and cost context for a finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fixability {
    NotApplicable,
    CheapAndEasy,
    ModerateRepair,
    PermanentOrExpensive,
    DealbreakerLock,
}

/// A hardware metric that could not be collected at the current privilege tier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LockedMetric {
    pub field_path: String,
    pub reason: String,
    pub requires_elevation: bool,
}

/// Metadata describing how a `SystemReport` was collected.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProbeMeta {
    pub os_name: String,
    pub os_version: String,
    pub architecture: String,
    pub privilege_tier: PrivilegeTier,
    pub scan_duration_ms: u64,
    #[serde(default)]
    pub locked_metrics: Vec<LockedMetric>,
    pub redacted: bool,
}

/// Chassis and firmware identity block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct IdentityInfo {
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub sku: Option<String>,
    pub board_name: Option<String>,
    pub serial_number: Option<String>,
    pub bios_vendor: Option<String>,
    pub bios_version: Option<String>,
    pub bios_date: Option<String>,
    #[serde(default)]
    pub hostname: Option<String>,
}

/// Primary battery health and electrical telemetry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct BatteryInfo {
    pub present: bool,
    pub manufacturer: Option<String>,
    pub chemistry: Option<String>,
    pub manufacture_date: Option<String>,
    pub design_capacity_mwh: Option<u32>,
    pub full_charge_capacity_mwh: Option<u32>,
    pub health_percent: Option<f32>,
    pub cycle_count: Option<u32>,
    pub charge_percent: Option<f32>,
    #[serde(default = "default_unknown_status")]
    pub status: String,
    pub voltage_mv: Option<u32>,
    pub power_draw_mw: Option<i32>,
    #[serde(default)]
    pub is_replaceable: Option<bool>,
}

fn default_unknown_status() -> String {
    "unknown".to_string()
}

/// External AC or USB-PD power adapter status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AdapterInfo {
    pub connected: bool,
    pub wattage_w: Option<u16>,
    pub expected_wattage_w: Option<u16>,
    pub usb_pd: Option<bool>,
}

/// Single raw SMART attribute entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawSmartAttr {
    pub id: u8,
    pub name: String,
    pub raw_value: u64,
    pub normalized: Option<u8>,
    pub threshold: Option<u8>,
}

/// Standardized NVMe/SATA/eMMC SMART health telemetry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct SmartHealth {
    pub passed: Option<bool>,
    pub remaining_life_percent: Option<u8>,
    pub percentage_used: Option<u8>,
    pub available_spare_percent: Option<u8>,
    pub power_on_hours: Option<u64>,
    pub power_cycles: Option<u64>,
    pub unsafe_shutdowns: Option<u64>,
    pub total_bytes_written: Option<u64>,
    pub temperature_c: Option<i16>,
    pub critical_warning_flags: Option<u8>,
    pub media_errors: Option<u64>,
    pub reallocated_sectors: Option<u64>,
    pub pending_sectors: Option<u64>,
    #[serde(default)]
    pub raw_attributes: Vec<RawSmartAttr>,
}

/// Physical internal storage drive and link metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageDrive {
    pub device_id: String,
    pub model: String,
    pub serial_number: Option<String>,
    pub firmware: Option<String>,
    pub capacity_bytes: u64,
    pub protocol: String,
    pub is_removable: Option<bool>,
    #[serde(default)]
    pub is_soldered: Option<bool>,
    pub pcie_gen: Option<u8>,
    pub pcie_lanes_current: Option<u8>,
    pub pcie_lanes_max: Option<u8>,
    pub smart: Option<SmartHealth>,
}

/// Individual physical or soldered memory slot entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemorySlot {
    pub locator: String,
    pub populated: bool,
    pub capacity_bytes: Option<u64>,
    pub speed_mts: Option<u32>,
    pub memory_type: Option<String>,
    pub form_factor: Option<String>,
    pub manufacturer: Option<String>,
    pub part_number: Option<String>,
}

/// Aggregate memory configuration and upgradeability map.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct MemoryInfo {
    pub total_bytes: u64,
    pub usable_bytes: Option<u64>,
    pub speed_mts: Option<u32>,
    pub memory_type: Option<String>,
    pub channel_mode: Option<String>,
    pub total_slots: Option<u8>,
    pub occupied_slots: Option<u8>,
    pub free_slots: Option<u8>,
    pub is_soldered_only: Option<bool>,
    pub max_capacity_bytes: Option<u64>,
    #[serde(default)]
    pub slots: Vec<MemorySlot>,
}

/// Internal expansion slot (M.2 NVMe, SATA bay, PCIe, SODIMM).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpansionSlot {
    pub name: String,
    pub slot_type: String,
    pub available: bool,
    pub detail: Option<String>,
}

/// Processor identity, topology, clocks, and virtualization support.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct CpuInfo {
    pub model: Option<String>,
    pub vendor: Option<String>,
    pub architecture: Option<String>,
    pub physical_cores: Option<u16>,
    pub logical_threads: Option<u16>,
    pub base_clock_mhz: Option<u32>,
    pub boost_clock_mhz: Option<u32>,
    pub l3_cache_kb: Option<u32>,
    pub virtualization_supported: Option<bool>,
}

/// Fan tachometer sensor reading.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FanReading {
    pub label: String,
    pub rpm: u32,
}

/// Thermal sensors and throttling flags snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ThermalSnapshot {
    pub cpu_temp_c: Option<f32>,
    pub gpu_temp_c: Option<f32>,
    #[serde(default)]
    pub fans: Vec<FanReading>,
    pub thermal_throttling: Option<bool>,
    pub power_throttling: Option<bool>,
}

/// Integrated or discrete graphics adapter status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GpuInfo {
    pub name: String,
    pub vendor: Option<String>,
    pub kind: String,
    pub vram_bytes: Option<u64>,
    pub driver_version: Option<String>,
    pub pcie_link: Option<String>,
    pub healthy: bool,
    pub error_code: Option<u32>,
    pub error_message: Option<String>,
}

/// Connected display panel metadata and EDID properties.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DisplayInfo {
    pub name: String,
    pub panel_model_id: Option<String>,
    pub manufacturer_code: Option<String>,
    pub resolution_px: Option<(u32, u32)>,
    pub refresh_hz: Option<f32>,
    pub diagonal_inches: Option<f32>,
    pub bit_depth: Option<u8>,
    pub hdr_supported: Option<bool>,
    pub is_internal: bool,
}

/// Wireless, Bluetooth, and Ethernet hardware summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct NetworkInfo {
    pub wifi_adapter: Option<String>,
    pub wifi_standard: Option<String>,
    pub wifi_socketed: Option<bool>,
    pub bluetooth_version: Option<String>,
    pub ethernet_adapter: Option<String>,
    #[serde(default)]
    pub mac_addresses: Vec<String>,
    #[serde(default)]
    pub wifi_rssi_dbm: Option<i32>,
    #[serde(default)]
    pub wifi_link_speed_mbps: Option<u32>,
    #[serde(default)]
    pub bluetooth_healthy: Option<bool>,
}

/// Ownership, MDM/corporate enrollment, lock, and firmware security flags.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct SecurityInfo {
    pub secure_boot: Option<bool>,
    pub tpm_present: Option<bool>,
    pub tpm_version: Option<String>,
    pub disk_encryption_enabled: Option<bool>,
    pub mdm_enrolled: Option<bool>,
    pub autopilot_or_dep: Option<bool>,
    pub activation_lock: Option<bool>,
    pub computrace_active: Option<bool>,
    pub bios_password_set: Option<bool>,
    #[serde(default)]
    pub bios_lock_source: Option<String>,
    pub os_license_status: Option<String>,
}

/// Cryptographic tamper-evident verification fingerprint for a snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportFingerprint {
    pub algorithm: String,
    pub short_code: String,
    pub digest_hex: String,
    pub redacted_payload: bool,
}

/// Live 60-second battery drain and USB-C PD charger sanity test result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct PowerDrainResult {
    pub duration_secs: u16,
    pub start_charge_pct: Option<f32>,
    pub end_charge_pct: Option<f32>,
    pub min_voltage_mv: Option<u32>,
    pub max_draw_mw: Option<i32>,
    pub charger_negotiated_w: Option<u16>,
    pub charging_confirmed: Option<bool>,
}

/// Bounded 3-pass RAM integrity sweep result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct RamSweepResult {
    pub bytes_tested: u64,
    pub passes_completed: u8,
    pub bit_errors: u64,
    pub duration_ms: u64,
}

/// Persisted summary from the bounded CPU thermal & fan check.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ThermalStressResult {
    pub duration_secs: u8,
    pub start_temp_c: Option<f32>,
    pub peak_temp_c: Option<f32>,
    pub max_fan_rpm: Option<u32>,
    pub throttled: bool,
    pub passed: bool,
}

/// Bounded local storage sequential/random throughput & stall benchmark result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct StorageBenchResult {
    pub seq_read_mb_s: f32,
    pub seq_write_mb_s: f32,
    pub random_4k_avg_ms: f32,
    pub max_stall_ms: f32,
    pub bytes_tested: u64,
    pub passed: bool,
}

/// Automated WebGL2 GPU render & stability sanity check result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct GpuSanityResult {
    pub renderer: String,
    pub avg_fps: f32,
    pub software_fallback: bool,
    pub context_lost: bool,
    pub gl_errors: u32,
    pub passed: bool,
}

/// Automated speaker-to-microphone acoustic loopback verification result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AudioLoopbackResult {
    pub backend: String,
    pub noise_floor_pct: u8,
    pub left_detected: bool,
    pub right_detected: bool,
    pub bass_detected: bool,
    pub peak_mic_pct: u8,
    pub passed: bool,
}

/// Offline Wi-Fi antenna & Bluetooth controller live verification result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct WirelessCheckResult {
    pub wifi_rssi_dbm: Option<i32>,
    pub wifi_link_speed_mbps: Option<u32>,
    pub visible_networks: Option<u16>,
    pub bluetooth_healthy: Option<bool>,
    pub passed: bool,
}

/// Verified USB port hot-plug entry with negotiated link speed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct UsbPortCheck {
    pub label: String,
    pub speed_mbps: Option<u32>,
}

/// User-recorded results from interactive meetup hardware tests.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct PhysicalChecklist {
    pub dead_pixels_passed: Option<bool>,
    pub keyboard_passed: Option<bool>,
    pub audio_mic_passed: Option<bool>,
    pub webcam_passed: Option<bool>,
    #[serde(default)]
    pub ports_checked: Vec<String>,
    pub notes: Option<String>,
    #[serde(default)]
    pub power_drain: Option<PowerDrainResult>,
    #[serde(default)]
    pub touchscreen_passed: Option<bool>,
    #[serde(default)]
    pub display_measured_hz: Option<f32>,
    #[serde(default)]
    pub ram_sweep: Option<RamSweepResult>,
    #[serde(default)]
    pub thermal_stress: Option<ThermalStressResult>,
    #[serde(default)]
    pub storage_bench: Option<StorageBenchResult>,
    #[serde(default)]
    pub gpu_sanity: Option<GpuSanityResult>,
    #[serde(default)]
    pub audio_loopback: Option<AudioLoopbackResult>,
    #[serde(default)]
    pub wireless_check: Option<WirelessCheckResult>,
    #[serde(default)]
    pub usb_ports_verified: Vec<UsbPortCheck>,
}

/// Root hardware inspection payload matching `.agents/DATA_SCHEMA.md`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SystemReport {
    pub schema_version: String,
    pub collected_at: String,
    pub probe_meta: ProbeMeta,
    pub identity: IdentityInfo,
    #[serde(default)]
    pub battery: Option<BatteryInfo>,
    #[serde(default)]
    pub adapter: Option<AdapterInfo>,
    #[serde(default)]
    pub storage: Vec<StorageDrive>,
    #[serde(default)]
    pub memory: MemoryInfo,
    #[serde(default)]
    pub expansion_slots: Vec<ExpansionSlot>,
    #[serde(default)]
    pub cpu: CpuInfo,
    #[serde(default)]
    pub thermals: ThermalSnapshot,
    #[serde(default)]
    pub gpus: Vec<GpuInfo>,
    #[serde(default)]
    pub displays: Vec<DisplayInfo>,
    #[serde(default)]
    pub network: NetworkInfo,
    #[serde(default)]
    pub security: SecurityInfo,
    #[serde(default)]
    pub physical_checklist: Option<PhysicalChecklist>,
    #[serde(default)]
    pub fingerprint: Option<ReportFingerprint>,
}

/// Single evaluated rule output from the Verdict Engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub id: String,
    pub category: String,
    pub severity: FindingSeverity,
    pub fixability: Fixability,
    pub title: String,
    pub detail: String,
    pub leverage_note: Option<String>,
}

/// Top-level selective and persuasive inspection verdict.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verdict {
    pub zone: VerdictZone,
    pub headline: String,
    pub summary: String,
    pub score: u8,
    pub findings: Vec<Finding>,
}

/// Editable repair-cost line item for offline price negotiation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RepairLineItem {
    pub finding_id: String,
    pub label: String,
    pub estimated_cost: f64,
    pub enabled: bool,
}

/// Computed negotiation estimate from active hardware findings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NegotiationEstimate {
    pub asking_price: f64,
    pub currency: String,
    pub walk_away: bool,
    pub walk_away_reason: Option<String>,
    pub line_items: Vec<RepairLineItem>,
    pub total_deduction: f64,
    pub suggested_offer: Option<f64>,
}

/// Winner designation for a single side-by-side comparison row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComparisonWinner {
    Left,
    Right,
    Tie,
    Info,
}

/// Single subsystem comparison row between two laptops.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComparisonRow {
    pub subsystem: String,
    pub metric: String,
    pub left_val: String,
    pub right_val: String,
    pub winner: ComparisonWinner,
}

/// Side-by-side comparison summary of two `SystemReport` snapshots.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportComparison {
    pub left_title: String,
    pub right_title: String,
    pub left_zone: VerdictZone,
    pub right_zone: VerdictZone,
    pub left_score: u8,
    pub right_score: u8,
    pub score_delta: i16,
    pub rows: Vec<ComparisonRow>,
}
