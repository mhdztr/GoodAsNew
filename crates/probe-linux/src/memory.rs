use std::fs;

use goodasnew_core::{MemoryInfo, ParsedSmbios};

pub fn probe_memory(smbios: Option<&ParsedSmbios>) -> MemoryInfo {
    let total_bytes = fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|s| parse_meminfo_bytes(&s))
        .unwrap_or(0);

    let mut info = MemoryInfo {
        total_bytes,
        usable_bytes: (total_bytes > 0).then_some(total_bytes),
        ..Default::default()
    };

    if let Some(sb) = smbios {
        info.slots = sb.memory_slots.clone();
        info.max_capacity_bytes = sb.max_memory_bytes;

        let populated: Vec<_> = sb.memory_slots.iter().filter(|s| s.populated).collect();
        let occupied = u8::try_from(populated.len()).ok();
        let total_slots = sb
            .total_memory_slots
            .or_else(|| u8::try_from(sb.memory_slots.len()).ok());

        info.occupied_slots = occupied;
        info.total_slots = total_slots;
        if let (Some(tot), Some(occ)) = (total_slots, occupied) {
            info.free_slots = Some(tot.saturating_sub(occ));
        }

        if let Some(first) = populated.first() {
            info.memory_type = first.memory_type.clone();
            info.speed_mts = first.speed_mts;
        }

        let any_soldered = populated
            .iter()
            .any(|s| s.form_factor.as_deref() == Some("Row of chips"));
        let any_sodimm = sb
            .memory_slots
            .iter()
            .any(|s| s.form_factor.as_deref() == Some("SODIMM"));
        if !sb.memory_slots.is_empty() {
            info.is_soldered_only = Some(any_soldered && !any_sodimm);
        }

        if let Some(occ) = occupied {
            info.channel_mode = match occ {
                0 => None,
                1 => Some("Single".to_string()),
                2 => Some("Dual".to_string()),
                _ => Some("Multi".to_string()),
            };
        }
    }

    info
}

pub fn parse_meminfo_bytes(raw: &str) -> Option<u64> {
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            let kb: u64 = rest.split_whitespace().next()?.parse().ok()?;
            return Some(kb.saturating_mul(1024));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_meminfo_total_kb_to_bytes() {
        let sample = "MemTotal:       16384000 kB\nMemFree:         2000000 kB\n";
        assert_eq!(parse_meminfo_bytes(sample), Some(16_384_000 * 1024));
    }
}
