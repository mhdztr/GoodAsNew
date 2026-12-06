use std::collections::HashMap;
use std::fs;

/// Lightweight in-memory PCI vendor & device lookup parsed from `pci.ids`.
#[derive(Debug, Default)]
pub struct PciIdsDb {
    vendors: HashMap<String, String>,
    devices: HashMap<(String, String), String>,
}

impl PciIdsDb {
    pub fn load_system() -> Self {
        for path in ["/usr/share/hwdata/pci.ids", "/usr/share/misc/pci.ids"] {
            if let Ok(contents) = fs::read_to_string(path) {
                return Self::parse(&contents);
            }
        }
        Self::default()
    }

    pub fn parse(raw: &str) -> Self {
        let mut vendors = HashMap::new();
        let mut devices = HashMap::new();
        let mut current_vendor: Option<String> = None;

        for line in raw.lines() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with("\t\t") {
                continue;
            }
            if let Some(rest) = line.strip_prefix('\t') {
                if let Some(ref vendor) = current_vendor
                    && let Some((dev_id, name)) = split_hex_name(rest)
                {
                    devices.insert((vendor.clone(), dev_id), name);
                }
            } else if let Some((vendor_id, name)) = split_hex_name(line) {
                vendors.insert(vendor_id.clone(), name);
                current_vendor = Some(vendor_id);
            } else {
                current_vendor = None;
            }
        }

        Self { vendors, devices }
    }

    pub fn vendor_name(&self, vendor_hex: &str) -> Option<&str> {
        let key = normalize_hex(vendor_hex);
        self.vendors.get(&key).map(String::as_str)
    }

    pub fn describe(&self, vendor_hex: &str, device_hex: &str) -> String {
        let v = normalize_hex(vendor_hex);
        let d = normalize_hex(device_hex);
        if let Some(dev_name) = self.devices.get(&(v.clone(), d.clone())) {
            if let Some(v_name) = self.vendors.get(&v) {
                return format!("{v_name} {dev_name}");
            }
            return dev_name.clone();
        }
        if let Some(v_name) = self.vendors.get(&v) {
            return format!("{v_name} [{v}:{d}]");
        }
        format!("PCI [{v}:{d}]")
    }
}

pub fn normalize_hex(raw: &str) -> String {
    raw.trim()
        .trim_start_matches("0x")
        .trim_start_matches("0X")
        .to_ascii_lowercase()
}

fn split_hex_name(line: &str) -> Option<(String, String)> {
    let mut parts = line.splitn(2, char::is_whitespace);
    let id = parts.next()?.trim();
    if id.len() != 4 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let name = parts.next()?.trim();
    if name.is_empty() {
        return None;
    }
    Some((id.to_ascii_lowercase(), name.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pci_ids_and_resolves_vendor_device() {
        let sample = "\
# comment
10de  NVIDIA Corporation
\t25a5  GA107M [GeForce RTX 2050]
\t\t1043 1234  Subsystem
8086  Intel Corporation
\t43f0  Wi-Fi 6 AX201
";
        let db = PciIdsDb::parse(sample);
        assert_eq!(
            db.describe("0x10de", "0x25a5"),
            "NVIDIA Corporation GA107M [GeForce RTX 2050]"
        );
        assert_eq!(db.vendor_name("0x8086"), Some("Intel Corporation"));
    }
}
