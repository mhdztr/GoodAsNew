use std::fs;
use std::path::Path;

use goodasnew_core::{LockedMetric, SmartHealth, StorageDrive};

pub fn probe_storage(locked: &mut Vec<LockedMetric>) -> Vec<StorageDrive> {
    let base = Path::new("/sys/block");
    let Ok(entries) = fs::read_dir(base) else {
        return Vec::new();
    };

    let mut devs: Vec<_> = entries.filter_map(Result::ok).collect();
    devs.sort_by_key(|e| e.file_name());

    let mut drives = Vec::new();
    for entry in devs {
        let dev_name = entry.file_name().to_string_lossy().to_string();
        if should_skip_block(&dev_name) {
            continue;
        }
        let path = entry.path();
        let sectors = read_u64(&path.join("size")).unwrap_or(0);
        if sectors == 0 {
            continue;
        }
        let capacity_bytes = sectors.saturating_mul(512);
        let is_removable = read_u64(&path.join("removable")).map(|v| v == 1);
        let dev_dir = path.join("device");

        let model = read_str(&dev_dir.join("model")).unwrap_or_else(|| dev_name.clone());
        let serial_number = read_str(&dev_dir.join("serial"));
        let firmware =
            read_str(&dev_dir.join("firmware_rev")).or_else(|| read_str(&dev_dir.join("rev")));

        let protocol = if dev_name.starts_with("nvme") {
            "nvme"
        } else if dev_name.starts_with("mmcblk") {
            "emmc"
        } else {
            "sata"
        };

        let (pcie_gen, pcie_lanes_current, pcie_lanes_max) = if protocol == "nvme" {
            read_nvme_pcie_link(&dev_dir)
        } else {
            (None, None, None)
        };

        let tier1_temp = read_hwmon_temp(&dev_dir);
        let smart = if protocol == "nvme" {
            probe_nvme_smart(&dev_name, tier1_temp, locked)
        } else {
            tier1_temp.map(|t| SmartHealth {
                temperature_c: Some(t),
                ..Default::default()
            })
        };

        drives.push(StorageDrive {
            device_id: format!("/dev/{dev_name}"),
            model,
            serial_number,
            firmware,
            capacity_bytes,
            protocol: protocol.to_string(),
            is_removable: is_removable.map(|r| !r),
            is_soldered: (protocol == "emmc").then_some(true),
            pcie_gen,
            pcie_lanes_current,
            pcie_lanes_max,
            smart,
        });
    }

    drives
}

fn should_skip_block(name: &str) -> bool {
    name.starts_with("loop")
        || name.starts_with("ram")
        || name.starts_with("zram")
        || name.starts_with("dm-")
        || name.starts_with("sr")
        || name.starts_with("fd")
        || name.starts_with("md")
}

fn read_nvme_pcie_link(dev_dir: &Path) -> (Option<u8>, Option<u8>, Option<u8>) {
    let pci_dir = dev_dir.join("device");
    let cur_speed = read_str(&pci_dir.join("current_link_speed"));
    let pcie_gen = cur_speed.as_deref().and_then(speed_to_pcie_gen);
    let cur_width =
        read_u64(&pci_dir.join("current_link_width")).and_then(|v| u8::try_from(v).ok());
    let max_width = read_u64(&pci_dir.join("max_link_width")).and_then(|v| u8::try_from(v).ok());
    (pcie_gen, cur_width, max_width)
}

pub fn speed_to_pcie_gen(raw: &str) -> Option<u8> {
    let token = raw.split_whitespace().next()?;
    let gts: f32 = token.parse().ok()?;
    if gts >= 31.0 {
        Some(5)
    } else if gts >= 15.0 {
        Some(4)
    } else if gts >= 7.5 {
        Some(3)
    } else if gts >= 4.5 {
        Some(2)
    } else if gts >= 2.0 {
        Some(1)
    } else {
        None
    }
}

fn read_hwmon_temp(dev_dir: &Path) -> Option<i16> {
    let entries = fs::read_dir(dev_dir).ok()?;
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("hwmon") {
            let candidate = entry.path().join("temp1_input");
            if let Some(milli) = read_u64(&candidate) {
                return i16::try_from(milli / 1000).ok();
            }
            if let Ok(sub) = fs::read_dir(entry.path()) {
                for s in sub.filter_map(Result::ok) {
                    if s.file_name().to_string_lossy().starts_with("hwmon")
                        && let Some(milli) = read_u64(&s.path().join("temp1_input"))
                    {
                        return i16::try_from(milli / 1000).ok();
                    }
                }
            }
        }
    }
    None
}

fn probe_nvme_smart(
    block_name: &str,
    tier1_temp: Option<i16>,
    locked: &mut Vec<LockedMetric>,
) -> Option<SmartHealth> {
    // `/dev/nvme0n1` -> controller `/dev/nvme0`
    let ctrl_name = block_name.split('n').take(2).collect::<Vec<_>>().join("n");
    let ctrl_path = format!("/dev/{ctrl_name}");

    match read_nvme_smart_ioctl(&ctrl_path) {
        Ok(mut smart) => {
            if smart.temperature_c.is_none() {
                smart.temperature_c = tier1_temp;
            }
            Some(smart)
        }
        Err(err) => {
            if err.kind() == std::io::ErrorKind::PermissionDenied {
                locked.push(LockedMetric {
                    field_path: format!("storage.{block_name}.smart"),
                    reason: format!("NVMe SMART ioctl on {ctrl_path} requires root privileges"),
                    requires_elevation: true,
                });
            }
            tier1_temp.map(|t| SmartHealth {
                temperature_c: Some(t),
                ..Default::default()
            })
        }
    }
}

