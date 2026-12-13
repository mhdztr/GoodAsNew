use crate::schema::SystemReport;

/// Masks a hardware serial number, keeping at most the final 4 characters for identification.
pub fn mask_serial(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= 4 {
        "••••".to_string()
    } else {
        let tail: String = chars[chars.len() - 4..].iter().collect();
        format!("••••-••••-{tail}")
    }
}

/// Masks a MAC address while preserving the final two octets for interface correlation.
pub fn mask_mac(raw: &str) -> String {
    let parts: Vec<&str> = raw.trim().split([':', '-']).collect();
    if parts.len() == 6 {
        format!("XX:XX:XX:XX:{}:{}", parts[4], parts[5])
    } else {
        "XX:XX:XX:XX:XX:XX".to_string()
    }
}

/// Returns a privacy-redacted copy of `report` per `.agents/PRIVACY.md`.
pub fn redact_report(report: &SystemReport) -> SystemReport {
    let mut out = report.clone();
    out.probe_meta.redacted = true;

    if let Some(serial) = out.identity.serial_number.take() {
        out.identity.serial_number = Some(mask_serial(&serial));
    }
    if out.identity.hostname.is_some() {
        out.identity.hostname = Some("[Redacted Host]".to_string());
    }
    for drive in &mut out.storage {
        if let Some(serial) = drive.serial_number.take() {
            drive.serial_number = Some(mask_serial(&serial));
        }
    }
    out.network.mac_addresses = out
        .network
        .mac_addresses
        .iter()
        .map(|m| mask_mac(m))
        .collect();

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{IdentityInfo, NetworkInfo, PrivilegeTier, ProbeMeta, StorageDrive};

    #[test]
    fn masks_serials_macs_and_hostname_without_leaking_originals() {
        let raw_report = SystemReport {
            schema_version: "1.0.0".to_string(),
            collected_at: "2026-12-06T00:00:00Z".to_string(),
            probe_meta: ProbeMeta {
                os_name: "linux".to_string(),
                os_version: "6.12".to_string(),
                architecture: "x86_64".to_string(),
                privilege_tier: PrivilegeTier::Standard,
                scan_duration_ms: 10,
                locked_metrics: vec![],
                redacted: false,
            },
            identity: IdentityInfo {
                manufacturer: Some("Lenovo".to_string()),
                model: Some("ThinkPad T14".to_string()),
                serial_number: Some("PF9SECRET1234".to_string()),
                hostname: Some("zakki-workstation".to_string()),
                ..Default::default()
            },
            battery: None,
            adapter: None,
            storage: vec![StorageDrive {
                device_id: "/dev/nvme0n1".to_string(),
                model: "Samsung PM9A1".to_string(),
                serial_number: Some("S64GNE0R80901C".to_string()),
                firmware: None,
                capacity_bytes: 512_000_000_000,
                protocol: "nvme".to_string(),
                is_removable: Some(true),
                is_soldered: Some(false),
                pcie_gen: Some(4),
                pcie_lanes_current: Some(4),
                pcie_lanes_max: Some(4),
                smart: None,
            }],
            memory: Default::default(),
            expansion_slots: vec![],
            cpu: Default::default(),
            thermals: Default::default(),
            gpus: vec![],
            displays: vec![],
            network: NetworkInfo {
                mac_addresses: vec!["A4:5E:60:C1:4E:12".to_string()],
                ..Default::default()
            },
            security: Default::default(),
            physical_checklist: None,
            fingerprint: None,
        };

        let redacted = redact_report(&raw_report);
        assert!(redacted.probe_meta.redacted);
        let serialized = serde_json::to_string(&redacted).expect("redacted serializes");
        assert!(!serialized.contains("PF9SECRET1234"));
        assert!(!serialized.contains("zakki-workstation"));
        assert!(!serialized.contains("S64GNE0R80901C"));
        assert!(!serialized.contains("A4:5E:60:C1"));
        assert!(serialized.contains("••••-••••-1234"));
        assert!(serialized.contains("XX:XX:XX:XX:4E:12"));
    }
}
