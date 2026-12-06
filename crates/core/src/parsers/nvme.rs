use crate::schema::SmartHealth;

/// Decodes a standard 512-byte NVMe SMART / Health Information Log Page (LID 0x02).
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

fn read_u128_le(slice: &[u8]) -> u128 {
    let mut arr = [0u8; 16];
    arr.copy_from_slice(&slice[..16]);
    u128::from_le_bytes(arr)
}

#[cfg(test)]
mod tests {
    use super::*;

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
