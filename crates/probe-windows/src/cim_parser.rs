use goodasnew_core::{
    BatteryInfo, CpuInfo, DisplayInfo, GpuInfo, NetworkInfo, SecurityInfo, SmartHealth,
    StorageDrive, ThermalSnapshot, parse_edid,
};
use serde::Deserialize;

pub const WIN_SNAPSHOT_SCRIPT: &str = r#"
$ErrorActionPreference = 'SilentlyContinue'
$batStatic = Get-CimInstance -Namespace root\wmi -ClassName BatteryStaticData | Select-Object -First 1
$batFull = Get-CimInstance -Namespace root\wmi -ClassName BatteryFullChargedCapacity | Select-Object -First 1
$batCycle = Get-CimInstance -Namespace root\wmi -ClassName BatteryCycleCount | Select-Object -First 1
$winBat = Get-CimInstance Win32_Battery | Select-Object -First 1
$battery = if ($batStatic -or $batFull -or $winBat) {
  @{
    design_mwh = if ($batStatic) { [uint32]$batStatic.DesignedCapacity } elseif ($winBat -and $winBat.DesignCapacity) { [uint32]$winBat.DesignCapacity } else { $null }
    full_mwh = if ($batFull) { [uint32]$batFull.FullChargedCapacity } else { $null }
    cycles = if ($batCycle) { [uint32]$batCycle.CycleCount } else { $null }
    manufacturer = if ($batStatic) { $batStatic.ManufactureName } else { $null }
    chemistry = if ($batStatic -and $batStatic.Chemistry) { $batStatic.Chemistry } else { $null }
  }
} else { $null }

$disks = @(Get-PhysicalDisk | ForEach-Object {
  $rel = $_ | Get-StorageReliabilityCounter
  @{
    device_id = [string]$_.DeviceId
    model = [string]$_.FriendlyName
    serial = if ($_.SerialNumber) { [string]$_.SerialNumber.Trim() } else { $null }
    firmware = if ($_.FirmwareVersion) { [string]$_.FirmwareVersion.Trim() } else { $null }
    size = [uint64]$_.Size
    bus_type = [string]$_.BusType
    health_status = [string]$_.HealthStatus
    wear = if ($rel -and $null -ne $rel.Wear) { [uint8]$rel.Wear } else { $null }
    temp_c = if ($rel -and $null -ne $rel.Temperature) { [int16]$rel.Temperature } else { $null }
    poh = if ($rel -and $null -ne $rel.PowerOnHours) { [uint64]$rel.PowerOnHours } else { $null }
    read_errors = if ($rel -and $null -ne $rel.ReadErrorsUncorrected) { [uint64]$rel.ReadErrorsUncorrected } else { $null }
  }
})

$proc = Get-CimInstance Win32_Processor | Select-Object -First 1
$tz = Get-CimInstance -Namespace root\wmi -ClassName MSAcpi_ThermalZoneTemperature | Select-Object -First 1
$pnpDisplay = @(Get-CimInstance Win32_PnPEntity -Filter "PNPClass='Display'")
$gpus = @(Get-CimInstance Win32_VideoController | ForEach-Object {
  $vc = $_
  $matchPnp = $pnpDisplay | Where-Object { $_.PNPDeviceID -eq $vc.PNPDeviceID } | Select-Object -First 1
  $err = if ($null -ne $vc.ConfigManagerErrorCode) { [uint32]$vc.ConfigManagerErrorCode } elseif ($matchPnp) { [uint32]$matchPnp.ConfigManagerErrorCode } else { 0 }
  @{
    name = [string]$vc.Name
    vendor = [string]$vc.AdapterCompatibility
    vram = if ($vc.AdapterRAM) { [uint64]$vc.AdapterRAM } else { $null }
    driver = if ($vc.DriverVersion) { [string]$vc.DriverVersion } else { $null }
    error_code = $err
  }
})

$edids = @(Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Enum\DISPLAY\*\*\Device Parameters' | Where-Object { $_.EDID } | ForEach-Object {
  [Convert]::ToBase64String([byte[]]$_.EDID)
})

