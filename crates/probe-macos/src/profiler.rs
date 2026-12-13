#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use goodasnew_core::{
    DisplayInfo, GpuInfo, IdentityInfo, MemorySlot, NetworkInfo, SmartHealth, StorageDrive,
};
use serde_json::Value;

#[derive(Debug, Default)]
pub struct ProfilerParsed {
    pub identity: IdentityInfo,
    pub activation_lock: Option<bool>,
    pub chip_name: Option<String>,
    pub gpus: Vec<GpuInfo>,
    pub displays: Vec<DisplayInfo>,
    pub storage: Vec<StorageDrive>,
    pub memory_slots: Vec<MemorySlot>,
    pub network: NetworkInfo,
}

#[cfg(target_os = "macos")]
pub fn probe_system_profiler() -> ProfilerParsed {
    let Ok(out) = std::process::Command::new("system_profiler")
        .args([
            "SPHardwareDataType",
            "SPDisplaysDataType",
            "SPNVMeDataType",
            "SPSerialATADataType",
            "SPMemoryDataType",
            "SPAirPortDataType",
            "SPBluetoothDataType",
            "-json",
        ])
        .output()
    else {
        return ProfilerParsed::default();
    };
    if !out.status.success() {
        return ProfilerParsed::default();
    }
    let raw = String::from_utf8_lossy(&out.stdout);
    parse_system_profiler_json(&raw)
}

#[cfg(not(target_os = "macos"))]
pub fn probe_system_profiler() -> ProfilerParsed {
    ProfilerParsed::default()
}

