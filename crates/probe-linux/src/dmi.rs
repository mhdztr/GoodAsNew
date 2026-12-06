use std::fs;
use std::io::ErrorKind;

use goodasnew_core::{IdentityInfo, LockedMetric, ParsedSmbios, parse_smbios_table};

pub fn read_trimmed(path: &str) -> Result<Option<String>, ErrorKind> {
    match fs::read_to_string(path) {
        Ok(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() || is_placeholder(trimmed) {
                Ok(None)
            } else {
                Ok(Some(trimmed.to_string()))
            }
        }
        Err(err) => Err(err.kind()),
    }
}

fn is_placeholder(s: &str) -> bool {
    matches!(
        s.to_ascii_lowercase().as_str(),
        "to be filled by o.e.m."
            | "default string"
            | "not specified"
            | "none"
            | "unknown"
            | "system manufacturer"
            | "system product name"
    )
}

pub fn probe_identity_and_smbios(
    locked: &mut Vec<LockedMetric>,
) -> (IdentityInfo, Option<ParsedSmbios>) {
    let mut identity = IdentityInfo {
        manufacturer: read_trimmed("/sys/class/dmi/id/sys_vendor").ok().flatten(),
        model: read_trimmed("/sys/class/dmi/id/product_name")
            .ok()
            .flatten(),
        sku: read_trimmed("/sys/class/dmi/id/product_sku").ok().flatten(),
        board_name: read_trimmed("/sys/class/dmi/id/board_name").ok().flatten(),
        serial_number: None,
        bios_vendor: read_trimmed("/sys/class/dmi/id/bios_vendor").ok().flatten(),
        bios_version: read_trimmed("/sys/class/dmi/id/bios_version")
            .ok()
            .flatten(),
        bios_date: read_trimmed("/sys/class/dmi/id/bios_date").ok().flatten(),
        hostname: read_trimmed("/etc/hostname").ok().flatten(),
    };

    match read_trimmed("/sys/class/dmi/id/product_serial") {
        Ok(serial) => identity.serial_number = serial,
        Err(ErrorKind::PermissionDenied) => locked.push(LockedMetric {
            field_path: "identity.serial_number".to_string(),
            reason: "DMI product_serial requires root privileges".to_string(),
            requires_elevation: true,
        }),
        Err(_) => {}
    }

    let smbios = match fs::read("/sys/firmware/dmi/tables/DMI") {
        Ok(bytes) => {
            let parsed = parse_smbios_table(&bytes);
            if identity.manufacturer.is_none() {
                identity.manufacturer = parsed.identity.manufacturer.clone();
            }
            if identity.model.is_none() {
                identity.model = parsed.identity.model.clone();
            }
            if identity.serial_number.is_none() {
                identity.serial_number = parsed.identity.serial_number.clone();
            }
            if identity.sku.is_none() {
                identity.sku = parsed.identity.sku.clone();
            }
            if identity.board_name.is_none() {
                identity.board_name = parsed.identity.board_name.clone();
            }
            Some(parsed)
        }
        Err(err) => {
            if err.kind() == ErrorKind::PermissionDenied {
                locked.push(LockedMetric {
                    field_path: "memory.slots".to_string(),
                    reason:
                        "Raw SMBIOS table (/sys/firmware/dmi/tables/DMI) requires root privileges"
                            .to_string(),
                    requires_elevation: true,
                });
            }
            None
        }
    };

    (identity, smbios)
}
