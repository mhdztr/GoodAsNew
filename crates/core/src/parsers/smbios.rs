use crate::schema::{ExpansionSlot, IdentityInfo, MemorySlot};

/// Parsed fields extracted from a raw SMBIOS structure table.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ParsedSmbios {
    pub identity: IdentityInfo,
    pub max_memory_bytes: Option<u64>,
    pub total_memory_slots: Option<u8>,
    pub memory_slots: Vec<MemorySlot>,
    pub expansion_slots: Vec<ExpansionSlot>,
}

/// Walks an SMBIOS structure table (`Type 0, 1, 2, 9, 16, 17`) without unsafe code.
/// Safely stops if the buffer is truncated or malformed.
pub fn parse_smbios_table(raw: &[u8]) -> ParsedSmbios {
    let mut parsed = ParsedSmbios::default();
    let mut offset = 0usize;

    while offset + 4 <= raw.len() {
        let struct_type = raw[offset];
        let length = raw[offset + 1] as usize;
        if length < 4 || offset + length > raw.len() {
            break;
        }

        let formatted = &raw[offset..offset + length];
        let strings_start = offset + length;
        let (strings, next_offset) = extract_strings(&raw[strings_start..]);

        match struct_type {
            0 => parse_type0_bios(formatted, &strings, &mut parsed.identity),
            1 => parse_type1_system(formatted, &strings, &mut parsed.identity),
            2 => parse_type2_board(formatted, &strings, &mut parsed.identity),
            9 => {
                if let Some(slot) = parse_type9_slot(formatted, &strings) {
                    parsed.expansion_slots.push(slot);
                }
            }
            16 => parse_type16_memory_array(formatted, &mut parsed),
            17 => {
                if let Some(slot) = parse_type17_memory_device(formatted, &strings) {
                    parsed.memory_slots.push(slot);
                }
            }
            127 => break, // End-of-table structure
            _ => {}
        }

        if next_offset == 0 {
            break;
        }
        offset = strings_start + next_offset;
    }

    if parsed.total_memory_slots.is_none() && !parsed.memory_slots.is_empty() {
        parsed.total_memory_slots = u8::try_from(parsed.memory_slots.len()).ok();
    }

    parsed
}

fn extract_strings(tail: &[u8]) -> (Vec<&str>, usize) {
    let mut strings = Vec::new();
    let mut pos = 0usize;

    if tail.len() >= 2 && tail[0] == 0 && tail[1] == 0 {
        return (strings, 2);
    }

    while pos < tail.len() {
        if tail[pos] == 0 {
            // Double-null terminates the string section.
            return (strings, pos + 1);
        }
        let Some(rel_end) = tail[pos..].iter().position(|&b| b == 0) else {
            return (strings, 0);
        };
        let s = std::str::from_utf8(&tail[pos..pos + rel_end]).unwrap_or("");
        strings.push(s.trim());
        pos += rel_end + 1;
    }

    (strings, 0)
}

fn get_string(formatted: &[u8], strings: &[&str], field_offset: usize) -> Option<String> {
    let idx = *formatted.get(field_offset)? as usize;
    if idx == 0 {
        return None;
    }
    let s = strings.get(idx - 1)?.trim();
    if s.is_empty() || is_placeholder_string(s) {
        None
    } else {
        Some(s.to_string())
    }
}