$nics = @(Get-CimInstance Win32_NetworkAdapter -Filter "PhysicalAdapter=True" | ForEach-Object {
  @{
    name = [string]$_.Name
    mac = if ($_.MACAddress) { [string]$_.MACAddress } else { $null }
    net_type = [string]$_.AdapterType
  }
})

$enrollments = @(Get-ChildItem 'HKLM:\SOFTWARE\Microsoft\Enrollments' | ForEach-Object { Get-ItemProperty $_.PSPath } | Where-Object { $_.UPN -or $_.DiscoveryServiceFullURL })
$autopilot = Test-Path 'HKLM:\SOFTWARE\Microsoft\Provisioning\Diagnostics\AutoPilot\EstablishedCorrelations'
$cs = Get-CimInstance Win32_ComputerSystem | Select-Object -First 1
$tpm = Get-Tpm
$sb = $null
try { $sb = [bool](Confirm-SecureBootUEFI) } catch {}
$bl = $false
try {
  $vols = Get-BitLockerVolume
  if ($vols | Where-Object { $_.ProtectionStatus -eq 'On' }) { $bl = $true }
} catch {}
$compTrace = [bool](Get-Service -Name 'rpcnet','rpcnetp' -ErrorAction SilentlyContinue)
$lic = Get-CimInstance SoftwareLicensingProduct -Filter "ApplicationID='55c92734-d682-4d71-983e-d6ec3f16059f' AND PartialProductKey IS NOT NULL" | Select-Object -First 1

$wifiSig = $null
$wifiRate = $null
try {
  $wlan = (netsh wlan show interfaces) -join "`n"
  if ($wlan -match 'Signal\s*:\s*(\d+)%') { $wifiSig = [int]$Matches[1] }
  if ($wlan -match 'Receive rate \(Mbps\)\s*:\s*(\d+)') { $wifiRate = [uint32]$Matches[1] }
} catch {}
$btDevs = @(Get-CimInstance Win32_PnPEntity -Filter "PNPClass='Bluetooth'")
$btHealthy = if ($btDevs.Count -gt 0) { -not [bool]($btDevs | Where-Object { $_.ConfigManagerErrorCode -ne 0 }) } else { $null }

$biosPwd = $null
$biosSrc = $null
try {
  $lenovo = Get-CimInstance -Namespace root\wmi -ClassName Lenovo_BiosPasswordSettings | Select-Object -First 1
  if ($lenovo -and $null -ne $lenovo.PasswordState) {
    $biosPwd = (([int]$lenovo.PasswordState -band 2) -ne 0)
    $biosSrc = 'lenovo-wmi'
  }
} catch {}
if ($null -eq $biosPwd) {
  try {
    $dell = Get-CimInstance -Namespace root\dcim\sysman -ClassName DCIM_BIOSPassword | Where-Object { $_.AttributeName -eq 'AdminPwd' } | Select-Object -First 1
    if ($dell -and $null -ne $dell.IsSet) {
      $biosPwd = ([int]$dell.IsSet -ne 0)
      $biosSrc = 'dell-dcim'
    }
  } catch {}
}