pub fn parse_system_profiler_json(raw: &str) -> ProfilerParsed {
    let mut out = ProfilerParsed::default();
    let Ok(root) = serde_json::from_str::<Value>(raw) else {
        return out;
    };

    if let Some(hw) = root
        .get("SPHardwareDataType")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
    {
        out.identity.manufacturer = Some("Apple Inc.".to_string());
        let model_name = str_field(hw, "machine_name");
        let model_id = str_field(hw, "machine_model");
        out.identity.model = match (model_name, model_id.clone()) {
            (Some(name), Some(id)) => Some(format!("{name} [{id}]")),
            (Some(name), None) => Some(name),
            (None, Some(id)) => Some(id),
            (None, None) => None,
        };
        out.identity.board_name = model_id;
        out.identity.serial_number = str_field(hw, "serial_number");
        out.identity.bios_vendor = Some("Apple".to_string());
        out.identity.bios_version = str_field(hw, "boot_rom_version");
        out.chip_name = str_field(hw, "chip_type").or_else(|| str_field(hw, "cpu_type"));

        if let Some(act) = str_field(hw, "activation_lock_status") {
            let lower = act.to_ascii_lowercase();
            if lower.contains("enabled") {
                out.activation_lock = Some(true);
            } else if lower.contains("disabled") {
                out.activation_lock = Some(false);
            }
        }
    }

    if let Some(gpus) = root.get("SPDisplaysDataType").and_then(|v| v.as_array()) {
        for g in gpus {
            let name = str_field(g, "sppci_model")
                .or_else(|| str_field(g, "_name"))
                .unwrap_or_else(|| "Apple GPU".to_string());
            let bus = str_field(g, "spdisplays_bus").unwrap_or_default();
            let kind = if bus.to_ascii_lowercase().contains("pcie") {
                "discrete"
            } else {
                "integrated"
            };
            let vram_bytes = str_field(g, "spdisplays_vram").and_then(|s| parse_size_str(&s));
            out.gpus.push(GpuInfo {
                name,
                vendor: str_field(g, "spdisplays_vendor"),
                kind: kind.to_string(),
                vram_bytes,
                driver_version: str_field(g, "spdisplays_mtlgpufamilysupport"),
                pcie_link: str_field(g, "spdisplays_pcie_width"),
                healthy: true,
                error_code: None,
                error_message: None,
            });

            if let Some(ndrvs) = g.get("spdisplays_ndrvs").and_then(|v| v.as_array()) {
                for d in ndrvs {
                    let dname = str_field(d, "_name").unwrap_or_else(|| "Display".to_string());
                    let is_internal = str_field(d, "spdisplays_connection_type")
                        .is_some_and(|c| c.to_ascii_lowercase().contains("internal"))
                        || dname == "Color LCD";
                    let res = str_field(d, "_spdisplays_pixels")
                        .or_else(|| str_field(d, "spdisplays_resolution"))
                        .and_then(|s| parse_resolution(&s));
                    out.displays.push(DisplayInfo {
                        name: dname.clone(),
                        panel_model_id: Some(dname),
                        manufacturer_code: Some("APP".to_string()),
                        resolution_px: res,
                        refresh_hz: None,
                        diagonal_inches: None,
                        bit_depth: None,
                        hdr_supported: None,
                        is_internal,
                    });
                }
            }
        }
    }

    if let Some(nvmes) = root.get("SPNVMeDataType").and_then(|v| v.as_array()) {
        for ctrl in nvmes {
            if let Some(items) = ctrl.get("_items").and_then(|v| v.as_array()) {
                for item in items {
                    if let Some(drive) = parse_drive_item(item, "nvme") {
                        out.storage.push(drive);
                    }
                }
            }
        }
    }

    if let Some(satas) = root.get("SPSerialATADataType").and_then(|v| v.as_array()) {
        for ctrl in satas {
            if let Some(items) = ctrl.get("_items").and_then(|v| v.as_array()) {
                for item in items {
                    if let Some(drive) = parse_drive_item(item, "sata") {
                        out.storage.push(drive);
                    }
                }
            }
        }
    }

    if let Some(mem_arr) = root.get("SPMemoryDataType").and_then(|v| v.as_array()) {
        for entry in mem_arr {
            if let Some(items) = entry.get("_items").and_then(|v| v.as_array()) {
                for slot in items {
                    let locator = str_field(slot, "_name").unwrap_or_else(|| "DIMM".to_string());
                    let cap_bytes = str_field(slot, "dimm_size").and_then(|s| parse_size_str(&s));
                    out.memory_slots.push(MemorySlot {
                        locator,
                        populated: cap_bytes.is_some_and(|b| b > 0),
                        capacity_bytes: cap_bytes,
                        speed_mts: str_field(slot, "dimm_speed")
                            .and_then(|s| s.split_whitespace().next()?.parse().ok()),
                        memory_type: str_field(slot, "dimm_type"),
                        form_factor: Some("SODIMM".to_string()),
                        manufacturer: str_field(slot, "dimm_manufacturer"),
                        part_number: str_field(slot, "dimm_part_number"),
                    });
                }
            }
        }
    }

    if let Some(airport) = root
        .get("SPAirPortDataType")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        && let Some(ifaces) = airport
            .get("spairport_airport_interfaces")
            .and_then(|v| v.as_array())
        && let Some(iface) = ifaces.first()
    {
        out.network.wifi_adapter = str_field(iface, "spairport_wireless_card_type")
            .or_else(|| Some("Apple Wi-Fi".to_string()));
        if let Some(phy) = str_field(iface, "spairport_supported_phymodes") {
            let lower = phy.to_ascii_lowercase();
            out.network.wifi_standard = if lower.contains("be") {
                Some("Wi-Fi 7".to_string())
            } else if lower.contains("ax") {
                Some("Wi-Fi 6".to_string())
            } else if lower.contains("ac") {
                Some("Wi-Fi 5".to_string())
            } else {
                None
            };
        }
        if let Some(mac) = str_field(iface, "spairport_wireless_mac_address") {
            out.network.mac_addresses.push(mac);
        }
        if let Some(cur_net) = iface.get("spairport_current_network_information") {
            if let Some(sig) = str_field(cur_net, "spairport_signal_noise") {
                // Format: "-54 dBm / -92 dBm"
                if let Some(rssi) = sig
                    .split_whitespace()
                    .next()
                    .and_then(|tok| tok.parse::<i32>().ok())
                    .filter(|&v| (-110..=-10).contains(&v))
                {
                    out.network.wifi_rssi_dbm = Some(rssi);
                }
            }
            if let Some(rate) = cur_net
                .get("spairport_network_rate")
                .and_then(|v| v.as_u64().or_else(|| v.as_str()?.parse().ok()))
            {
                out.network.wifi_link_speed_mbps = u32::try_from(rate).ok();
            }
        }
    }

    if let Some(bt) = root
        .get("SPBluetoothDataType")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        && let Some(ctrl) = bt.get("controller_properties")
        && let Some(state) = str_field(ctrl, "controller_state")
    {
        let lower = state.to_ascii_lowercase();
        if lower.contains("on") {
            out.network.bluetooth_healthy = Some(true);
        } else if lower.contains("off") {
            out.network.bluetooth_healthy = Some(false);
        }
    }

    out
}

