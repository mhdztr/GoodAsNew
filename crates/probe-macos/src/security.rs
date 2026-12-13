#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use goodasnew_core::SecurityInfo;

#[cfg(target_os = "macos")]
pub fn probe_security(activation_lock: Option<bool>) -> SecurityInfo {
    use std::process::Command;

    let run = |cmd: &str, args: &[&str]| -> String {
        Command::new(cmd)
            .args(args)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
            .unwrap_or_default()
    };

    let profiles_out = run("profiles", &["status", "-type", "enrollment"]);
    let (mdm_enrolled, dep_enrolled) = parse_profiles_enrollment(&profiles_out);
    let fde_out = run("fdesetup", &["status"]);
    let filevault_on = parse_filevault_status(&fde_out);
    let fw_out = run("firmwarepasswd", &["-check"]);
    let bios_password_set = parse_firmware_passwd(&fw_out);
    let bios_lock_source = bios_password_set.map(|_| "firmwarepasswd".to_string());

    SecurityInfo {
        secure_boot: Some(true),
        tpm_present: Some(true),
        tpm_version: Some("Apple Secure Enclave".to_string()),
        disk_encryption_enabled: filevault_on,
        mdm_enrolled,
        autopilot_or_dep: dep_enrolled,
        activation_lock,
        computrace_active: Some(false),
        bios_password_set,
        bios_lock_source,
        os_license_status: Some("not_applicable".to_string()),
    }
}

#[cfg(not(target_os = "macos"))]
pub fn probe_security(activation_lock: Option<bool>) -> SecurityInfo {
    SecurityInfo {
        activation_lock,
        ..Default::default()
    }
}

pub fn parse_profiles_enrollment(raw: &str) -> (Option<bool>, Option<bool>) {
    if raw.trim().is_empty() {
        return (None, None);
    }
    let lower = raw.to_ascii_lowercase();
    let dep = if lower.contains("enrolled via dep: yes") {
        Some(true)
    } else if lower.contains("enrolled via dep: no") {
        Some(false)
    } else {
        None
    };

    let mdm = if lower.contains("mdm enrollment: yes") {
        Some(true)
    } else if lower.contains("mdm enrollment: no") {
        Some(false)
    } else {
        None
    };

    (mdm, dep)
}

pub fn parse_filevault_status(raw: &str) -> Option<bool> {
    let lower = raw.to_ascii_lowercase();
    if lower.contains("filevault is on") {
        Some(true)
    } else if lower.contains("filevault is off") {
        Some(false)
    } else {
        None
    }
}

pub fn parse_firmware_passwd(raw: &str) -> Option<bool> {
    let lower = raw.to_ascii_lowercase();
    if lower.contains("password enabled: yes") {
        Some(true)
    } else if lower.contains("password enabled: no") {
        Some(false)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_dep_and_mdm_enrollment_vs_clean_mac() {
        let corp = "Enrolled via DEP: Yes\nMDM enrollment: Yes (User Approved)\n";
        assert_eq!(parse_profiles_enrollment(corp), (Some(true), Some(true)));

        let clean = "Enrolled via DEP: No\nMDM enrollment: No\n";
        assert_eq!(parse_profiles_enrollment(clean), (Some(false), Some(false)));
        assert_eq!(parse_filevault_status("FileVault is On.\n"), Some(true));
        assert_eq!(parse_firmware_passwd("Password Enabled: Yes\n"), Some(true));
        assert_eq!(parse_firmware_passwd("Password Enabled: No\n"), Some(false));
    }
}
