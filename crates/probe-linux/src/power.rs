use std::fs;
use std::path::Path;

use goodasnew_core::{AdapterInfo, BatteryInfo};

pub fn probe_power() -> (Option<BatteryInfo>, Option<AdapterInfo>) {
    let base = Path::new("/sys/class/power_supply");
    let Ok(entries) = fs::read_dir(base) else {
        return (None, None);
    };

    let mut battery: Option<BatteryInfo> = None;
    let mut ac_connected: Option<bool> = None;
    let mut usb_pd = false;

    let mut dirs: Vec<_> = entries.filter_map(Result::ok).collect();
    dirs.sort_by_key(|e| e.file_name());

    for entry in dirs {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        let ps_type = read_str(&path.join("type")).unwrap_or_default();

        if ps_type == "Battery" && is_system_battery(&name, &path) && battery.is_none() {
            battery = Some(read_battery(&path));
        } else if ps_type == "Mains" {
            let online = read_u64(&path.join("online")).unwrap_or(0) == 1;
            ac_connected = Some(ac_connected.unwrap_or(false) || online);
        } else if name.to_ascii_lowercase().contains("ucsi") && ps_type == "USB" {
            let online = read_u64(&path.join("online")).unwrap_or(0) == 1;
            if online {
                usb_pd = true;
                ac_connected = Some(true);
            }
        }
    }

    let adapter = ac_connected.map(|connected| AdapterInfo {
        connected,
        wattage_w: None,
        expected_wattage_w: None,
        usb_pd: usb_pd.then_some(true),
    });

    (battery, adapter)
}

pub fn is_system_battery(name: &str, path: &Path) -> bool {
    let lower = name.to_ascii_lowercase();
    if lower.contains("controller")
        || lower.contains("hidpp")
        || lower.contains("wacom")
        || lower.contains("mouse")
        || lower.contains("keyboard")
        || lower.contains("ucsi")
    {
        return false;
    }
    if let Some(scope) = read_str(&path.join("scope"))
        && scope.eq_ignore_ascii_case("device")
    {
        return false;
    }
    true
}

fn read_battery(dir: &Path) -> BatteryInfo {
    let present = read_u64(&dir.join("present")).unwrap_or(1) == 1;
    let manufacturer = read_str(&dir.join("manufacturer"));
    let chemistry = read_str(&dir.join("technology"));
    let cycle_count = read_u64(&dir.join("cycle_count")).and_then(|v| u32::try_from(v).ok());
    let charge_percent = read_u64(&dir.join("capacity")).map(|v| v.min(100) as f32);
    let status = read_str(&dir.join("status"))
        .map(|s| s.to_ascii_lowercase().replace(' ', "_"))
        .unwrap_or_else(|| "unknown".to_string());

    let voltage_uv = read_u64(&dir.join("voltage_now"));
    let voltage_design_uv = read_u64(&dir.join("voltage_min_design")).or(voltage_uv);
    let voltage_mv = voltage_uv.and_then(|uv| u32::try_from(uv / 1000).ok());

    let energy_design_uwh = read_u64(&dir.join("energy_full_design"));
    let energy_full_uwh = read_u64(&dir.join("energy_full"));
    let charge_design_uah = read_u64(&dir.join("charge_full_design"));
    let charge_full_uah = read_u64(&dir.join("charge_full"));

    let (design_mwh, full_mwh) = compute_mwh(
        energy_design_uwh,
        energy_full_uwh,
        charge_design_uah,
        charge_full_uah,
        voltage_design_uv,
    );

    let health_percent = match (full_mwh, design_mwh) {
        (Some(full), Some(design)) if design > 0 => {
            let pct = (f64::from(full) / f64::from(design) * 100.0).clamp(0.0, 120.0);
            Some((pct * 10.0).round() as f32 / 10.0)
        }
        _ => None,
    };

    let power_draw_mw = read_i64(&dir.join("power_now"))
        .map(|uw| (uw / 1000) as i32)
        .or_else(|| {
            let current_ua = read_i64(&dir.join("current_now"))?;
            let v_uv = voltage_uv? as i64;
            Some(((current_ua * v_uv) / 1_000_000_000) as i32)
        });

    BatteryInfo {
        present,
        manufacturer,
        chemistry,
        manufacture_date: None,
        design_capacity_mwh: design_mwh,
        full_charge_capacity_mwh: full_mwh,
        health_percent,
        cycle_count,
        charge_percent,
        status,
        voltage_mv,
        power_draw_mw,
        is_replaceable: None,
    }
}

pub fn compute_mwh(
    energy_design_uwh: Option<u64>,
    energy_full_uwh: Option<u64>,
    charge_design_uah: Option<u64>,
    charge_full_uah: Option<u64>,
    voltage_design_uv: Option<u64>,
) -> (Option<u32>, Option<u32>) {
    if let (Some(ed), Some(ef)) = (energy_design_uwh, energy_full_uwh) {
        return (u32::try_from(ed / 1000).ok(), u32::try_from(ef / 1000).ok());
    }

    if let (Some(cd), Some(cf), Some(v_uv)) =
        (charge_design_uah, charge_full_uah, voltage_design_uv)
    {
        // uAh * uV = pWh -> divide by 1e9 for mWh
        let design_mwh = ((u128::from(cd) * u128::from(v_uv)) / 1_000_000_000) as u64;
        let full_mwh = ((u128::from(cf) * u128::from(v_uv)) / 1_000_000_000) as u64;
        return (u32::try_from(design_mwh).ok(), u32::try_from(full_mwh).ok());
    }

    (None, None)
}

fn read_str(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn read_u64(path: &Path) -> Option<u64> {
    read_str(path)?.parse::<u64>().ok()
}

fn read_i64(path: &Path) -> Option<i64> {
    read_str(path)?.parse::<i64>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_mwh_from_charge_and_voltage_fallback() {
        // 5000 mAh (5_000_000 uAh) @ 11.4 V (11_400_000 uV) = 57,000 mWh
        let (design, full) = compute_mwh(
            None,
            None,
            Some(5_000_000),
            Some(4_500_000),
            Some(11_400_000),
        );
        assert_eq!(design, Some(57_000));
        assert_eq!(full, Some(51_300));
    }

    #[test]
    fn filters_peripheral_device_batteries() {
        assert!(!is_system_battery(
            "ps-controller-battery-8c:41:f2:0c:05:f0",
            Path::new("/nonexistent")
        ));
        assert!(is_system_battery("BAT1", Path::new("/nonexistent")));
    }
}