fn parse_drive_item(item: &Value, protocol: &str) -> Option<StorageDrive> {
    let model = str_field(item, "_name")?;
    let device_id = str_field(item, "bsd_name").unwrap_or_else(|| "disk0".to_string());
    let capacity_bytes = item
        .get("size_in_bytes")
        .and_then(Value::as_u64)
        .or_else(|| str_field(item, "size").and_then(|s| parse_size_str(&s)))
        .unwrap_or(0);
    let is_apple_ssd = model.to_ascii_uppercase().contains("APPLE SSD");
    let smart_passed = str_field(item, "smart_status").map(|s| s.eq_ignore_ascii_case("Verified"));

    Some(StorageDrive {
        device_id,
        model,
        serial_number: str_field(item, "device_serial"),
        firmware: str_field(item, "device_revision"),
        capacity_bytes,
        protocol: protocol.to_string(),
        is_removable: Some(!is_apple_ssd),
        is_soldered: Some(is_apple_ssd),
        pcie_gen: None,
        pcie_lanes_current: None,
        pcie_lanes_max: None,
        smart: smart_passed.map(|p| SmartHealth {
            passed: Some(p),
            ..Default::default()
        }),
    })
}

fn str_field(val: &Value, key: &str) -> Option<String> {
    val.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn parse_size_str(raw: &str) -> Option<u64> {
    let mut parts = raw.split_whitespace();
    let num: f64 = parts.next()?.parse().ok()?;
    let unit = parts.next().unwrap_or("B").to_ascii_uppercase();
    let mult = match unit.as_str() {
        "TB" => 1_000_000_000_000.0,
        "GB" => 1_000_000_000.0,
        "GIB" => 1024.0 * 1024.0 * 1024.0,
        "MB" => 1_000_000.0,
        "MIB" => 1024.0 * 1024.0,
        _ => 1.0,
    };
    Some((num * mult) as u64)
}

fn parse_resolution(raw: &str) -> Option<(u32, u32)> {
    let clean = raw.replace('×', "x");
    let mut nums = clean
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse::<u32>().ok());
    let w = nums.next()?;
    let h = nums.next()?;
    (w >= 320 && h >= 200).then_some((w, h))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_system_profiler_json_apple_silicon() {
        let sample = r#"{
          "SPHardwareDataType": [{
            "machine_name": "MacBook Air",
            "machine_model": "Mac14,2",
            "serial_number": "C02TEST1234",
            "boot_rom_version": "11881.61.3",
            "chip_type": "Apple M2",
            "activation_lock_status": "activation_lock_disabled"
          }],
          "SPDisplaysDataType": [{
            "sppci_model": "Apple M2",
            "spdisplays_vendor": "sppci_vendor_Apple",
            "spdisplays_ndrvs": [{
              "_name": "Color LCD",
              "_spdisplays_pixels": "2560 x 1664",
              "spdisplays_connection_type": "spdisplays_internal"
            }]
          }],
          "SPNVMeDataType": [{
            "_items": [{
              "_name": "APPLE SSD AP0512Z",
              "bsd_name": "disk0",
              "size_in_bytes": 500277790720,
              "smart_status": "Verified"
            }]
          }],
          "SPAirPortDataType": [{
            "spairport_airport_interfaces": [{
              "spairport_wireless_card_type": "spairport_wireless_card_type_airport_extreme",
              "spairport_supported_phymodes": "802.11a/b/g/n/ac/ax",
              "spairport_wireless_mac_address": "a4:5e:60:11:22:33"
            }]
          }]
        }"#;

        let parsed = parse_system_profiler_json(sample);
        assert_eq!(
            parsed.identity.model.as_deref(),
            Some("MacBook Air [Mac14,2]")
        );
        assert_eq!(parsed.activation_lock, Some(false));
        assert_eq!(parsed.displays[0].resolution_px, Some((2560, 1664)));
        assert!(parsed.displays[0].is_internal);
        assert_eq!(parsed.storage[0].is_soldered, Some(true));
        assert_eq!(
            parsed.storage[0].smart.as_ref().and_then(|s| s.passed),
            Some(true)
        );
        assert_eq!(parsed.network.wifi_standard.as_deref(), Some("Wi-Fi 6"));
    }
}
