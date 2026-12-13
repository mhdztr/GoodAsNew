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
        } else if protocol == "sata" {
            probe_sata_smart(&dev_name, tier1_temp, locked)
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

    use goodasnew_core::decode_nvme_smart_log;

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

fn probe_sata_smart(
    block_name: &str,
    tier1_temp: Option<i16>,
    locked: &mut Vec<LockedMetric>,
) -> Option<SmartHealth> {
    let dev_path = format!("/dev/{block_name}");
    match read_sata_smart_sgio(&dev_path) {
        Ok(Some(mut smart)) => {
            if smart.temperature_c.is_none() {
                smart.temperature_c = tier1_temp;
            }
            Some(smart)
        }
        Ok(None) => tier1_temp.map(|t| SmartHealth {
            temperature_c: Some(t),
            ..Default::default()
        }),
        Err(err) => {
            if err.kind() == std::io::ErrorKind::PermissionDenied {
                locked.push(LockedMetric {
                    field_path: format!("storage.{block_name}.smart"),
                    reason: format!("SATA SMART SG_IO on {dev_path} requires root privileges"),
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
fn read_sata_smart_sgio(dev_path: &str) -> std::io::Result<Option<SmartHealth>> {
    use std::os::unix::io::AsRawFd;

    use goodasnew_core::decode_ata_smart_data;

    #[repr(C)]
    struct SgIoHdr {
        interface_id: i32,
        dxfer_direction: i32,
        cmd_len: u8,
        mx_sb_len: u8,
        iovec_count: u16,
        dxfer_len: u32,
        dxferp: *mut u8,
        cmdp: *mut u8,
        sbp: *mut u8,
        timeout: u32,
        flags: u32,
        pack_id: i32,
        usr_ptr: *mut std::ffi::c_void,
        status: u8,
        masked_status: u8,
        msg_status: u8,
        sb_len_wr: u8,
        host_status: u16,
        driver_status: u16,
        resid: i32,
        duration: u32,
        info: u32,
    }

    const SG_IO: libc::Ioctl = 0x2285 as libc::Ioctl;
    const SG_DXFER_FROM_DEV: i32 = -3;

    let file = fs::File::open(dev_path)?;
    let mut data_buf = [0u8; 512];
    let mut sense_buf = [0u8; 32];

    // SAT ATA PASS-THROUGH (16): opcode 0x85, PIO Data-In (4 << 1), T_DIR=1, BYT_BLOK=1, T_LENGTH=2
    // ATA SMART READ DATA: Features=0xD0, LBA_Mid=0x4F, LBA_High=0xC2, Command=0xB0
    let mut cdb: [u8; 16] = [
        0x85,   // ATA PASS-THROUGH (16)
        4 << 1, // PIO Data-In
        0x0E,   // T_DIR=1 (from dev), BYT_BLOK=1, T_LENGTH=2 (sector count)
        0x00,
        0xD0, // SMART READ DATA feature
        0x00,
        0x01, // 1 sector (512 bytes)
        0x00,
        0x00,
        0x00,
        0x4F, // SMART signature low
        0x00,
        0xC2, // SMART signature high
        0x00,
        0xB0, // ATA SMART command
        0x00,
    ];

    let mut hdr = SgIoHdr {
        interface_id: i32::from(b'S'),
        dxfer_direction: SG_DXFER_FROM_DEV,
        cmd_len: 16,
        mx_sb_len: 32,
        iovec_count: 0,
        dxfer_len: 512,
        dxferp: data_buf.as_mut_ptr(),
        cmdp: cdb.as_mut_ptr(),
        sbp: sense_buf.as_mut_ptr(),
        timeout: 3000,
        flags: 0,
        pack_id: 0,
        usr_ptr: std::ptr::null_mut(),
        status: 0,
        masked_status: 0,
        msg_status: 0,
        sb_len_wr: 0,
        host_status: 0,
        driver_status: 0,
        resid: 0,
        duration: 0,
        info: 0,
    };

    let ret = unsafe { libc::ioctl(file.as_raw_fd(), SG_IO, &mut hdr) };
    if ret != 0 {
        return Err(std::io::Error::last_os_error());
    }
    if hdr.status != 0 && hdr.status != 2 {
        return Ok(None);
    }

    Ok(decode_ata_smart_data(&data_buf))
}

#[cfg(not(target_os = "linux"))]
fn read_sata_smart_sgio(_dev_path: &str) -> std::io::Result<Option<SmartHealth>> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "SATA SG_IO only available on Linux",
    ))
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
}
