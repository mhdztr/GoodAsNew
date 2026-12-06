use std::fs;
use std::path::Path;

use goodasnew_core::SecurityInfo;

pub fn probe_security() -> SecurityInfo {
    let tpm_version = fs::read_to_string("/sys/class/tpm/tpm0/tpm_version_major")
        .ok()
        .map(|v| match v.trim() {
            "2" => "2.0".to_string(),
            "1" => "1.2".to_string(),
            other => other.to_string(),
        });
    let tpm_present = Some(Path::new("/sys/class/tpm/tpm0").exists());

    let secure_boot =
        fs::read("/sys/firmware/efi/efivars/SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c")
            .ok()
            .and_then(|bytes| bytes.get(4).map(|&b| b == 1));

    let disk_encryption_enabled = detect_luks_volumes();

    SecurityInfo {
        secure_boot,
        tpm_present,
        tpm_version,
        disk_encryption_enabled,
        mdm_enrolled: Some(false),
        autopilot_or_dep: Some(false),
        activation_lock: Some(false),
        computrace_active: None,
        bios_password_set: None,
        os_license_status: Some("not_applicable".to_string()),
    }
}

fn detect_luks_volumes() -> Option<bool> {
    let entries = fs::read_dir("/sys/block").ok()?;
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("dm-")
            && let Ok(uuid) = fs::read_to_string(entry.path().join("dm/uuid"))
            && uuid.trim().starts_with("CRYPT-LUKS")
        {
            return Some(true);
        }
    }
    Some(false)
}
