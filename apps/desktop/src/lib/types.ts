export type PrivilegeTier = "standard" | "elevated";
export type VerdictZone = "green" | "yellow" | "red";
export type FindingSeverity = "positive" | "info" | "warning" | "critical";
export type Fixability =
  | "not_applicable"
  | "cheap_and_easy"
  | "moderate_repair"
  | "permanent_or_expensive"
  | "dealbreaker_lock";

export interface LockedMetric {
  field_path: string;
  reason: string;
  requires_elevation: boolean;
}

export interface ProbeMeta {
  os_name: string;
  os_version: string;
  architecture: string;
  privilege_tier: PrivilegeTier;
  scan_duration_ms: number;
  locked_metrics: LockedMetric[];
  redacted: boolean;
}

export interface IdentityInfo {
  manufacturer: string | null;
  model: string | null;
  sku: string | null;
  board_name: string | null;
  serial_number: string | null;
  bios_vendor: string | null;
  bios_version: string | null;
  bios_date: string | null;
  hostname: string | null;
}

export interface BatteryInfo {
  present: boolean;
  manufacturer: string | null;
  chemistry: string | null;
  manufacture_date: string | null;
  design_capacity_mwh: number | null;
  full_charge_capacity_mwh: number | null;
  health_percent: number | null;
  cycle_count: number | null;
  charge_percent: number | null;
  status: string;
  voltage_mv: number | null;
  power_draw_mw: number | null;
  is_replaceable: boolean | null;
}

export interface AdapterInfo {
  connected: boolean;
  wattage_w: number | null;
  expected_wattage_w: number | null;
  usb_pd: boolean | null;
}

export interface RawSmartAttr {
  id: number;
  name: string;
  raw_value: number;
  normalized: number | null;
  threshold: number | null;
}

export interface SmartHealth {
  passed: boolean | null;
  remaining_life_percent: number | null;
  percentage_used: number | null;
  available_spare_percent: number | null;
  power_on_hours: number | null;
  power_cycles: number | null;
  unsafe_shutdowns: number | null;
  total_bytes_written: number | null;
  temperature_c: number | null;
  critical_warning_flags: number | null;
  media_errors: number | null;
  reallocated_sectors: number | null;
  pending_sectors: number | null;
  raw_attributes: RawSmartAttr[];
}

export interface StorageDrive {
  device_id: string;
  model: string;
  serial_number: string | null;
  firmware: string | null;
  capacity_bytes: number;
  protocol: string;
  is_removable: boolean | null;
  is_soldered: boolean | null;
  pcie_gen: number | null;
  pcie_lanes_current: number | null;
  pcie_lanes_max: number | null;
  smart: SmartHealth | null;
}

export interface MemorySlot {
  locator: string;
  populated: boolean;
  capacity_bytes: number | null;
  speed_mts: number | null;
  memory_type: string | null;
  form_factor: string | null;
  manufacturer: string | null;
  part_number: string | null;
}

export interface MemoryInfo {
  total_bytes: number;
  usable_bytes: number | null;
  speed_mts: number | null;
  memory_type: string | null;
  channel_mode: string | null;
  total_slots: number | null;
  occupied_slots: number | null;
  free_slots: number | null;
  is_soldered_only: boolean | null;
  max_capacity_bytes: number | null;
  slots: MemorySlot[];
}

export interface ExpansionSlot {
  name: string;
  slot_type: string;
  available: boolean;
  detail: string | null;
}

export interface CpuInfo {
  model: string | null;
  vendor: string | null;
  architecture: string | null;
  physical_cores: number | null;
  logical_threads: number | null;
  base_clock_mhz: number | null;
  boost_clock_mhz: number | null;
  l3_cache_kb: number | null;
  virtualization_supported: boolean | null;
}

export interface FanReading {
  label: string;
  rpm: number;
}

export interface ThermalSnapshot {
  cpu_temp_c: number | null;
  gpu_temp_c: number | null;
  fans: FanReading[];
  thermal_throttling: boolean | null;
  power_throttling: boolean | null;
}

