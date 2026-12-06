use thiserror::Error;

/// Decoded EDID 1.3/1.4 display metadata (crucial for spotting swapped LCD panels).
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedEdid {
    pub manufacturer_code: String,
    pub panel_model_id: Option<String>,
    pub resolution_px: Option<(u32, u32)>,
    pub refresh_hz: Option<f32>,
    pub diagonal_inches: Option<f32>,
    pub bit_depth: Option<u8>,
}

/// Errors emitted while validating a raw EDID blob.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum EdidError {
    #[error("EDID buffer too short ({0} bytes, need at least 128)")]
    TooShort(usize),
    #[error("invalid EDID magic header")]
    InvalidHeader,
    #[error("invalid EDID checksum (sum mod 256 was {0}, expected 0)")]
    InvalidChecksum(u8),
}

const EDID_HEADER: [u8; 8] = [0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00];

/// Parses the base 128-byte EDID block (with bounds & checksum validation).
pub fn parse_edid(raw: &[u8]) -> Result<ParsedEdid, EdidError> {
    if raw.len() < 128 {
        return Err(EdidError::TooShort(raw.len()));
    }
    if raw[0..8] != EDID_HEADER {
        return Err(EdidError::InvalidHeader);
    }
    let checksum: u8 = raw[..128].iter().fold(0u8, |acc, &b| acc.wrapping_add(b));
    if checksum != 0 {
        return Err(EdidError::InvalidChecksum(checksum));
    }

    let manufacturer_code = decode_pnp_id(raw[8], raw[9]);
    let bit_depth = decode_bit_depth(raw[18], raw[19], raw[20]);
    let diagonal_inches = decode_diagonal_inches(raw[21], raw[22]);

    let (resolution_px, refresh_hz) = parse_preferred_timing(&raw[54..72]);
    let panel_model_id = extract_panel_text(&raw[54..126]);

    Ok(ParsedEdid {
        manufacturer_code,
        panel_model_id,
        resolution_px,
        refresh_hz,
        diagonal_inches,
        bit_depth,
    })
}

fn decode_pnp_id(b0: u8, b1: u8) -> String {
    let word = u16::from_be_bytes([b0, b1]);
    let c1 = (((word >> 10) & 0x1F) as u8).saturating_add(b'A' - 1) as char;
    let c2 = (((word >> 5) & 0x1F) as u8).saturating_add(b'A' - 1) as char;
    let c3 = ((word & 0x1F) as u8).saturating_add(b'A' - 1) as char;
    format!("{c1}{c2}{c3}")
}

fn decode_bit_depth(edid_ver: u8, edid_rev: u8, video_input: u8) -> Option<u8> {
    // Bit 7 = digital input; EDID 1.4+ encodes bits-per-primary in bits 6..4.
    if (edid_ver > 1 || (edid_ver == 1 && edid_rev >= 4)) && (video_input & 0x80) != 0 {
        match (video_input >> 4) & 0x07 {
            1 => Some(6),
            2 => Some(8),
            3 => Some(10),
            4 => Some(12),
            5 => Some(14),
            6 => Some(16),
            _ => None,
        }
    } else {
        None
    }
}

fn decode_diagonal_inches(width_cm: u8, height_cm: u8) -> Option<f32> {
    if width_cm == 0 || height_cm == 0 {
        return None;
    }
    let diag_cm = (f32::from(width_cm).powi(2) + f32::from(height_cm).powi(2)).sqrt();
    Some((diag_cm / 2.54 * 10.0).round() / 10.0)
}

fn parse_preferred_timing(dtd: &[u8]) -> (Option<(u32, u32)>, Option<f32>) {
    let pixel_clock_10khz = u16::from_le_bytes([dtd[0], dtd[1]]);
    if pixel_clock_10khz == 0 {
        return (None, None);
    }

    let h_active = u32::from(dtd[2]) | (u32::from(dtd[4] >> 4) << 8);
    let h_blank = u32::from(dtd[3]) | (u32::from(dtd[4] & 0x0F) << 8);
    let v_active = u32::from(dtd[5]) | (u32::from(dtd[7] >> 4) << 8);
    let v_blank = u32::from(dtd[6]) | (u32::from(dtd[7] & 0x0F) << 8);

    if h_active == 0 || v_active == 0 {
        return (None, None);
    }

    let h_total = h_active + h_blank;
    let v_total = v_active + v_blank;
    let refresh = if h_total > 0 && v_total > 0 {
        let hz = (f64::from(pixel_clock_10khz) * 10_000.0) / f64::from(h_total * v_total);
        Some((hz as f32 * 10.0).round() / 10.0)
    } else {
        None
    };

    (Some((h_active, v_active)), refresh)
}