$out = @{
  hostname = $env:COMPUTERNAME
  os_version = [System.Environment]::OSVersion.VersionString
  battery = $battery
  disks = $disks
  cpu = if ($proc) {
    @{
      name = [string]$proc.Name
      vendor = [string]$proc.Manufacturer
      cores = [uint16]$proc.NumberOfCores
      threads = [uint16]$proc.NumberOfLogicalProcessors
      max_mhz = [uint32]$proc.MaxClockSpeed
      l3_kb = if ($proc.L3CacheSize) { [uint32]$proc.L3CacheSize } else { $null }
      virt = $proc.VirtualizationFirmwareEnabled
    }
  } else { $null }
  cpu_temp_c = if ($tz -and $tz.CurrentTemperature) { [math]::Round(($tz.CurrentTemperature / 10.0) - 273.15, 1) } else { $null }
  gpus = $gpus
  edids = $edids
  nics = $nics
  wifi_signal_pct = $wifiSig
  wifi_link_speed_mbps = $wifiRate
  bt_healthy = $btHealthy
  security = @{
    mdm_enrolled = ($enrollments.Count -gt 0)
    autopilot = [bool]$autopilot
    domain_joined = if ($cs) { [bool]$cs.PartOfDomain } else { $false }
    computrace = $compTrace
    tpm_present = if ($tpm) { [bool]$tpm.TpmPresent } else { $null }
    secure_boot = $sb
    bitlocker = $bl
    bios_password_set = $biosPwd
    bios_lock_source = $biosSrc
    license_status = if ($lic) {
      if ($lic.LicenseStatus -eq 1) {
        if ($lic.Description -match 'VOLUME|KMS') { 'kms' } elseif ($lic.Description -match 'OEM') { 'oem_activated' } else { 'retail_activated' }
      } else { 'unactivated' }
    } else { 'unactivated' }
  }
}
$out | ConvertTo-Json -Depth 5 -Compress
"#;

#[derive(Debug, Default, Deserialize)]
pub struct WinSnapshot {
    pub hostname: Option<String>,
    pub os_version: Option<String>,
    pub battery: Option<WinBattery>,
    #[serde(default)]
    pub disks: Vec<WinDisk>,
    pub cpu: Option<WinCpu>,
    pub cpu_temp_c: Option<f32>,
    #[serde(default)]
    pub gpus: Vec<WinGpu>,
    #[serde(default)]
    pub edids: Vec<String>,
    #[serde(default)]
    pub nics: Vec<WinNic>,
    #[serde(default)]
    pub wifi_signal_pct: Option<i32>,
    #[serde(default)]
    pub wifi_link_speed_mbps: Option<u32>,
    #[serde(default)]
    pub bt_healthy: Option<bool>,
    pub security: Option<WinSecurity>,
}

