use std::fs;
use std::path::Path;

use goodasnew_core::{DisplayInfo, GpuInfo, parse_edid};

use crate::pci::PciIdsDb;

pub fn probe_gpus_and_displays(pci: &PciIdsDb) -> (Vec<GpuInfo>, Vec<DisplayInfo>) {
    let mut gpus = Vec::new();
    let mut displays = Vec::new();

    let Ok(entries) = fs::read_dir("/sys/class/drm") else {
        return (gpus, displays);
    };

    let mut dirs: Vec<_> = entries.filter_map(Result::ok).collect();
    dirs.sort_by_key(|e| e.file_name());

    for entry in dirs {
        let name = entry.file_name().to_string_lossy().to_string();
        let path = entry.path();

        if is_base_drm_card(&name) {
            if let Some(gpu) = read_gpu(&path, pci) {
                gpus.push(gpu);
            }
        } else if name.starts_with("card")
            && name.contains('-')
            && let Some(disp) = read_connector(&name, &path)
        {
            displays.push(disp);
        }
    }

    (gpus, displays)
}

fn is_base_drm_card(name: &str) -> bool {
    name.starts_with("card") && !name.contains('-') && name[4..].bytes().all(|b| b.is_ascii_digit())
}

fn read_gpu(card_dir: &Path, pci: &PciIdsDb) -> Option<GpuInfo> {
    let dev_dir = card_dir.join("device");
    let vendor_hex = read_str(&dev_dir.join("vendor"))?;
    let device_hex = read_str(&dev_dir.join("device"))?;
    let name = pci.describe(&vendor_hex, &device_hex);
    let vendor = pci.vendor_name(&vendor_hex).map(str::to_string);

    let driver = fs::read_link(dev_dir.join("driver"))
        .ok()
        .and_then(|p| p.file_name().map(|f| f.to_string_lossy().to_string()));

    let kind = if vendor_hex.eq_ignore_ascii_case("0x10de") || driver.as_deref() == Some("nvidia") {
        "discrete"
    } else {
        "integrated"
    };

    let vram_bytes = read_str(&dev_dir.join("mem_info_vram_total")).and_then(|s| s.parse().ok());
    let pcie_link = match (
        read_str(&dev_dir.join("current_link_speed")),
        read_str(&dev_dir.join("current_link_width")),
    ) {
        (Some(spd), Some(w)) => Some(format!("{spd} x{w}")),
        _ => None,
    };

    Some(GpuInfo {
        name,
        vendor,
        kind: kind.to_string(),
        vram_bytes,
        driver_version: driver.clone(),
        pcie_link,
        healthy: driver.is_some(),
        error_code: None,
        error_message: None,
    })
}

fn read_connector(name: &str, conn_dir: &Path) -> Option<DisplayInfo> {
    let status = read_str(&conn_dir.join("status"))?;
    if status != "connected" {
        return None;
    }

    let is_internal = name.contains("eDP") || name.contains("LVDS") || name.contains("DSI");
    let short_name = name
        .split_once('-')
        .map_or(name, |(_, rest)| rest)
        .to_string();

    if let Ok(edid_bytes) = fs::read(conn_dir.join("edid"))
        && let Ok(parsed) = parse_edid(&edid_bytes)
    {
        return Some(DisplayInfo {
            name: short_name,
            panel_model_id: parsed.panel_model_id,
            manufacturer_code: Some(parsed.manufacturer_code),
            resolution_px: parsed.resolution_px,
            refresh_hz: parsed.refresh_hz,
            diagonal_inches: parsed.diagonal_inches,
            bit_depth: parsed.bit_depth,
            hdr_supported: None,
            is_internal,
        });
    }

    Some(DisplayInfo {
        name: short_name,
        panel_model_id: None,
        manufacturer_code: None,
        resolution_px: None,
        refresh_hz: None,
        diagonal_inches: None,
        bit_depth: None,
        hdr_supported: None,
        is_internal,
    })
}

fn read_str(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}