export interface GpuInfo {
  name: string;
  vendor: string | null;
  kind: string;
  vram_bytes: number | null;
  driver_version: string | null;
  pcie_link: string | null;
  healthy: boolean;
  error_code: number | null;
  error_message: string | null;
}

export interface DisplayInfo {
  name: string;
  panel_model_id: string | null;
  manufacturer_code: string | null;
  resolution_px: [number, number] | null;
  refresh_hz: number | null;
  diagonal_inches: number | null;
  bit_depth: number | null;
  hdr_supported: boolean | null;
  is_internal: boolean;
}

export interface NetworkInfo {
  wifi_adapter: string | null;
  wifi_standard: string | null;
  wifi_socketed: boolean | null;
  bluetooth_version: string | null;
  ethernet_adapter: string | null;
  mac_addresses: string[];
  wifi_rssi_dbm?: number | null;
  wifi_link_speed_mbps?: number | null;
  bluetooth_healthy?: boolean | null;
}

export interface SecurityInfo {
  secure_boot: boolean | null;
  tpm_present: boolean | null;
  tpm_version: string | null;
  disk_encryption_enabled: boolean | null;
  mdm_enrolled: boolean | null;
  autopilot_or_dep: boolean | null;
  activation_lock: boolean | null;
  computrace_active: boolean | null;
  bios_password_set: boolean | null;
  bios_lock_source?: string | null;
  os_license_status: string | null;
}

export interface ReportFingerprint {
  algorithm: string;
  short_code: string;
  digest_hex: string;
  redacted_payload: boolean;
}

export interface PowerDrainResult {
  duration_secs: number;
  start_charge_pct: number | null;
  end_charge_pct: number | null;
  min_voltage_mv: number | null;
  max_draw_mw: number | null;
  charger_negotiated_w: number | null;
  charging_confirmed: boolean | null;
}

export interface RamSweepResult {
  bytes_tested: number;
  passes_completed: number;
  bit_errors: number;
  duration_ms: number;
}

export interface RamSweepStatus {
  running: boolean;
  pass: number;
  total_passes: number;
  progress_pct: number;
  bytes_tested: number;
  bit_errors: number;
  result: RamSweepResult | null;
}

export interface ThermalStressResult {
  duration_secs: number;
  start_temp_c: number | null;
  peak_temp_c: number | null;
  max_fan_rpm: number | null;
  throttled: boolean;
  passed: boolean;
}

export interface StorageBenchResult {
  seq_read_mb_s: number;
  seq_write_mb_s: number;
  random_4k_avg_ms: number;
  max_stall_ms: number;
  bytes_tested: number;
  passed: boolean;
}

export interface GpuSanityResult {
  renderer: string;
  avg_fps: number;
  software_fallback: boolean;
  context_lost: boolean;
  gl_errors: number;
  passed: boolean;
}

export interface AudioLoopbackResult {
  backend: string;
  noise_floor_pct: number;
  left_detected: boolean;
  right_detected: boolean;
  bass_detected: boolean;
  peak_mic_pct: number;
  passed: boolean;
}

export interface WirelessCheckResult {
  wifi_rssi_dbm: number | null;
  wifi_link_speed_mbps: number | null;
  visible_networks: number | null;
  bluetooth_healthy: boolean | null;
  passed: boolean;
}

export interface UsbPortCheck {
  label: string;
  speed_mbps: number | null;
}

export interface AudioHardwareInfo {
  cards: string[];
  native_backend: string | null;
}

export interface MicMeterStatus {
  running: boolean;
  backend: string;
  level_pct: number;
  peak_pct: number;
  tone_ratio: number;
  error: string | null;
}

export interface CameraDeviceInfo {
  path: string;
  name: string;
  driver: string;
}

export interface CameraFrameResponse {
  running: boolean;
  device_name: string | null;
  width: number;
  height: number;
  format: string;
  frame_seq: number;
  data_url: string | null;
  error: string | null;
}

export interface ConnectedUsbDevice {
  id: string;
  label: string;
  speed_mbps: number | null;
}

