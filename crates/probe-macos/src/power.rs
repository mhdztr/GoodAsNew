#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use goodasnew_core::{AdapterInfo, BatteryInfo};

#[cfg(target_os = "macos")]
pub fn probe_power() -> (Option<BatteryInfo>, Option<AdapterInfo>) {
    let Ok(out) = std::process::Command::new("ioreg")
        .args(["-r", "-c", "AppleSmartBattery", "-w0"])
        .output()
    else {
        return (None, None);
    };
    if !out.status.success() {
        return (None, None);
    }
    let raw = String::from_utf8_lossy(&out.stdout);
    parse_apple_smart_battery(&raw)
}

#[cfg(not(target_os = "macos"))]
pub fn probe_power() -> (Option<BatteryInfo>, Option<AdapterInfo>) {
    (None, None)
}

/// Parses `ioreg -r -c AppleSmartBattery -w0` output for both Apple Silicon and Intel MacBooks.
pub fn parse_apple_smart_battery(raw: &str) -> (Option<BatteryInfo>, Option<AdapterInfo>) {
    if !raw.contains("AppleSmartBattery") {
        return (None, None);
    }

    let design_mah = find_int(raw, "\"DesignCapacity\"");
    // On Apple Silicon, MaxCapacity is percentage (e.g. 100), while AppleRawMaxCapacity is mAh.
    // On Intel, MaxCapacity is mAh and AppleRawMaxCapacity may be absent.
    let raw_max_mah =
        find_int(raw, "\"AppleRawMaxCapacity\"").or_else(|| find_int(raw, "\"MaxCapacity\""));
    let raw_cur_mah = find_int(raw, "\"AppleRawCurrentCapacity\"")
        .or_else(|| find_int(raw, "\"CurrentCapacity\""));
    let cycle_count = find_int(raw, "\"CycleCount\"").and_then(|v| u32::try_from(v).ok());
    let voltage_mv = find_int(raw, "\"Voltage\"").and_then(|v| u32::try_from(v).ok());
    let amperage_ma = find_signed_int(raw, "\"InstantAmperage\"")
        .or_else(|| find_signed_int(raw, "\"Amperage\""));

    let external_connected = find_bool(raw, "\"ExternalConnected\"");
    let is_charging = find_bool(raw, "\"IsCharging\"").unwrap_or(false);
    let fully_charged = find_bool(raw, "\"FullyCharged\"").unwrap_or(false);

    let adapter_watts = extract_adapter_watts(raw);
    let adapter = external_connected.map(|connected| AdapterInfo {
        connected,
        wattage_w: adapter_watts,
        expected_wattage_w: None,
        usb_pd: adapter_watts.map(|_| true),
    });

    // Convert mAh -> mWh using current/nominal voltage (fallback 11.4V if Voltage absent)
    let v_mv = voltage_mv.unwrap_or(11_400);
    let design_mwh = design_mah.and_then(|mah| u32::try_from((mah * u64::from(v_mv)) / 1000).ok());
    let full_mwh = raw_max_mah.and_then(|mah| u32::try_from((mah * u64::from(v_mv)) / 1000).ok());

    let health_percent = match (raw_max_mah, design_mah) {
        (Some(full), Some(design)) if design > 0 => {
            let pct = (full as f64 / design as f64 * 100.0).clamp(0.0, 120.0);
            Some((pct * 10.0).round() as f32 / 10.0)
        }
        _ => None,
    };

    let charge_percent = match (raw_cur_mah, raw_max_mah) {
        (Some(cur), Some(max)) if max > 0 => {
            let pct = (cur as f64 / max as f64 * 100.0).clamp(0.0, 100.0);
            Some((pct * 10.0).round() as f32 / 10.0)
        }
        _ => None,
    };

    let power_draw_mw = amperage_ma.map(|ma| ((ma * i64::from(v_mv)) / 1000) as i32);

    let status = if is_charging {
        "charging"
    } else if fully_charged && external_connected == Some(true) {
        "full"
    } else if external_connected == Some(true) {
        "not_charging"
    } else {
        "discharging"
    };

    let battery = BatteryInfo {
        present: find_bool(raw, "\"BatteryInstalled\"").unwrap_or(true),
        manufacturer: None,
        chemistry: Some("LiIon".to_string()),
        manufacture_date: None,
        design_capacity_mwh: design_mwh,
        full_charge_capacity_mwh: full_mwh,
        health_percent,
        cycle_count,
        charge_percent,
        status: status.to_string(),
        voltage_mv,
        power_draw_mw,
        is_replaceable: Some(false),
    };

    (Some(battery), adapter)
}