#[cfg(target_os = "linux")]
fn read_nvme_smart_ioctl(ctrl_path: &str) -> std::io::Result<SmartHealth> {
    use std::os::unix::io::AsRawFd;

    #[repr(C)]
    struct NvmePassthruCmd {
        opcode: u8,
        flags: u8,
        rsvd1: u16,
        nsid: u32,
        cdw2: u32,
        cdw3: u32,
        metadata: u64,
        addr: u64,
        metadata_len: u32,
        data_len: u32,
        cdw10: u32,
        cdw11: u32,
        cdw12: u32,
        cdw13: u32,
        cdw14: u32,
        cdw15: u32,
        timeout_ms: u32,
        result: u32,
    }

    const NVME_IOCTL_ADMIN_CMD: libc::Ioctl = 0xC048_4E41u32 as libc::Ioctl;
    let file = fs::File::open(ctrl_path)?;
    let mut log_buf = [0u8; 512];

    // Get Log Page (0x02), LID=0x02 (SMART / Health Information), NUMDL = 127 (128 dwords = 512 bytes)
    let mut cmd = NvmePassthruCmd {
        opcode: 0x02,
        flags: 0,
        rsvd1: 0,
        nsid: 0xFFFF_FFFF,
        cdw2: 0,
        cdw3: 0,
        metadata: 0,
        addr: log_buf.as_mut_ptr() as u64,
        metadata_len: 0,
        data_len: 512,
        cdw10: 0x02 | (127u32 << 16),
        cdw11: 0,
        cdw12: 0,
        cdw13: 0,
        cdw14: 0,
        cdw15: 0,
        timeout_ms: 3000,
        result: 0,
    };

    let ret = unsafe { libc::ioctl(file.as_raw_fd(), NVME_IOCTL_ADMIN_CMD, &mut cmd) };
    if ret != 0 {
        return Err(std::io::Error::last_os_error());
    }

    Ok(decode_nvme_smart_log(&log_buf))
}

#[cfg(not(target_os = "linux"))]
fn read_nvme_smart_ioctl(_ctrl_path: &str) -> std::io::Result<SmartHealth> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "NVMe Linux ioctl only available on Linux",
    ))
}

/// Decodes a standard 512-byte NVMe SMART / Health Information Log Page (LID 0x02).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn decode_nvme_smart_log(buf: &[u8; 512]) -> SmartHealth {
    let critical_warning = buf[0];
    let temp_kelvin = u16::from_le_bytes([buf[1], buf[2]]);
    let temperature_c = (temp_kelvin > 0).then(|| (i32::from(temp_kelvin) - 273) as i16);
    let available_spare = buf[3];
    let percentage_used = buf[5];
    let remaining_life = 100u8.saturating_sub(percentage_used.min(100));

    let data_units_written = read_u128_le(&buf[48..64]);
    // 1 data unit = 1000 * 512 bytes = 512,000 bytes
    let total_bytes_written =
        u64::try_from(data_units_written.saturating_mul(512_000)).unwrap_or(u64::MAX);
    let power_cycles = u64::try_from(read_u128_le(&buf[112..128])).unwrap_or(u64::MAX);
    let power_on_hours = u64::try_from(read_u128_le(&buf[128..144])).unwrap_or(u64::MAX);
    let unsafe_shutdowns = u64::try_from(read_u128_le(&buf[144..160])).unwrap_or(u64::MAX);
    let media_errors = u64::try_from(read_u128_le(&buf[160..176])).unwrap_or(u64::MAX);

    SmartHealth {
        passed: Some(critical_warning == 0),
        remaining_life_percent: Some(remaining_life),
        percentage_used: Some(percentage_used),
        available_spare_percent: Some(available_spare),
        power_on_hours: Some(power_on_hours),
        power_cycles: Some(power_cycles),
        unsafe_shutdowns: Some(unsafe_shutdowns),
        total_bytes_written: Some(total_bytes_written),
        temperature_c,
        critical_warning_flags: Some(critical_warning),
        media_errors: Some(media_errors),
        reallocated_sectors: None,
        pending_sectors: None,
        raw_attributes: Vec::new(),
    }
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn read_u128_le(slice: &[u8]) -> u128 {
    let mut arr = [0u8; 16];
    arr.copy_from_slice(&slice[..16]);
    u128::from_le_bytes(arr)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_pcie_link_speed_strings_to_gen() {
        assert_eq!(speed_to_pcie_gen("16.0 GT/s PCIe"), Some(4));
        assert_eq!(speed_to_pcie_gen("8.0 GT/s PCIe"), Some(3));
        assert_eq!(speed_to_pcie_gen("32.0 GT/s PCIe"), Some(5));
    }

    #[test]
    fn decodes_512_byte_nvme_smart_log() {
        let mut buf = [0u8; 512];
        buf[0] = 0; // no critical warning
        buf[1..3].copy_from_slice(&310u16.to_le_bytes()); // 310 K = 37 C
        buf[3] = 100; // spare
        buf[5] = 7; // 7% used -> 93% remaining
        buf[48..64].copy_from_slice(&20_000_000u128.to_le_bytes()); // 10.24 TBW
        buf[112..128].copy_from_slice(&150u128.to_le_bytes());
        buf[128..144].copy_from_slice(&420u128.to_le_bytes());
        buf[144..160].copy_from_slice(&6u128.to_le_bytes());

        let smart = decode_nvme_smart_log(&buf);
        assert_eq!(smart.passed, Some(true));
        assert_eq!(smart.temperature_c, Some(37));
        assert_eq!(smart.remaining_life_percent, Some(93));
        assert_eq!(smart.power_on_hours, Some(420));
        assert_eq!(smart.unsafe_shutdowns, Some(6));
    }
}