export interface PortsSnapshot {
  usb_devices: ConnectedUsbDevice[];
  external_displays: string[];
  ac_connected: boolean | null;
  audio_cards: string[];
  sd_cards_present: number;
}

export interface PhysicalChecklist {
  dead_pixels_passed: boolean | null;
  keyboard_passed: boolean | null;
  audio_mic_passed: boolean | null;
  webcam_passed: boolean | null;
  ports_checked: string[];
  notes: string | null;
  power_drain?: PowerDrainResult | null;
  touchscreen_passed?: boolean | null;
  display_measured_hz?: number | null;
  ram_sweep?: RamSweepResult | null;
  thermal_stress?: ThermalStressResult | null;
  storage_bench?: StorageBenchResult | null;
  gpu_sanity?: GpuSanityResult | null;
  audio_loopback?: AudioLoopbackResult | null;
  wireless_check?: WirelessCheckResult | null;
  usb_ports_verified?: UsbPortCheck[];
}

export interface SystemReport {
  schema_version: string;
  collected_at: string;
  probe_meta: ProbeMeta;
  identity: IdentityInfo;
  battery: BatteryInfo | null;
  adapter: AdapterInfo | null;
  storage: StorageDrive[];
  memory: MemoryInfo;
  expansion_slots: ExpansionSlot[];
  cpu: CpuInfo;
  thermals: ThermalSnapshot;
  gpus: GpuInfo[];
  displays: DisplayInfo[];
  network: NetworkInfo;
  security: SecurityInfo;
  physical_checklist: PhysicalChecklist | null;
  fingerprint?: ReportFingerprint | null;
}

export interface Finding {
  id: string;
  category: string;
  severity: FindingSeverity;
  fixability: Fixability;
  title: string;
  detail: string;
  leverage_note: string | null;
}

export interface Verdict {
  zone: VerdictZone;
  headline: string;
  summary: string;
  score: number;
  findings: Finding[];
}

export interface ScanResult {
  source: string;
  report: SystemReport;
  verdict: Verdict;
}

export interface FixtureMeta {
  id: string;
  label: string;
  hint: string;
}

export interface ThermalSample {
  sec: number;
  cpu_temp_c: number | null;
  max_fan_rpm: number | null;
  throttled?: boolean;
}

export interface StressStatus {
  running: boolean;
  elapsed_secs: number;
  duration_secs: number;
  samples: ThermalSample[];
  summary?: ThermalStressResult | null;
}

export interface PowerSample {
  sec: number;
  charge_percent: number | null;
  power_draw_mw: number | null;
  voltage_mv: number | null;
  is_charging: boolean | null;
  charger_watts: number | null;
}

export interface PowerTestStatus {
  running: boolean;
  elapsed_secs: number;
  duration_secs: number;
  samples: PowerSample[];
  summary: PowerDrainResult | null;
}

export interface RepairLineItem {
  finding_id: string;
  label: string;
  estimated_cost: number;
  enabled: boolean;
}

export interface NegotiationEstimate {
  asking_price: number;
  currency: string;
  walk_away: boolean;
  walk_away_reason: string | null;
  line_items: RepairLineItem[];
  total_deduction: number;
  suggested_offer: number | null;
}

export type ComparisonWinner = "left" | "right" | "tie" | "info";

export interface ComparisonRow {
  subsystem: string;
  metric: string;
  left_val: string;
  right_val: string;
  winner: ComparisonWinner;
}

export interface ReportComparison {
  left_title: string;
  right_title: string;
  left_zone: VerdictZone;
  right_zone: VerdictZone;
  left_score: number;
  right_score: number;
  score_delta: number;
  rows: ComparisonRow[];
}

export interface VerifyResult {
  verified: boolean;
  computed_code: string;
  embedded_code: string | null;
  redacted_payload: boolean;
  model_label: string;
}

export interface HistoryEntry {
  filename: string;
  collected_at: string;
  model_label: string;
  zone: VerdictZone;
  score: number;
  receipt_code: string | null;
}

