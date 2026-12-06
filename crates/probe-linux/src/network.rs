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

    info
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