fn find_int(raw: &str, key: &str) -> Option<u64> {
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with(key)
            && let Some((_, val)) = trimmed.split_once('=')
        {
            return val.trim().parse::<u64>().ok();
        }
    }
    None
}

fn find_signed_int(raw: &str, key: &str) -> Option<i64> {
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with(key)
            && let Some((_, val)) = trimmed.split_once('=')
        {
            // ioreg sometimes prints negative 64-bit amps as unsigned u64 (e.g. 18446744073709551100)
            let token = val.trim();
            if let Ok(signed) = token.parse::<i64>() {
                return Some(signed);
            }
            if let Ok(unsigned) = token.parse::<u64>() {
                return Some(unsigned as i64);
            }
        }
    }
    None
}

fn find_bool(raw: &str, key: &str) -> Option<bool> {
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with(key)
            && let Some((_, val)) = trimmed.split_once('=')
        {
            return match val.trim() {
                "Yes" | "true" => Some(true),
                "No" | "false" => Some(false),
                _ => None,
            };
        }
    }
    None
}

fn extract_adapter_watts(raw: &str) -> Option<u16> {
    for line in raw.lines() {
        if line.contains("\"AdapterDetails\"")
            && let Some(pos) = line.find("\"Watts\"=")
        {
            let rest = &line[pos + "\"Watts\"=".len()..];
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            return digits.parse::<u16>().ok();
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_apple_silicon_ioreg_battery_and_adapter() {
        let sample = r#"
+-o AppleSmartBattery  <class AppleSmartBattery, id 0x1000003>
  {
    "BatteryInstalled" = Yes
    "ExternalConnected" = Yes
    "IsCharging" = No
    "FullyCharged" = Yes
    "CycleCount" = 160
    "DesignCapacity" = 4382
    "AppleRawMaxCapacity" = 3812
    "AppleRawCurrentCapacity" = 3812
    "MaxCapacity" = 100
    "Voltage" = 12350
    "InstantAmperage" = 0
    "AdapterDetails" = {"Watts"=67,"AdapterVoltage"=20000}
  }
"#;
        let (bat, adapter) = parse_apple_smart_battery(sample);
        let bat = bat.expect("battery parsed");
        assert!(bat.present);
        assert_eq!(bat.cycle_count, Some(160));
        assert_eq!(bat.health_percent, Some(87.0));
        assert_eq!(bat.status, "full");
        assert_eq!(bat.is_replaceable, Some(false));

        let adapter = adapter.expect("adapter parsed");
        assert!(adapter.connected);
        assert_eq!(adapter.wattage_w, Some(67));
    }

    #[test]
    fn parses_intel_mac_ioreg_without_apple_raw_fields() {
        let sample = r#"
+-o AppleSmartBattery  <class AppleSmartBattery>
  {
    "BatteryInstalled" = Yes
    "ExternalConnected" = No
    "IsCharging" = No
    "FullyCharged" = No
    "CycleCount" = 540
    "DesignCapacity" = 5100
    "MaxCapacity" = 3825
    "CurrentCapacity" = 2000
    "Voltage" = 11400
  }
"#;
        let (bat, adapter) = parse_apple_smart_battery(sample);
        let bat = bat.expect("intel battery parsed");
        assert_eq!(bat.health_percent, Some(75.0));
        assert_eq!(bat.status, "discharging");
        assert!(!adapter.expect("adapter parsed").connected);
    }
}