#[derive(Debug, Default, Deserialize)]
pub struct WinBattery {
    pub design_mwh: Option<u32>,
    pub full_mwh: Option<u32>,
    pub cycles: Option<u32>,
    pub manufacturer: Option<String>,
    pub chemistry: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct WinDisk {
    pub device_id: String,
    pub model: String,
    pub serial: Option<String>,
    pub firmware: Option<String>,
    pub size: u64,
    pub bus_type: Option<String>,
    pub health_status: Option<String>,
    pub wear: Option<u8>,
    pub temp_c: Option<i16>,
    pub poh: Option<u64>,
    pub read_errors: Option<u64>,
}

#[derive(Debug, Default, Deserialize)]
pub struct WinCpu {
    pub name: Option<String>,
    pub vendor: Option<String>,
    pub cores: Option<u16>,
    pub threads: Option<u16>,
    pub max_mhz: Option<u32>,
    pub l3_kb: Option<u32>,
    pub virt: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
pub struct WinGpu {
    pub name: String,
    pub vendor: Option<String>,
    pub vram: Option<u64>,
    pub driver: Option<String>,
    pub error_code: Option<u32>,
}

#[derive(Debug, Default, Deserialize)]
pub struct WinNic {
    pub name: String,
    pub mac: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct WinSecurity {
    pub mdm_enrolled: Option<bool>,
    pub autopilot: Option<bool>,
    pub domain_joined: Option<bool>,
    pub computrace: Option<bool>,
    pub tpm_present: Option<bool>,
    pub secure_boot: Option<bool>,
    pub bitlocker: Option<bool>,
    #[serde(default)]
    pub bios_password_set: Option<bool>,
    #[serde(default)]
    pub bios_lock_source: Option<String>,
    pub license_status: Option<String>,
}

pub struct MergedWinData {
    pub battery: Option<BatteryInfo>,
    pub disks: Vec<(Option<u32>, StorageDrive)>,
    pub cpu: CpuInfo,
    pub thermals: ThermalSnapshot,
    pub gpus: Vec<GpuInfo>,
    pub displays: Vec<DisplayInfo>,
    pub network: NetworkInfo,
    pub security: SecurityInfo,
}

pub fn merge_win_snapshot(
    snap: WinSnapshot,
    power_status: Option<(bool, bool, Option<f32>, String)>,
) -> MergedWinData {
    let battery = match (snap.battery, power_status) {
        (Some(wb), ps) => {
            let present = ps.as_ref().is_none_or(|p| p.1);
            let charge_percent = ps.as_ref().and_then(|p| p.2);
            let status = ps.map_or_else(|| "unknown".to_string(), |p| p.3);
            let health_percent = match (wb.full_mwh, wb.design_mwh) {
                (Some(f), Some(d)) if d > 0 => Some(
                    ((f64::from(f) / f64::from(d) * 100.0).clamp(0.0, 120.0) * 10.0).round() as f32
                        / 10.0,
                ),
                _ => None,
            };
            Some(BatteryInfo {
                present,
                manufacturer: wb.manufacturer,
                chemistry: wb.chemistry,
                manufacture_date: None,
                design_capacity_mwh: wb.design_mwh,
                full_charge_capacity_mwh: wb.full_mwh,
                health_percent,
                cycle_count: wb.cycles,
                charge_percent,
                status,
                voltage_mv: None,
                power_draw_mw: None,
                is_replaceable: None,
            })
        }
        (None, Some((_, true, charge_pct, status))) => Some(BatteryInfo {
            present: true,
            charge_percent: charge_pct,
            status,
            ..Default::default()
        }),
        _ => None,
    };

    let disks = snap
        .disks
        .into_iter()
        .map(|d| {
            let index = d.device_id.trim().parse::<u32>().ok();
            let protocol = match d.bus_type.as_deref() {
                Some(b) if b.eq_ignore_ascii_case("NVMe") => "nvme",
                Some(b) if b.eq_ignore_ascii_case("SATA") => "sata",
                Some(b) if b.eq_ignore_ascii_case("MMC") || b.eq_ignore_ascii_case("SD") => "emmc",
                _ => "unknown",
            };
            let passed = d
                .health_status
                .as_deref()
                .map(|h| h.eq_ignore_ascii_case("Healthy"));
            let remaining_life_percent = d.wear.map(|w| 100u8.saturating_sub(w.min(100)));
            let smart = if passed.is_some()
                || d.wear.is_some()
                || d.temp_c.is_some()
                || d.poh.is_some()
                || d.read_errors.is_some()
            {
                Some(SmartHealth {
                    passed,
                    remaining_life_percent,
                    percentage_used: d.wear,
                    temperature_c: d.temp_c,
                    power_on_hours: d.poh,
                    media_errors: d.read_errors,
                    ..Default::default()
                })
            } else {
                None
            };

            let drive = StorageDrive {
                device_id: format!("\\\\.\\PhysicalDrive{}", d.device_id),
                model: d.model,
                serial_number: d.serial.filter(|s| !s.is_empty()),
                firmware: d.firmware.filter(|s| !s.is_empty()),
                capacity_bytes: d.size,
                protocol: protocol.to_string(),
                is_removable: Some(protocol != "emmc"),
                is_soldered: (protocol == "emmc").then_some(true),
                pcie_gen: None,
                pcie_lanes_current: None,
                pcie_lanes_max: None,
                smart,
            };
            (index, drive)
        })
        .collect();

    let cpu = snap.cpu.map_or_else(CpuInfo::default, |c| CpuInfo {
        model: c.name.map(|s| s.trim().to_string()),
        vendor: c.vendor,
        architecture: Some(std::env::consts::ARCH.to_string()),
        physical_cores: c.cores,
        logical_threads: c.threads,
        base_clock_mhz: None,
        boost_clock_mhz: c.max_mhz,
        l3_cache_kb: c.l3_kb,
        virtualization_supported: c.virt,
    });

    let thermals = ThermalSnapshot {
        cpu_temp_c: snap.cpu_temp_c,
        ..Default::default()
    };

    let gpus = snap
        .gpus
        .into_iter()
        .map(|g| {
            let code = g.error_code.unwrap_or(0);
            let lower = g.name.to_ascii_lowercase();
            let kind = if lower.contains("nvidia")
                || lower.contains("radeon rx")
                || lower.contains("arc a")
            {
                "discrete"
            } else {
                "integrated"
            };
            GpuInfo {
                name: g.name,
                vendor: g.vendor,
                kind: kind.to_string(),
                vram_bytes: g.vram,
                driver_version: g.driver,
                pcie_link: None,
                healthy: code == 0,
                error_code: (code != 0).then_some(code),
                error_message: (code != 0).then(|| format!("Windows Device Manager Code {code}")),
            }
        })
        .collect();

    let displays = snap
        .edids
        .into_iter()
        .enumerate()
        .filter_map(|(idx, b64)| {
            let bytes = decode_base64(&b64)?;
            let parsed = parse_edid(&bytes).ok()?;
            Some(DisplayInfo {
                name: format!("DISPLAY{}", idx + 1),
                panel_model_id: parsed.panel_model_id,
                manufacturer_code: Some(parsed.manufacturer_code),
                resolution_px: parsed.resolution_px,
                refresh_hz: parsed.refresh_hz,
                diagonal_inches: parsed.diagonal_inches,
                bit_depth: parsed.bit_depth,
                hdr_supported: None,
                is_internal: idx == 0,
            })
        })
        .collect();

    let mut network = NetworkInfo::default();
    for nic in snap.nics {
        if let Some(mac) = nic.mac.filter(|m| !m.is_empty()) {
            network.mac_addresses.push(mac);
        }
        let lower = nic.name.to_ascii_lowercase();
        if (lower.contains("wi-fi")
            || lower.contains("wifi")
            || lower.contains("wireless")
            || lower.contains("ax2"))
            && network.wifi_adapter.is_none()
        {
            network.wifi_standard = infer_wifi_std(&lower).map(str::to_string);
            network.wifi_adapter = Some(nic.name);
        } else if (lower.contains("ethernet")
            || lower.contains("gbe")
            || lower.contains("realtek pcie"))
            && network.ethernet_adapter.is_none()
        {
            network.ethernet_adapter = Some(nic.name);
        }
    }
    if let Some(pct) = snap.wifi_signal_pct
        && (0..=100).contains(&pct)
    {
        network.wifi_rssi_dbm = Some((pct / 2) - 100);
    }
    network.wifi_link_speed_mbps = snap.wifi_link_speed_mbps;
    network.bluetooth_healthy = snap.bt_healthy;

    let security = snap.security.map_or_else(SecurityInfo::default, |s| {
        let corp_locked = s.mdm_enrolled == Some(true) || s.domain_joined == Some(true);
        SecurityInfo {
            secure_boot: s.secure_boot,
            tpm_present: s.tpm_present,
            tpm_version: s.tpm_present.and_then(|p| p.then(|| "2.0".to_string())),
            disk_encryption_enabled: s.bitlocker,
            mdm_enrolled: Some(corp_locked),
            autopilot_or_dep: s.autopilot,
            activation_lock: Some(false),
            computrace_active: s.computrace,
            bios_password_set: s.bios_password_set,
            bios_lock_source: s.bios_lock_source,
            os_license_status: s.license_status,
        }
    });

    MergedWinData {
        battery,
        disks,
        cpu,
        thermals,
        gpus,
        displays,
        network,
        security,
    }
}

fn infer_wifi_std(lower: &str) -> Option<&'static str> {
    if lower.contains("wi-fi 7") || lower.contains("be200") {
        Some("Wi-Fi 7")
    } else if lower.contains("6e") || lower.contains("ax210") || lower.contains("ax211") {
        Some("Wi-Fi 6E")
    } else if lower.contains("wi-fi 6") || lower.contains("ax20") || lower.contains("mt792") {
        Some("Wi-Fi 6")
    } else {
        None
    }
}

/// Minimal dependency-free base64 decoder for Registry EDID blobs.
pub fn decode_base64(input: &str) -> Option<Vec<u8>> {
    let clean: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if !clean.len().is_multiple_of(4) {
        return None;
    }
    let mut out = Vec::with_capacity(clean.len() / 4 * 3);
    for chunk in clean.as_chunks::<4>().0 {
        let mut vals = [0u8; 4];
        let mut pad = 0usize;
        for (i, &b) in chunk.iter().enumerate() {
            if b == b'=' {
                pad += 1;
                vals[i] = 0;
            } else {
                vals[i] = match b {
                    b'A'..=b'Z' => b - b'A',
                    b'a'..=b'z' => b - b'a' + 26,
                    b'0'..=b'9' => b - b'0' + 52,
                    b'+' => 62,
                    b'/' => 63,
                    _ => return None,
                };
            }
        }
        out.push((vals[0] << 2) | (vals[1] >> 4));
        if pad < 2 {
            out.push((vals[1] << 4) | (vals[2] >> 2));
        }
        if pad == 0 {
            out.push((vals[2] << 6) | vals[3]);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_windows_snapshot_catching_code43_and_autopilot() {
        let json = r#"{
            "hostname": "LAPTOP-TEST",
            "os_version": "Microsoft Windows NT 10.0.26100.0",
            "battery": { "design_mwh": 86000, "full_mwh": 68800, "cycles": 210, "manufacturer": "SMP", "chemistry": "LiP" },
            "disks": [
                { "device_id": "0", "model": "Samsung PM9A1", "serial": "S64G1234", "firmware": "GXA7", "size": 512110190592, "bus_type": "NVMe", "health_status": "Healthy", "wear": 5, "temp_c": 41, "poh": 500, "read_errors": 0 }
            ],
            "cpu": { "name": "13th Gen Intel Core i7-13700H", "vendor": "GenuineIntel", "cores": 14, "threads": 20, "max_mhz": 5000, "l3_kb": 24576, "virt": true },
            "cpu_temp_c": 48.5,
            "gpus": [
                { "name": "Intel(R) Iris(R) Xe Graphics", "vendor": "Intel", "vram": 1073741824, "driver": "31.0.101", "error_code": 0 },
                { "name": "NVIDIA GeForce RTX 4060 Laptop GPU", "vendor": "NVIDIA", "vram": 8589934592, "driver": "551.86", "error_code": 43 }
            ],
            "edids": [],
            "nics": [
                { "name": "Intel(R) Wi-Fi 6E AX211 160MHz", "mac": "A4:5E:60:11:22:33" }
            ],
            "security": { "mdm_enrolled": true, "autopilot": true, "domain_joined": false, "computrace": false, "tpm_present": true, "secure_boot": true, "bitlocker": true, "license_status": "kms" }
        }"#;

        let snap: WinSnapshot = serde_json::from_str(json).expect("valid snapshot JSON");
        let merged =
            merge_win_snapshot(snap, Some((true, true, Some(90.0), "charging".to_string())));

        assert_eq!(
            merged.battery.as_ref().and_then(|b| b.health_percent),
            Some(80.0)
        );
        assert_eq!(merged.disks[0].1.protocol, "nvme");
        assert_eq!(
            merged.disks[0]
                .1
                .smart
                .as_ref()
                .and_then(|s| s.remaining_life_percent),
            Some(95)
        );
        assert_eq!(merged.gpus[1].kind, "discrete");
        assert!(!merged.gpus[1].healthy);
        assert_eq!(merged.gpus[1].error_code, Some(43));
        assert_eq!(merged.network.wifi_standard.as_deref(), Some("Wi-Fi 6E"));
        assert_eq!(merged.security.mdm_enrolled, Some(true));
        assert_eq!(merged.security.autopilot_or_dep, Some(true));
        assert_eq!(merged.security.os_license_status.as_deref(), Some("kms"));
    }

    #[test]
    fn decodes_base64_cleanly() {
        assert_eq!(
            decode_base64("SGVsbG8=").as_deref(),
            Some(b"Hello".as_slice())
        );
        assert_eq!(decode_base64("bad!"), None);
    }
}