fn extract_panel_text(descriptors: &[u8]) -> Option<String> {
    let mut name_fc: Option<String> = None;
    let mut ascii_fe: Option<String> = None;

    for chunk in descriptors.as_chunks::<18>().0 {
        if chunk[0] == 0 && chunk[1] == 0 && chunk[2] == 0 {
            let tag = chunk[3];
            if tag == 0xFC || tag == 0xFE {
                let text = std::str::from_utf8(&chunk[5..18])
                    .unwrap_or("")
                    .trim_matches(['\n', '\r', ' ', '\0']);
                if !text.is_empty() {
                    if tag == 0xFC && name_fc.is_none() {
                        name_fc = Some(text.to_string());
                    } else if tag == 0xFE && ascii_fe.is_none() {
                        ascii_fe = Some(text.to_string());
                    }
                }
            }
        }
    }

    name_fc.or(ascii_fe)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_valid_edid(panel_id: &str) -> [u8; 128] {
        let mut edid = [0u8; 128];
        edid[0..8].copy_from_slice(&EDID_HEADER);
        // "AUO" -> A=1, U=21, O=15 -> (1<<10)|(21<<5)|15 = 0x06AF
        edid[8..10].copy_from_slice(&0x06AFu16.to_be_bytes());
        edid[18] = 1; // EDID 1.4
        edid[19] = 4;
        edid[20] = 0xA5; // Digital, 8-bit primary (0b010 << 4)
        edid[21] = 31; // ~31 cm
        edid[22] = 17; // ~17 cm (~14.0")

        // DTD 1: 1920x1080 @ 60Hz (pixel clock 148.5 MHz = 14850 * 10kHz, htotal=2200, vtotal=1125)
        let dtd = &mut edid[54..72];
        dtd[0..2].copy_from_slice(&14850u16.to_le_bytes());
        dtd[2] = (1920 & 0xFF) as u8;
        dtd[3] = (280 & 0xFF) as u8;
        dtd[4] = (((1920 >> 8) as u8) << 4) | ((280 >> 8) as u8);
        dtd[5] = (1080 & 0xFF) as u8;
        dtd[6] = (45 & 0xFF) as u8;
        dtd[7] = (((1080 >> 8) as u8) << 4) | ((45 >> 8) as u8);

        // Descriptor 2: Monitor name / panel string (0xFE)
        let desc2 = &mut edid[72..90];
        desc2[3] = 0xFE;
        let bytes = panel_id.as_bytes();
        let copy_len = bytes.len().min(13);
        desc2[5..5 + copy_len].copy_from_slice(&bytes[..copy_len]);
        if copy_len < 13 {
            desc2[5 + copy_len] = b'\n';
        }

        let sum: u8 = edid[..127].iter().fold(0u8, |acc, &b| acc.wrapping_add(b));
        edid[127] = 0u8.wrapping_sub(sum);
        edid
    }

    #[test]
    fn parses_valid_128_byte_edid() {
        let edid = build_valid_edid("B140HAN01.3");
        let parsed = parse_edid(&edid).expect("valid EDID should parse");
        assert_eq!(parsed.manufacturer_code, "AUO");
        assert_eq!(parsed.panel_model_id.as_deref(), Some("B140HAN01.3"));
        assert_eq!(parsed.resolution_px, Some((1920, 1080)));
        assert_eq!(parsed.bit_depth, Some(8));
        assert_eq!(parsed.diagonal_inches, Some(13.9));
        assert!((parsed.refresh_hz.unwrap_or(0.0) - 60.0).abs() < 0.2);
    }

    #[test]
    fn rejects_invalid_or_short_edid() {
        assert_eq!(parse_edid(&[0u8; 32]), Err(EdidError::TooShort(32)));
        assert_eq!(parse_edid(&[0u8; 128]), Err(EdidError::InvalidHeader));

        let mut bad_sum = build_valid_edid("B140HAN01.3");
        bad_sum[127] = bad_sum[127].wrapping_add(1);
        assert_eq!(parse_edid(&bad_sum), Err(EdidError::InvalidChecksum(1)));
    }
}
