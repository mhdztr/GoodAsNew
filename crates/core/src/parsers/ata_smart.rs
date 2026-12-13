//! Zero-unsafe parser for the 512-byte ATA/SATA SMART READ DATA (`0xB0 / 0xD0`) table.

use crate::schema::{RawSmartAttr, SmartHealth};

/// Decodes a 512-byte ATA SMART READ DATA buffer into `SmartHealth`.
///
/// Attribute entries begin at byte offset `2`, with up to 30 entries of 12 bytes each:
/// - `[0]` attribute ID (`0` = unused)
/// - `[1..3]` status flags (little-endian)
/// - `[3]` current normalized value (0–253)
/// - `[4]` worst normalized value
/// - `[5..11]` 6-byte little-endian raw value
/// - `[11]` reserved
pub fn decode_ata_smart_data(buf: &[u8]) -> Option<SmartHealth> {
    if buf.len() < 362 {
        return None;
    }

    let mut remaining_life_percent: Option<u8> = None;
    let mut temperature_c: Option<i16> = None;
    let mut power_on_hours: Option<u64> = None;
    let mut power_cycles: Option<u64> = None;
    let mut total_bytes_written: Option<u64> = None;
    let mut reallocated_sectors: Option<u64> = None;
    let mut pending_sectors: Option<u64> = None;
    let mut media_errors: u64 = 0;
    let mut has_any_attr = false;
    let mut raw_attributes = Vec::new();

    for i in 0..30 {
        let off = 2 + i * 12;
        let id = buf[off];
        if id == 0 {
            continue;
        }
        has_any_attr = true;

        let current = buf[off + 3];
        let raw_bytes = &buf[off + 5..off + 11];
        let mut raw_val: u64 = 0;
        for (idx, &b) in raw_bytes.iter().enumerate() {
            raw_val |= u64::from(b) << (idx * 8);
        }

        let name = match id {
            5 => "Reallocated_Sector_Ct",
            9 => "Power_On_Hours",
            12 => "Power_Cycle_Count",
            177 => "Wear_Leveling_Count",
            190 => "Airflow_Temperature_Cel",
            194 => "Temperature_Celsius",
            197 => "Current_Pending_Sector",
            198 => "Offline_Uncorrectable",
            231 => "SSD_Life_Left",
            233 => "Media_Wearout_Indicator",
            241 => "Total_LBAs_Written",
            _ => "SMART_Attr",
        };

        if matches!(
            id,
            5 | 9 | 12 | 177 | 190 | 194 | 197 | 198 | 231 | 233 | 241
        ) {
            raw_attributes.push(RawSmartAttr {
                id,
                name: name.to_string(),
                raw_value: raw_val,
                normalized: Some(current),
                threshold: None,
            });
        }

        match id {
            5 => {
                let count = raw_val & 0xFFFF_FFFF;
                reallocated_sectors = Some(count);
                media_errors = media_errors.saturating_add(count);
            }
            197 => {
                let count = raw_val & 0xFFFF_FFFF;
                pending_sectors = Some(count);
                media_errors = media_errors.saturating_add(count);
            }
            198 => {
                media_errors = media_errors.saturating_add(raw_val & 0xFFFF_FFFF);
            }
            9 => {
                power_on_hours = Some(raw_val & 0xFFFF_FFFF);
            }
            12 => {
                power_cycles = Some(raw_val & 0xFFFF_FFFF);
            }
            177 | 231 | 233 => {
                // Normalized value 1..=100 indicates remaining SSD endurance %
                if (1..=100).contains(&current) && remaining_life_percent.is_none() {
                    remaining_life_percent = Some(current);
                }
            }
            194 | 190 => {
                let c = i16::from(raw_bytes[0]);
                if (5..=110).contains(&c) && (id == 194 || temperature_c.is_none()) {
                    temperature_c = Some(c);
                }
            }
            241 => {
                // Standard 512-byte LBA units written
                total_bytes_written = Some(raw_val.saturating_mul(512));
            }
            _ => {}
        }
    }

    if !has_any_attr {
        return None;
    }

    let percentage_used = remaining_life_percent.map(|life| 100u8.saturating_sub(life));
    let passed = media_errors == 0 && remaining_life_percent.is_none_or(|l| l > 10);

    Some(SmartHealth {
        passed: Some(passed),
        remaining_life_percent,
        percentage_used,
        available_spare_percent: None,
        temperature_c,
        power_on_hours,
        power_cycles,
        unsafe_shutdowns: None,
        total_bytes_written,
        media_errors: Some(media_errors),
        reallocated_sectors,
        pending_sectors,
        critical_warning_flags: None,
        raw_attributes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put_attr(buf: &mut [u8], slot: usize, id: u8, current: u8, raw: u64) {
        let off = 2 + slot * 12;
        buf[off] = id;
        buf[off + 3] = current;
        buf[off + 4] = current;
        for b in 0..6 {
            buf[off + 5 + b] = ((raw >> (b * 8)) & 0xFF) as u8;
        }
    }

    #[test]
    fn decodes_healthy_and_failing_sata_smart_tables() {
        let mut buf = [0u8; 512];
        put_attr(&mut buf, 0, 5, 100, 0); // Reallocated_Sector_Ct = 0
        put_attr(&mut buf, 1, 9, 99, 1420); // Power_On_Hours = 1420
        put_attr(&mut buf, 2, 12, 99, 310); // Power_Cycle_Count = 310
        put_attr(&mut buf, 3, 194, 62, 38); // Temperature = 38C
        put_attr(&mut buf, 4, 231, 91, 9); // SSD_Life_Left = 91%
        put_attr(&mut buf, 5, 241, 100, 20_000_000); // LBAs written

        let healthy = decode_ata_smart_data(&buf).expect("valid ATA SMART table");
        assert_eq!(healthy.passed, Some(true));
        assert_eq!(healthy.remaining_life_percent, Some(91));
        assert_eq!(healthy.percentage_used, Some(9));
        assert_eq!(healthy.temperature_c, Some(38));
        assert_eq!(healthy.power_on_hours, Some(1420));
        assert_eq!(healthy.media_errors, Some(0));
        assert_eq!(healthy.total_bytes_written, Some(20_000_000 * 512));

        // Now inject 4 reallocated + 2 pending sectors
        put_attr(&mut buf, 0, 5, 80, 4);
        put_attr(&mut buf, 6, 197, 90, 2);
        let failing = decode_ata_smart_data(&buf).expect("failing table parses");
        assert_eq!(failing.passed, Some(false));
        assert_eq!(failing.media_errors, Some(6));
    }

    #[test]
    fn rejects_short_or_empty_ata_buffer() {
        assert!(decode_ata_smart_data(&[0u8; 100]).is_none());
        assert!(decode_ata_smart_data(&[0u8; 512]).is_none());
    }
}
