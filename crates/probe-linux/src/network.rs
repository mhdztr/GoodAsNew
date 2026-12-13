use std::fs;
use std::path::Path;

use goodasnew_core::NetworkInfo;

use crate::pci::PciIdsDb;

pub fn probe_network(pci: &PciIdsDb) -> NetworkInfo {
    let mut info = NetworkInfo::default();
    let Ok(entries) = fs::read_dir("/sys/class/net") else {
        return info;
    };

    let mut dirs: Vec<_> = entries.filter_map(Result::ok).collect();
    dirs.sort_by_key(|e| e.file_name());

    for entry in dirs {
        let path = entry.path();
        let dev_dir = path.join("device");
        // Ignore virtual interfaces (`lo`, `docker0`, `veth*`, `br-*`, etc.)
        if !dev_dir.exists() {
            continue;
        }

        if let Some(mac) = read_str(&path.join("address"))
            && mac != "00:00:00:00:00:00"
        {
            info.mac_addresses.push(mac);
        }

        let driver = fs::read_link(dev_dir.join("driver"))
            .ok()
            .and_then(|p| p.file_name().map(|f| f.to_string_lossy().to_string()));
        let hw_desc = match (
            read_str(&dev_dir.join("vendor")),
            read_str(&dev_dir.join("device")),
        ) {
            (Some(v), Some(d)) => Some(pci.describe(&v, &d)),
            _ => driver.clone(),
        };

        let is_wifi = path.join("wireless").exists() || path.join("phy80211").exists();
        if is_wifi && info.wifi_adapter.is_none() {
            info.wifi_standard = hw_desc
                .as_deref()
                .and_then(infer_wifi_standard)
                .map(str::to_string);
            info.wifi_adapter = hw_desc;
        } else if !is_wifi && info.ethernet_adapter.is_none() {
            info.ethernet_adapter = hw_desc;
        }
    }

    if let Ok(wireless) = fs::read_to_string("/proc/net/wireless") {
        info.wifi_rssi_dbm = parse_proc_net_wireless_rssi(&wireless);
    }
    info.bluetooth_healthy = detect_bluetooth_health();

    info
}

pub fn parse_proc_net_wireless_rssi(raw: &str) -> Option<i32> {
    for line in raw.lines().skip(2) {
        let Some((_, rest)) = line.split_once(':') else {
            continue;
        };
        let cols: Vec<&str> = rest.split_whitespace().collect();
        // Columns: status, link_quality, signal_level (dBm or 0..255), noise_level
        if cols.len() >= 3 {
            let raw_sig = cols[2].trim_end_matches('.');
            if let Ok(val) = raw_sig.parse::<i32>() {
                let dbm = if val > 0 { val - 256 } else { val };
                if (-110..=-10).contains(&dbm) {
                    return Some(dbm);
                }
            }
        }
    }
    None
}

fn detect_bluetooth_health() -> Option<bool> {
    let bt_dir = Path::new("/sys/class/bluetooth");
    let Ok(entries) = fs::read_dir(bt_dir) else {
        return None;
    };
    let has_hci = entries
        .filter_map(Result::ok)
        .any(|e| e.file_name().to_string_lossy().starts_with("hci"));
    if !has_hci {
        return None;
    }

    // Check if Bluetooth rfkill is hard-blocked
    if let Ok(rfkills) = fs::read_dir("/sys/class/rfkill") {
        for entry in rfkills.filter_map(Result::ok) {
            let p = entry.path();
            if read_str(&p.join("type")).as_deref() == Some("bluetooth")
                && read_str(&p.join("hard")).as_deref() == Some("1")
            {
                return Some(false);
            }
        }
    }

    Some(true)
}

fn infer_wifi_standard(name: &str) -> Option<&'static str> {
    let lower = name.to_ascii_lowercase();
    if lower.contains("wi-fi 7") || lower.contains("be200") {
        Some("Wi-Fi 7")
    } else if lower.contains("6e") || lower.contains("ax210") || lower.contains("ax211") {
        Some("Wi-Fi 6E")
    } else if lower.contains("wi-fi 6") || lower.contains("ax20") || lower.contains("mt792") {
        Some("Wi-Fi 6")
    } else if lower.contains("ac") || lower.contains("8822") {
        Some("Wi-Fi 5")
    } else {
        None
    }
}

fn read_str(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_proc_net_wireless_rssi_dbm() {
        let sample = "\
Inter-| sta-|   Quality        |   Discarded packets               | Missed | WE
 face | tus | link level noise |  nwid  crypt   frag  retry   misc | beacon | 22
 wlp2s0: 0000   58.  -52.  -256        0      0      0      0      0        0\n";
        assert_eq!(parse_proc_net_wireless_rssi(sample), Some(-52));
    }
}