fn is_placeholder_string(s: &str) -> bool {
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

fn parse_type0_bios(formatted: &[u8], strings: &[&str], identity: &mut IdentityInfo) {
    if identity.bios_vendor.is_none() {
        identity.bios_vendor = get_string(formatted, strings, 0x04);
    }
    if identity.bios_version.is_none() {
        identity.bios_version = get_string(formatted, strings, 0x05);
    }
    if identity.bios_date.is_none() {
        identity.bios_date = get_string(formatted, strings, 0x08);
    }
}

fn parse_type1_system(formatted: &[u8], strings: &[&str], identity: &mut IdentityInfo) {
    if identity.manufacturer.is_none() {
        identity.manufacturer = get_string(formatted, strings, 0x04);
    }
    if identity.model.is_none() {
        identity.model = get_string(formatted, strings, 0x05);
    }
    if identity.serial_number.is_none() {
        identity.serial_number = get_string(formatted, strings, 0x07);
    }
    if identity.sku.is_none() {
        identity.sku = get_string(formatted, strings, 0x19);
    }
}

fn parse_type2_board(formatted: &[u8], strings: &[&str], identity: &mut IdentityInfo) {
    if identity.board_name.is_none() {
        identity.board_name = get_string(formatted, strings, 0x05);
    }
}

fn parse_type9_slot(formatted: &[u8], strings: &[&str]) -> Option<ExpansionSlot> {
    let name = get_string(formatted, strings, 0x04).unwrap_or_else(|| "System Slot".to_string());
    let slot_type_code = *formatted.get(0x05)?;
    let current_usage = *formatted.get(0x07).unwrap_or(&0x02);

    // SMBIOS 3.x System Slot types (subset most relevant to laptops).
    let slot_type = match slot_type_code {
        0x17..=0x1B | 0x24 | 0x25 | 0x26 => "m2_nvme",
        0x06..=0x16 | 0xA5..=0xBE => "pcie",
        0x20 => "sata_25",
        _ => "other",
    };

    // Current Usage: 0x03 = Available, 0x04 = In use
    let available = current_usage == 0x03;
    let detail = match current_usage {
        0x03 => Some("Available".to_string()),
        0x04 => Some("In use".to_string()),
        _ => Some("Unknown usage".to_string()),
    };

    Some(ExpansionSlot {
        name,
        slot_type: slot_type.to_string(),
        available,
        detail,
    })
}

fn parse_type16_memory_array(formatted: &[u8], parsed: &mut ParsedSmbios) {
    // Only record System Memory (Use == 0x03)
    let use_code = formatted.get(0x05).copied().unwrap_or(0);
    if use_code != 0x03 {
        return;
    }

    if let Some(slots) = formatted.get(0x0D).copied().filter(|&n| n > 0) {
        parsed.total_memory_slots = Some(
            parsed
                .total_memory_slots
                .map_or(slots, |prev| prev.saturating_add(slots)),
        );
    }

    if let Some(bytes) = formatted.get(0x07..0x0B) {
        let kb = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        if kb != 0x8000_0000 && kb > 0 {
            let max_bytes = u64::from(kb) * 1024;
            parsed.max_memory_bytes = Some(
                parsed
                    .max_memory_bytes
                    .map_or(max_bytes, |prev| prev.saturating_add(max_bytes)),
            );
        } else if let Some(ext) = formatted.get(0x0F..0x17) {
            let ext_bytes = u64::from_le_bytes([
                ext[0], ext[1], ext[2], ext[3], ext[4], ext[5], ext[6], ext[7],
            ]);
            if ext_bytes > 0 {
                parsed.max_memory_bytes = Some(
                    parsed
                        .max_memory_bytes
                        .map_or(ext_bytes, |prev| prev.saturating_add(ext_bytes)),
                );
            }
        }
    }
}

fn parse_type17_memory_device(formatted: &[u8], strings: &[&str]) -> Option<MemorySlot> {
    if formatted.len() < 0x15 {
        return None;
    }

    let locator = get_string(formatted, strings, 0x10)
        .or_else(|| get_string(formatted, strings, 0x11))
        .unwrap_or_else(|| "DIMM".to_string());

    let size_raw = u16::from_le_bytes([formatted[0x0C], formatted[0x0D]]);
    let capacity_bytes = if size_raw == 0 || size_raw == 0xFFFF {
        None
    } else if size_raw == 0x7FFF {
        // Extended size field at 0x1C (in MiB, bit 31 cleared)
        formatted.get(0x1C..0x20).and_then(|b| {
            let mib = u32::from_le_bytes([b[0], b[1], b[2], b[3]]) & 0x7FFF_FFFF;
            (mib > 0).then(|| u64::from(mib) * 1024 * 1024)
        })
    } else if size_raw & 0x8000 != 0 {
        let kib = u64::from(size_raw & 0x7FFF);
        Some(kib * 1024)
    } else {
        Some(u64::from(size_raw) * 1024 * 1024)
    };

    let populated = capacity_bytes.is_some_and(|b| b > 0);

    let form_factor = formatted.get(0x0E).copied().and_then(|code| match code {
        0x09 => Some("DIMM".to_string()),
        0x0D => Some("SODIMM".to_string()),
        0x0B | 0x0C => Some("Row of chips".to_string()),
        _ => None,
    });

    let memory_type = formatted.get(0x12).copied().and_then(|code| match code {
        0x18 => Some("DDR3".to_string()),
        0x1A => Some("DDR4".to_string()),
        0x1B => Some("LPDDR".to_string()),
        0x1C => Some("LPDDR2".to_string()),
        0x1D => Some("LPDDR3".to_string()),
        0x1E => Some("LPDDR4".to_string()),
        0x22 => Some("DDR5".to_string()),
        0x23 => Some("LPDDR5".to_string()),
        _ => None,
    });

    let speed_mts = if populated {
        let configured_speed = formatted
            .get(0x20..0x22)
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
            .filter(|&s| s > 0 && s != 0xFFFF);
        let max_speed = formatted
            .get(0x15..0x17)
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
            .filter(|&s| s > 0 && s != 0xFFFF);
        configured_speed.or(max_speed).map(u32::from)
    } else {
        None
    };

    let manufacturer = if populated {
        get_string(formatted, strings, 0x17)
    } else {
        None
    };
    let part_number = if populated {
        get_string(formatted, strings, 0x1A)
    } else {
        None
    };

    Some(MemorySlot {
        locator,
        populated,
        capacity_bytes,
        speed_mts,
        memory_type,
        form_factor,
        manufacturer,
        part_number,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push_structure(buf: &mut Vec<u8>, header_len: u8, stype: u8, body: &[u8], strings: &[&str]) {
        let mut s = vec![stype, header_len, 0x00, 0x00];
        s.extend_from_slice(body);
        s.resize(header_len as usize, 0);
        buf.extend_from_slice(&s);
        if strings.is_empty() {
            buf.extend_from_slice(&[0, 0]);
        } else {
            for item in strings {
                buf.extend_from_slice(item.as_bytes());
                buf.push(0);
            }
            buf.push(0);
        }
    }

    #[test]
    fn parses_valid_smbios_tables_cleanly() {
        let mut raw = Vec::new();

        // Type 0: BIOS (strings: 1=LENOVO, 2=N3QET40W, 3=05/12/2024)
        let mut t0 = vec![0u8; 0x14];
        t0[0] = 1; // vendor at 0x04
        t0[1] = 2; // version at 0x05
        t0[4] = 3; // date at 0x08
        push_structure(
            &mut raw,
            0x18,
            0,
            &t0,
            &["LENOVO", "N3QET40W", "05/12/2024"],
        );

        // Type 1: System (strings: 1=LENOVO, 2=ThinkPad T14 Gen 4, 3=PF499XYZ, 4=LENOVO_MT_21HD)
        let mut t1 = vec![0u8; 0x17];
        t1[0] = 1; // manufacturer at 0x04
        t1[1] = 2; // model at 0x05
        t1[3] = 3; // serial at 0x07
        t1[0x15] = 4; // sku at 0x19
        push_structure(
            &mut raw,
            0x1B,
            1,
            &t1,
            &["LENOVO", "ThinkPad T14 Gen 4", "PF499XYZ", "LENOVO_MT_21HD"],
        );

        // Type 9: Free M.2 Slot
        let t9 = [1u8, 0x24, 0x04, 0x03]; // name=1, M.2 Socket 3, data bus, Available
        push_structure(&mut raw, 0x0D, 9, &t9, &["M.2 WWAN / SSD Slot 2"]);

        // Type 16: System Memory Array (64 GB max, 2 slots)
        let mut t16 = vec![0u8; 0x0B];
        t16[1] = 0x03; // System memory at 0x05
        let max_kb: u32 = 64 * 1024 * 1024;
        t16[3..7].copy_from_slice(&max_kb.to_le_bytes()); // at 0x07
        t16[9] = 2; // 2 slots at 0x0D
        push_structure(&mut raw, 0x0F, 16, &t16, &[]);

        // Type 17 Slot A: 16 GB DDR5-5600 SODIMM SK Hynix
        let mut t17_a = vec![0u8; 0x1E];
        t17_a[0x0C - 4..0x0E - 4].copy_from_slice(&(16384u16).to_le_bytes());
        t17_a[0x0E - 4] = 0x0D; // SODIMM
        t17_a[0x10 - 4] = 1; // locator
        t17_a[0x12 - 4] = 0x22; // DDR5
        t17_a[0x15 - 4..0x17 - 4].copy_from_slice(&(5600u16).to_le_bytes());
        t17_a[0x17 - 4] = 2; // mfr
        t17_a[0x1A - 4] = 3; // part number
        push_structure(
            &mut raw,
            0x22,
            17,
            &t17_a,
            &["DIMM 0", "SK Hynix", "HMCG78AGBSA095N"],
        );

        // Type 17 Slot B: Empty SODIMM
        let mut t17_b = vec![0u8; 0x1E];
        t17_b[0x0E - 4] = 0x0D; // SODIMM
        t17_b[0x10 - 4] = 1;
        push_structure(&mut raw, 0x22, 17, &t17_b, &["DIMM 1"]);

        // End of table (Type 127)
        push_structure(&mut raw, 0x04, 127, &[], &[]);

        let parsed = parse_smbios_table(&raw);
        assert_eq!(parsed.identity.manufacturer.as_deref(), Some("LENOVO"));
        assert_eq!(parsed.identity.model.as_deref(), Some("ThinkPad T14 Gen 4"));
        assert_eq!(parsed.identity.serial_number.as_deref(), Some("PF499XYZ"));
        assert_eq!(parsed.identity.bios_version.as_deref(), Some("N3QET40W"));
        assert_eq!(parsed.total_memory_slots, Some(2));
        assert_eq!(parsed.max_memory_bytes, Some(64 * 1024 * 1024 * 1024));
        assert_eq!(parsed.memory_slots.len(), 2);
        assert!(parsed.memory_slots[0].populated);
        assert_eq!(parsed.memory_slots[0].memory_type.as_deref(), Some("DDR5"));
        assert_eq!(parsed.memory_slots[0].speed_mts, Some(5600));
        assert!(!parsed.memory_slots[1].populated);
        assert_eq!(parsed.expansion_slots.len(), 1);
        assert!(parsed.expansion_slots[0].available);
    }

    #[test]
    fn truncated_or_garbage_smbios_never_panics() {
        assert_eq!(parse_smbios_table(&[]).memory_slots.len(), 0);
        assert_eq!(
            parse_smbios_table(&[1, 20, 0, 0, 1, 2]).identity.model,
            None
        );
        assert_eq!(parse_smbios_table(&[0xFF; 64]).memory_slots.len(), 0);
    }
}
