use sha2::{Digest, Sha256};

use crate::schema::{ReportFingerprint, SystemReport};

/// Computes a deterministic SHA-256 verification fingerprint over a `SystemReport`.
///
/// The `fingerprint` field itself is zeroed before hashing so repeated calls are idempotent.
/// Hashing the exported (redacted-by-default) payload allows buyers to verify a redacted JSON
/// dossier without ever requiring raw serial numbers.
pub fn compute_fingerprint(report: &SystemReport) -> ReportFingerprint {
    let mut canonical = report.clone();
    canonical.fingerprint = None;

    let bytes = serde_json::to_vec(&canonical).unwrap_or_default();
    let digest = Sha256::digest(&bytes);

    let mut digest_hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(digest_hex, "{byte:02x}");
    }

    let upper = digest_hex.to_ascii_uppercase();
    let short_code = format!("GAN-{}-{}-{}", &upper[0..4], &upper[4..8], &upper[8..12]);

    ReportFingerprint {
        algorithm: "sha256".to_string(),
        short_code,
        digest_hex,
        redacted_payload: report.probe_meta.redacted,
    }
}

/// Returns a cloned `SystemReport` with its `fingerprint` populated.
pub fn attach_fingerprint(report: &SystemReport) -> SystemReport {
    let mut out = report.clone();
    out.fingerprint = Some(compute_fingerprint(report));
    out
}

/// Verifies a `SystemReport` against either its embedded fingerprint or an explicit
/// receipt code (`GAN-XXXX-XXXX-XXXX`) / full hex digest.
pub fn verify_fingerprint(report: &SystemReport, expected: Option<&str>) -> bool {
    let computed = compute_fingerprint(report);

    let target = match expected.map(str::trim).filter(|s| !s.is_empty()) {
        Some(explicit) => explicit,
        None => match report.fingerprint.as_ref() {
            Some(embedded) => embedded.digest_hex.as_str(),
            None => return false,
        },
    };

    if target.eq_ignore_ascii_case(&computed.short_code)
        || target.eq_ignore_ascii_case(&computed.digest_hex)
    {
        return true;
    }

    // Also accept stripped short code without "GAN-" or hyphens
    let norm = |s: &str| {
        s.trim()
            .trim_start_matches("GAN-")
            .trim_start_matches("gan-")
            .replace('-', "")
            .to_ascii_lowercase()
    };
    let n_target = norm(target);
    !n_target.is_empty() && n_target.len() >= 12 && computed.digest_hex.starts_with(&n_target)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load_mint() -> SystemReport {
        let path = format!(
            "{}/../../fixtures/mint_thinkpad_t14.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let raw = std::fs::read_to_string(&path).expect("mint fixture exists");
        serde_json::from_str(&raw).expect("mint fixture parses")
    }

    #[test]
    fn fingerprint_is_deterministic_idempotent_and_detects_tampering() {
        let raw = load_mint();
        let fp1 = compute_fingerprint(&raw);
        assert_eq!(fp1.algorithm, "sha256");
        assert_eq!(fp1.digest_hex.len(), 64);
        assert!(fp1.short_code.starts_with("GAN-"));

        let signed = attach_fingerprint(&raw);
        assert_eq!(compute_fingerprint(&signed), fp1);
        assert!(verify_fingerprint(&signed, None));
        assert!(verify_fingerprint(&signed, Some(&fp1.short_code)));
        assert!(verify_fingerprint(&signed, Some(&fp1.digest_hex)));

        // Tamper with battery health (e.g. seller editing JSON from 95% to 99%)
        let mut tampered = signed.clone();
        if let Some(bat) = tampered.battery.as_mut() {
            bat.health_percent = Some(99.9);
        }
        assert!(!verify_fingerprint(&tampered, None));
        assert!(!verify_fingerprint(&tampered, Some(&fp1.short_code)));
    }
}
