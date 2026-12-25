use std::collections::BTreeSet;

use crate::schema::{Finding, FindingSeverity, Fixability, SystemReport, Verdict, VerdictZone};

const GIB: u64 = 1024 * 1024 * 1024;

/// Evaluates a `SystemReport` into a selective, persuasive Green/Yellow/Red `Verdict`
/// following the rules in `.agents/SCORING.md`.
pub fn evaluate_verdict(report: &SystemReport) -> Verdict {
    let mut findings = Vec::new();

    check_security(report, &mut findings);
    check_storage(report, &mut findings);
    check_battery_and_adapter(report, &mut findings);
    check_memory(report, &mut findings);
    check_gpu_and_thermals(report, &mut findings);
    check_display_and_connectivity(report, &mut findings);
    check_physical_tests(report, &mut findings);
    check_probe_coverage(report, &mut findings);

    // Deterministic ordering: Critical -> Warning -> Positive -> Info
    findings.sort_by_key(|f| match f.severity {
        FindingSeverity::Critical => 0u8,
        FindingSeverity::Warning => 1,
        FindingSeverity::Positive => 2,
        FindingSeverity::Info => 3,
    });

    let score = compute_score(&findings);
    let (zone, headline, summary) = classify_verdict(&findings, score);

    Verdict {
        zone,
        headline,
        summary,
        score,
        findings,
    }
}

fn check_security(report: &SystemReport, findings: &mut Vec<Finding>) {
    let sec = &report.security;

    if sec.mdm_enrolled == Some(true) || sec.autopilot_or_dep == Some(true) {
        findings.push(Finding {
            id: "SEC_CORPORATE_LOCK".to_string(),
            category: "security".to_string(),
            severity: FindingSeverity::Critical,
            fixability: Fixability::DealbreakerLock,
            title: "Corporate MDM / Autopilot / DEP lock detected".to_string(),
            detail: "This machine is still enrolled in an organization's device management and can re-lock or remote-wipe after an OS reset.".to_string(),
            leverage_note: Some("Do not pay until the seller proves complete release from the company tenant in front of you.".to_string()),
        });
    }

    if sec.activation_lock == Some(true) {
        findings.push(Finding {
            id: "SEC_ACTIVATION_LOCK".to_string(),
            category: "security".to_string(),
            severity: FindingSeverity::Critical,
            fixability: Fixability::DealbreakerLock,
            title: "Activation Lock / Find My enabled".to_string(),
            detail: "Hardware activation lock is tied to a previous owner account and blocks clean re-installation.".to_string(),
            leverage_note: Some("Seller must sign out and disable Find My before cash changes hands.".to_string()),
        });
    }

    if sec.computrace_active == Some(true) {
        findings.push(Finding {
            id: "SEC_COMPUTRACE_ACTIVE".to_string(),
            category: "security".to_string(),
            severity: FindingSeverity::Critical,
            fixability: Fixability::DealbreakerLock,
            title: "Firmware Computrace / Absolute persistence active".to_string(),
            detail: "Persistent firmware tracking agent is enabled and survives drive wipes."
                .to_string(),
            leverage_note: Some(
                "Walk away unless the original enterprise owner permanently disables it."
                    .to_string(),
            ),
        });
    }

    if sec.bios_password_set == Some(true) {
        let src = sec
            .bios_lock_source
            .as_deref()
            .map(|s| format!(" (source: {s})"))
            .unwrap_or_default();
        findings.push(Finding {
            id: "SEC_BIOS_PASSWORD".to_string(),
            category: "security".to_string(),
            severity: FindingSeverity::Critical,
            fixability: Fixability::DealbreakerLock,
            title: "BIOS / UEFI supervisor password locked".to_string(),
            detail: format!(
                "Firmware setup password is enabled{src}, blocking boot order changes, OS reinstalls, or virtualization toggles."
            ),
            leverage_note: Some(
                "Ask the seller to enter and clear the BIOS supervisor password live before paying."
                    .to_string(),
            ),
        });
    }

    if let Some(status) = sec.os_license_status.as_deref()
        && matches!(status, "kms" | "unactivated" | "non_genuine")
    {
        findings.push(Finding {
            id: "SEC_OS_LICENSE_SUSPECT".to_string(),
            category: "security".to_string(),
            severity: FindingSeverity::Warning,
            fixability: Fixability::CheapAndEasy,
            title: "Verify OS license channel".to_string(),
            detail: format!(
                "OS reports '{status}' activation rather than clean OEM/Retail licensing."
            ),
            leverage_note: Some("Factor in a clean OS license or fresh install.".to_string()),
        });
    }

    if sec.tpm_present == Some(true)
        && sec.secure_boot == Some(true)
        && sec.mdm_enrolled != Some(true)
        && sec.autopilot_or_dep != Some(true)
        && sec.activation_lock != Some(true)
    {
        findings.push(Finding {
            id: "SEC_CLEAN_OWNERSHIP".to_string(),
            category: "security".to_string(),
            severity: FindingSeverity::Positive,
            fixability: Fixability::NotApplicable,
            title: "Clean ownership & modern security".to_string(),
            detail:
                "TPM and Secure Boot are active with no corporate MDM or activation lock flags."
                    .to_string(),
            leverage_note: None,
        });
    }
}

fn check_storage(report: &SystemReport, findings: &mut Vec<Finding>) {
    for drive in &report.storage {
        let is_soldered = drive
            .is_soldered
            .unwrap_or(drive.is_removable == Some(false));
        let fixability = if is_soldered {
            Fixability::PermanentOrExpensive
        } else {
            Fixability::CheapAndEasy
        };

        if let Some(smart) = &drive.smart {
            let crit_flags = smart.critical_warning_flags.unwrap_or(0);
            if smart.passed == Some(false) || crit_flags != 0 {
                findings.push(Finding {
                    id: "STORAGE_SMART_CRITICAL".to_string(),
                    category: "storage".to_string(),
                    severity: FindingSeverity::Critical,
                    fixability,
                    title: format!("Storage critical failure warning on {}", drive.model),
                    detail: format!(
                        "SMART passed={:?}, NVMe critical warning flags={crit_flags}. Imminent data loss risk.",
                        smart.passed
                    ),
                    leverage_note: Some(if is_soldered {
                        "Storage is soldered to the logic board — treat as a hard dealbreaker.".to_string()
                    } else {
                        "Expect immediate SSD replacement ($40–80) and verify no other board faults.".to_string()
                    }),
                });
            }

            if let Some(life) = smart.remaining_life_percent {
                if life <= 10 {
                    findings.push(Finding {
                        id: "STORAGE_LIFE_EXHAUSTED".to_string(),
                        category: "storage".to_string(),
                        severity: FindingSeverity::Critical,
                        fixability,
                        title: format!("{} has only {life}% life remaining", drive.model),
                        detail: "Flash endurance is nearly exhausted; drive is on borrowed time."
                            .to_string(),
                        leverage_note: Some(if is_soldered {
                            "Drive is soldered — non-replaceable on this chassis.".to_string()
                        } else {
                            "Budget an immediate M.2 SSD swap into your offer.".to_string()
                        }),
                    });
                } else if life <= 35 {
                    findings.push(Finding {
                        id: "STORAGE_WEAR_HIGH".to_string(),
                        category: "storage".to_string(),
                        severity: FindingSeverity::Warning,
                        fixability,
                        title: format!("{} heavily worn ({life}% life left)", drive.model),
                        detail: "Drive has seen heavy write volume (check TBW and power-on hours in Deep Dive).".to_string(),
                        leverage_note: Some(if is_soldered {
                            "Soldered storage cannot be cheaply swapped later.".to_string()
                        } else {
                            "Socketed drive — use wear to negotiate $30–50 off for a fresh NVMe.".to_string()
                        }),
                    });
                }
            }

            let media_errs = smart.media_errors.unwrap_or(0);
            let realloc = smart.reallocated_sectors.unwrap_or(0);
            let pending = smart.pending_sectors.unwrap_or(0);
            if media_errs > 0 || realloc > 0 || pending > 0 {
                findings.push(Finding {
                    id: "STORAGE_MEDIA_ERRORS".to_string(),
                    category: "storage".to_string(),
                    severity: FindingSeverity::Critical,
                    fixability,
                    title: format!("Media / bad sector errors on {}", drive.model),
                    detail: format!(
                        "Detected media_errors={media_errs}, reallocated={realloc}, pending={pending}."
                    ),
                    leverage_note: Some("Do not trust existing OS/data stability without replacing this drive.".to_string()),
                });
            }

            if let (Some(unsafe_sd), Some(cycles)) = (smart.unsafe_shutdowns, smart.power_cycles)
                && unsafe_sd > 200
                && cycles > 0
                && (unsafe_sd * 100 / cycles) > 20
            {
                findings.push(Finding {
                    id: "STORAGE_UNSAFE_SHUTDOWNS".to_string(),
                    category: "storage".to_string(),
                    severity: FindingSeverity::Info,
                    fixability: Fixability::NotApplicable,
                    title: format!("High unsafe shutdown count ({unsafe_sd})"),
                    detail: "Frequent hard power-offs or crashes recorded in SMART log; check stability during stress test.".to_string(),
                    leverage_note: None,
                });
            }

            if let Some(temp) = smart.temperature_c
                && temp >= 70
            {
                findings.push(Finding {
                    id: "STORAGE_TEMP_HOT".to_string(),
                    category: "storage".to_string(),
                    severity: FindingSeverity::Warning,
                    fixability: Fixability::ModerateRepair,
                    title: format!("{} running hot at {temp}°C", drive.model),
                    detail: "SSD idle temperature is abnormally high; missing thermal pad or choked airflow.".to_string(),
                    leverage_note: None,
                });
            }
        }

        if let (Some(cur), Some(max)) = (drive.pcie_lanes_current, drive.pcie_lanes_max)
            && cur < max
        {
            findings.push(Finding {
                id: "STORAGE_PCIE_DEGRADED".to_string(),
                category: "storage".to_string(),
                severity: FindingSeverity::Warning,
                fixability: Fixability::ModerateRepair,
                title: format!("{} link throttled (x{cur} vs x{max})", drive.model),
                detail: "NVMe drive is running on fewer PCIe lanes than its hardware rating."
                    .to_string(),
                leverage_note: Some(
                    "Check if drive is installed in a slower secondary M.2 slot.".to_string(),
                ),
            });
        }
    }

    let free_storage_slots: Vec<&str> = report
        .expansion_slots
        .iter()
        .filter(|s| s.available && matches!(s.slot_type.as_str(), "m2_nvme" | "sata_25"))
        .map(|s| s.name.as_str())
        .collect();

    if !free_storage_slots.is_empty() {
        findings.push(Finding {
            id: "STORAGE_FREE_SLOT".to_string(),
            category: "storage".to_string(),
            severity: FindingSeverity::Positive,
            fixability: Fixability::NotApplicable,
            title: "Open storage expansion slot available".to_string(),
            detail: format!("Available bay(s): {}.", free_storage_slots.join(", ")),
            leverage_note: None,
        });
    }
}

fn check_battery_and_adapter(report: &SystemReport, findings: &mut Vec<Finding>) {
    if let Some(bat) = &report.battery {
        let replaceable = bat.is_replaceable.unwrap_or(true);
        let fixability = if replaceable {
            Fixability::CheapAndEasy
        } else {
            Fixability::ModerateRepair
        };

        if !bat.present || bat.health_percent.is_some_and(|h| h <= 5.0) {
            findings.push(Finding {
                id: "BATTERY_DEAD_OR_MISSING".to_string(),
                category: "battery".to_string(),
                severity: FindingSeverity::Warning,
                fixability,
                title: "Battery dead or missing".to_string(),
                detail: "System reports no functional battery capacity; verify battery connector and charging circuit.".to_string(),
                leverage_note: Some("Deduct $50–90 for a genuine replacement battery.".to_string()),
            });
        } else if let Some(health) = bat.health_percent {
            if health < 60.0 {
                findings.push(Finding {
                    id: "BATTERY_WEAR_SEVERE".to_string(),
                    category: "battery".to_string(),
                    severity: FindingSeverity::Warning,
                    fixability,
                    title: format!("Battery cooked at {health:.0}% health"),
                    detail: "Battery holds under 60% of original design capacity and will need replacement soon.".to_string(),
                    leverage_note: Some(if replaceable {
                        "Replaceable battery — solid leverage to knock $50–80 off the asking price.".to_string()
                    } else {
                        "Glued/internal battery — factor $80–140 for shop or DIY replacement.".to_string()
                    }),
                });
            } else if health < 80.0 {
                findings.push(Finding {
                    id: "BATTERY_WEAR_MODERATE".to_string(),
                    category: "battery".to_string(),
                    severity: FindingSeverity::Warning,
                    fixability,
                    title: format!("Noticeable battery wear ({health:.0}% health)"),
                    detail: "Usable today, though runtime is noticeably shorter than factory spec."
                        .to_string(),
                    leverage_note: Some("Reasonable room to negotiate $25–45 off.".to_string()),
                });
            } else if health >= 90.0 {
                findings.push(Finding {
                    id: "BATTERY_HEALTHY".to_string(),
                    category: "battery".to_string(),
                    severity: FindingSeverity::Positive,
                    fixability: Fixability::NotApplicable,
                    title: format!("Battery barely broken in ({health:.0}% health)"),
                    detail: "Battery retains 90%+ of original design capacity.".to_string(),
                    leverage_note: None,
                });
            } else {
                findings.push(Finding {
                    id: "BATTERY_NORMAL_WEAR".to_string(),
                    category: "battery".to_string(),
                    severity: FindingSeverity::Info,
                    fixability: Fixability::NotApplicable,
                    title: format!("Normal used battery wear ({health:.0}% health)"),
                    detail: "Typical aging for a second-hand laptop; no urgent replacement needed."
                        .to_string(),
                    leverage_note: None,
                });
            }
        }

        if let Some(cycles) = bat.cycle_count
            && cycles >= 800
            && bat.health_percent.is_some_and(|h| h < 80.0)
        {
            findings.push(Finding {
                id: "BATTERY_HIGH_CYCLES".to_string(),
                category: "battery".to_string(),
                severity: FindingSeverity::Warning,
                fixability,
                title: format!("High battery cycle count ({cycles} cycles)"),
                detail: "Cell aging matches heavy daily charge cycling.".to_string(),
                leverage_note: None,
            });
        }
    }

    if let Some(adapter) = &report.adapter
        && adapter.connected
        && let (Some(actual), Some(expected)) = (adapter.wattage_w, adapter.expected_wattage_w)
        && expected > 0
        && u32::from(actual) * 100 < u32::from(expected) * 75
    {
        findings.push(Finding {
            id: "ADAPTER_UNDERPOWERED".to_string(),
            category: "battery".to_string(),
            severity: FindingSeverity::Warning,
            fixability: Fixability::CheapAndEasy,
            title: format!("Underpowered charger attached ({actual}W vs {expected}W expected)"),
            detail: "An undersized adapter can throttle performance or drain battery under load."
                .to_string(),
            leverage_note: Some("Ask for the original OEM brick or knock $25–40 off.".to_string()),
        });
    }
}

fn check_memory(report: &SystemReport, findings: &mut Vec<Finding>) {
    let mem = &report.memory;
    if mem.total_bytes == 0 {
        return;
    }

    let gb = mem.total_bytes as f64 / GIB as f64;
    let free_slots = mem.free_slots.unwrap_or(0);
    let soldered_only = mem.is_soldered_only.unwrap_or(false);

    if mem.total_bytes <= 8 * GIB {
        if soldered_only || (mem.total_slots.is_some() && free_slots == 0) {
            findings.push(Finding {
                id: "MEMORY_8GB_DEAD_END".to_string(),
                category: "memory".to_string(),
                severity: FindingSeverity::Warning,
                fixability: Fixability::PermanentOrExpensive,
                title: format!("Stuck at {gb:.0} GB RAM with zero upgrade headroom"),
                detail: "All memory is soldered or all slots are maxed out; fine for light browsing, limiting for heavier workloads.".to_string(),
                leverage_note: Some("Price this lower than 16 GB configurations — it cannot be upgraded.".to_string()),
            });
        } else if free_slots > 0 {
            findings.push(Finding {
                id: "MEMORY_UPGRADABLE_FROM_8GB".to_string(),
                category: "memory".to_string(),
                severity: FindingSeverity::Info,
                fixability: Fixability::CheapAndEasy,
                title: format!("{gb:.0} GB RAM now, {free_slots} open slot available"),
                detail:
                    "Adding a matching SODIMM stick makes 16 GB+ dual-channel trivial and cheap."
                        .to_string(),
                leverage_note: Some("Easy $20–30 upgrade after purchase.".to_string()),
            });
        }
    } else if mem.total_bytes >= 16 * GIB && mem.channel_mode.as_deref() == Some("Dual") {
        findings.push(Finding {
            id: "MEMORY_DUAL_CHANNEL_16PLUS".to_string(),
            category: "memory".to_string(),
            severity: FindingSeverity::Positive,
            fixability: Fixability::NotApplicable,
            title: format!("{gb:.0} GB Dual-Channel memory"),
            detail: "Ample capacity running in dual-channel configuration.".to_string(),
            leverage_note: None,
        });
    }

    if free_slots > 0 && mem.total_bytes > 8 * GIB {
        findings.push(Finding {
            id: "MEMORY_FREE_SLOT".to_string(),
            category: "memory".to_string(),
            severity: FindingSeverity::Positive,
            fixability: Fixability::NotApplicable,
            title: format!("{free_slots} empty SODIMM slot ready for expansion"),
            detail: format!("Currently {gb:.0} GB installed with upgrade headroom."),
            leverage_note: None,
        });
    }
}

fn check_gpu_and_thermals(report: &SystemReport, findings: &mut Vec<Finding>) {
    for gpu in &report.gpus {
        if gpu.kind == "discrete" && !gpu.healthy {
            let code_str = gpu
                .error_code
                .map_or_else(String::new, |c| format!(" (Code {c})"));
            findings.push(Finding {
                id: "GPU_DISCRETE_FAULT".to_string(),
                category: "gpu".to_string(),
                severity: FindingSeverity::Critical,
                fixability: Fixability::PermanentOrExpensive,
                title: format!("Dead or failing discrete GPU: {}{code_str}", gpu.name),
                detail: gpu.error_message.clone().unwrap_or_else(|| {
                    "Discrete GPU reported a hardware/driver initialization fault.".to_string()
                }),
                leverage_note: Some(
                    "Classic used gaming laptop trap — walk away unless priced for parts."
                        .to_string(),
                ),
            });
        }
    }

    let thermals = &report.thermals;
    if thermals.thermal_throttling == Some(true) || thermals.cpu_temp_c.is_some_and(|t| t >= 80.0) {
        let temp_txt = thermals.cpu_temp_c.map_or_else(
            || "active throttling".to_string(),
            |t| format!("{t:.0}°C idle"),
        );
        findings.push(Finding {
            id: "THERMAL_IDLE_CRITICAL".to_string(),
            category: "thermals".to_string(),
            severity: FindingSeverity::Critical,
            fixability: Fixability::ModerateRepair,
            title: format!("Severe idle overheating ({temp_txt})"),
            detail: "CPU is overheating or throttling at idle — suspect dead cooling fan, blocked heatsink, or failed vapor chamber.".to_string(),
            leverage_note: Some("Run the 20s fan check; walk away if fans don't spin.".to_string()),
        });
    } else if let Some(temp) = thermals.cpu_temp_c
        && temp >= 65.0
    {
        findings.push(Finding {
            id: "THERMAL_IDLE_WARM".to_string(),
            category: "thermals".to_string(),
            severity: FindingSeverity::Warning,
            fixability: Fixability::ModerateRepair,
            title: format!("Runs warm at idle ({temp:.0}°C)"),
            detail: "Elevated idle CPU temperature likely indicates dust buildup or dried thermal paste.".to_string(),
            leverage_note: Some("Plan a $15–40 fan clean and repaste; use to negotiate.".to_string()),
        });
    }
}

fn check_display_and_connectivity(report: &SystemReport, findings: &mut Vec<Finding>) {
    for disp in &report.displays {
        if disp.is_internal && disp.bit_depth == Some(6) {
            findings.push(Finding {
                id: "DISPLAY_6BIT_PANEL".to_string(),
                category: "display".to_string(),
                severity: FindingSeverity::Info,
                fixability: Fixability::PermanentOrExpensive,
                title: "Budget 6-bit internal LCD panel".to_string(),
                detail: format!(
                    "Panel {} reports 6-bit color depth — verify color/viewing angles match what the listing claimed.",
                    disp.panel_model_id.as_deref().unwrap_or(&disp.name)
                ),
                leverage_note: None,
            });
        }
    }

    if let Some(std_name) = report.network.wifi_standard.as_deref()
        && matches!(std_name, "Wi-Fi 6E" | "Wi-Fi 7")
    {
        findings.push(Finding {
            id: "NET_MODERN_WIFI".to_string(),
            category: "connectivity".to_string(),
            severity: FindingSeverity::Positive,
            fixability: Fixability::NotApplicable,
            title: format!("{std_name} wireless adapter"),
            detail: format!(
                "{} detected.",
                report.network.wifi_adapter.as_deref().unwrap_or(std_name)
            ),
            leverage_note: None,
        });
    }

    if let Some(rssi) = report.network.wifi_rssi_dbm
        && rssi <= -80
    {
        findings.push(Finding {
            id: "NET_WIFI_WEAK_SIGNAL".to_string(),
            category: "connectivity".to_string(),
            severity: FindingSeverity::Warning,
            fixability: Fixability::CheapAndEasy,
            title: format!("Weak Wi-Fi signal ({rssi} dBm)"),
            detail: "Connected wireless signal is unusually weak; if you are near a router, an internal U.FL/IPEX antenna cable may be detached after a prior repair.".to_string(),
            leverage_note: Some("Verify Wi-Fi range near a router or pop the bottom cover to check M.2 antenna leads.".to_string()),
        });
    }

    if report.network.bluetooth_healthy == Some(false) {
        findings.push(Finding {
            id: "NET_BLUETOOTH_FAULT".to_string(),
            category: "connectivity".to_string(),
            severity: FindingSeverity::Warning,
            fixability: Fixability::CheapAndEasy,
            title: "Bluetooth radio fault or disabled controller".to_string(),
            detail: "Bluetooth controller reported an error or unhealthy state.".to_string(),
            leverage_note: Some("Test pairing a Bluetooth device live; replacement M.2 Wi-Fi/BT cards are inexpensive if socketed.".to_string()),
        });
    }
}

fn check_physical_tests(report: &SystemReport, findings: &mut Vec<Finding>) {
    let Some(chk) = report.physical_checklist.as_ref() else {
        return;
    };

    if let Some(ram) = chk.ram_sweep.as_ref()
        && ram.bit_errors > 0
    {
        let fixability = if report.memory.is_soldered_only == Some(true) {
            Fixability::PermanentOrExpensive
        } else {
            Fixability::ModerateRepair
        };
        findings.push(Finding {
            id: "RAM_SWEEP_ERRORS".to_string(),
            category: "memory".to_string(),
            severity: FindingSeverity::Critical,
            fixability,
            title: format!("Memory errors detected ({} bit errors)", ram.bit_errors),
            detail: format!(
                "The 3-pass RAM integrity sweep found {} bit error(s) across {} MiB.",
                ram.bit_errors,
                ram.bytes_tested / (1024 * 1024)
            ),
            leverage_note: Some(if report.memory.is_soldered_only == Some(true) {
                "Memory is soldered — faulty onboard RAM requires a motherboard swap. Walk away."
                    .to_string()
            } else {
                "Faulty SODIMM stick or slot — factor in replacement RAM or walk away.".to_string()
            }),
        });
    }

    if let Some(pd) = chk.power_drain.as_ref()
        && pd.duration_secs >= 20
        && pd.charging_confirmed != Some(true)
        && let (Some(start), Some(end)) = (pd.start_charge_pct, pd.end_charge_pct)
        && (start - end) >= 5.0
    {
        findings.push(Finding {
            id: "POWER_DRAIN_RAPID".to_string(),
            category: "battery".to_string(),
            severity: FindingSeverity::Warning,
            fixability: Fixability::CheapAndEasy,
            title: format!("Rapid battery drain ({:.1}% in {}s)", start - end, pd.duration_secs),
            detail: "Battery charge dropped sharply during a short light-load check, pointing to unstable or aged cells.".to_string(),
            leverage_note: Some("Price in a replacement battery pack before buying.".to_string()),
        });
    }

    if let Some(ts) = chk.thermal_stress.as_ref()
        && !ts.passed
    {
        let severe = ts.throttled || ts.peak_temp_c.is_some_and(|t| t >= 96.0);
        findings.push(Finding {
            id: "THERMAL_STRESS_THROTTLE".to_string(),
            category: "thermals".to_string(),
            severity: if severe {
                FindingSeverity::Warning
            } else {
                FindingSeverity::Info
            },
            fixability: Fixability::CheapAndEasy,
            title: match ts.peak_temp_c {
                Some(peak) => format!("Thermal stress check peaked at {peak:.0}°C"),
                None => "Thermal stress check flagged cooling concern".to_string(),
            },
            detail: format!(
                "During the {}s burst, cooling struggled{}{}.",
                ts.duration_secs,
                if ts.throttled {
                    " and hit active thermal throttling"
                } else {
                    ""
                },
                ts.max_fan_rpm
                    .map(|r| format!(" (max fan {r} RPM)"))
                    .unwrap_or_default()
            ),
            leverage_note: Some(
                "Listen for fan rattle and budget for dust cleaning plus fresh thermal paste."
                    .to_string(),
            ),
        });
    }

    if let Some(sb) = chk.storage_bench.as_ref()
        && !sb.passed
    {
        findings.push(Finding {
            id: "STORAGE_BENCH_SLOW_OR_STALLED".to_string(),
            category: "storage".to_string(),
            severity: FindingSeverity::Warning,
            fixability: Fixability::CheapAndEasy,
            title: format!(
                "Slow or stalled storage ({:.0} MB/s read, {:.0} ms max stall)",
                sb.seq_read_mb_s, sb.max_stall_ms
            ),
            detail: format!(
                "Quick storage benchmark measured {:.0} MB/s write / {:.0} MB/s read with {:.1} ms 4K random latency and {:.0} ms peak stall.",
                sb.seq_write_mb_s, sb.seq_read_mb_s, sb.random_4k_avg_ms, sb.max_stall_ms
            ),
            leverage_note: Some(
                "Can indicate a counterfeit SSD, exhausted QLC cache, or PCIe lane bottleneck."
                    .to_string(),
            ),
        });
    }

    if let Some(gpu) = chk.gpu_sanity.as_ref()
        && !gpu.passed
    {
        if gpu.context_lost || gpu.gl_errors > 0 {
            findings.push(Finding {
                id: "GPU_SANITY_FAILED".to_string(),
                category: "gpu".to_string(),
                severity: FindingSeverity::Critical,
                fixability: Fixability::PermanentOrExpensive,
                title: "GPU 3D render sanity check failed".to_string(),
                detail: format!(
                    "WebGL2 render test on '{}' reported {} ({} GL errors).",
                    gpu.renderer,
                    if gpu.context_lost {
                        "context loss / driver reset"
                    } else {
                        "rendering errors"
                    },
                    gpu.gl_errors
                ),
                leverage_note: Some(
                    "GPU instability under 3D load points to failing VRAM or GPU solder joints."
                        .to_string(),
                ),
            });
        } else if gpu.software_fallback {
            findings.push(Finding {
                id: "GPU_SANITY_SOFTWARE_FALLBACK".to_string(),
                category: "gpu".to_string(),
                severity: FindingSeverity::Warning,
                fixability: Fixability::ModerateRepair,
                title: "GPU fell back to software rendering".to_string(),
                detail: format!(
                    "3D test ran on software renderer '{}' ({:.0} FPS) instead of hardware acceleration.",
                    gpu.renderer, gpu.avg_fps
                ),
                leverage_note: Some(
                    "Verify GPU drivers are installed cleanly and hardware acceleration works before buying."
                        .to_string(),
                ),
            });
        }
    }
}

fn check_probe_coverage(report: &SystemReport, findings: &mut Vec<Finding>) {
    if !report.probe_meta.locked_metrics.is_empty() {
        findings.push(Finding {
            id: "PROBE_PARTIAL_LOCKED".to_string(),
            category: "identity".to_string(),
            severity: FindingSeverity::Info,
            fixability: Fixability::NotApplicable,
            title: format!(
                "{} metric(s) require elevated scan",
                report.probe_meta.locked_metrics.len()
            ),
            detail: "Standard non-admin scan left some low-level tables unreadable; re-run elevated to verify every slot.".to_string(),
            leverage_note: None,
        });
    }
}

fn compute_score(findings: &[Finding]) -> u8 {
    let mut score: i16 = 100;
    for f in findings {
        let delta = match (f.severity, f.fixability) {
            (FindingSeverity::Critical, Fixability::DealbreakerLock) => -70,
            (FindingSeverity::Critical, _) => -45,
            (FindingSeverity::Warning, Fixability::PermanentOrExpensive) => -18,
            (FindingSeverity::Warning, Fixability::ModerateRepair) => -12,
            (FindingSeverity::Warning, _) => -9,
            (FindingSeverity::Info, _) => -2,
            (FindingSeverity::Positive, _) => 0,
        };
        score += delta;
    }
    score.clamp(0, 100) as u8
}

fn classify_verdict(findings: &[Finding], score: u8) -> (VerdictZone, String, String) {
    let criticals: Vec<&Finding> = findings
        .iter()
        .filter(|f| f.severity == FindingSeverity::Critical)
        .collect();
    let warnings: Vec<&Finding> = findings
        .iter()
        .filter(|f| f.severity == FindingSeverity::Warning)
        .collect();

    if !criticals.is_empty() {
        let has_lock = criticals
            .iter()
            .any(|f| f.fixability == Fixability::DealbreakerLock);
        let headline = if has_lock {
            "Corporate brick"
        } else if criticals.len() >= 2 {
            "Parts laptop only"
        } else {
            "Hard pass"
        };

        let top_issue = criticals[0].title.as_str();
        let summary = if has_lock {
            format!(
                "{top_issue}. High risk of remote lock or bricking after reset — walk away unless cleared live."
            )
        } else if criticals.len() >= 2 {
            format!(
                "Multiple serious hardware dealbreakers detected ({top_issue}, plus {} more). Value is parts-only.",
                criticals.len() - 1
            )
        } else {
            format!("{top_issue}. Repair cost or failure risk outweighs a typical used deal.")
        };

        return (VerdictZone::Red, headline.to_string(), summary);
    }

    let warning_subsystems: BTreeSet<&str> = warnings.iter().map(|w| w.category.as_str()).collect();
    let permanent_warnings = warnings
        .iter()
        .filter(|w| w.fixability == Fixability::PermanentOrExpensive)
        .count();

    if warning_subsystems.len() >= 3 {
        if permanent_warnings >= 2 {
            return (
                VerdictZone::Red,
                "Walk away".to_string(),
                format!(
                    "Too many expensive or non-replaceable faults stacked together across {} subsystems.",
                    warning_subsystems.len()
                ),
            );
        }

        return (
            VerdictZone::Yellow,
            "Needs heavy work".to_string(),
            format!(
                "Solid platform underneath, but {} subsystems need attention ({}). Price in parts and labor before buying.",
                warning_subsystems.len(),
                warnings[0].title
            ),
        );
    }

    if !warnings.is_empty() {
        let has_harder_fix = warnings.iter().any(|w| {
            matches!(
                w.fixability,
                Fixability::PermanentOrExpensive | Fixability::ModerateRepair
            )
        });
        let headline = if has_harder_fix {
            "Negotiate hard"
        } else {
            "Solid bones, needs love"
        };
        let summary = if let Some(note) = &warnings[0].leverage_note {
            format!("{}. {}", warnings[0].title, note)
        } else {
            format!("{}. Factor this wear into your offer.", warnings[0].title)
        };
        return (VerdictZone::Yellow, headline.to_string(), summary);
    }

    let headline = if score >= 92 {
        "Actually Good As New"
    } else {
        "Clean machine"
    };
    let positives_count = findings
        .iter()
        .filter(|f| f.severity == FindingSeverity::Positive)
        .count();
    let summary = if positives_count > 0 {
        format!(
            "No dealbreakers found across {positives_count} verified health checkpoints — hardware looks ready to go."
        )
    } else {
        "No dealbreakers detected in the scanned subsystems.".to_string()
    };

    (VerdictZone::Green, headline.to_string(), summary)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{
        BatteryInfo, IdentityInfo, MemoryInfo, PrivilegeTier, ProbeMeta, SecurityInfo,
    };

    fn load_fixture(name: &str) -> SystemReport {
        let path = format!("{}/../../fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        let raw = std::fs::read_to_string(&path).expect("fixture file should exist");
        serde_json::from_str(&raw).expect("fixture JSON should deserialize cleanly")
    }

    #[test]
    fn fixture_mint_thinkpad_scores_green() {
        let report = load_fixture("mint_thinkpad_t14.json");
        let verdict = evaluate_verdict(&report);
        assert_eq!(verdict.zone, VerdictZone::Green);
        assert_eq!(verdict.headline, "Actually Good As New");
        assert!(verdict.score >= 95);
        assert!(verdict.findings.iter().any(|f| f.id == "BATTERY_HEALTHY"));
        assert!(verdict.findings.iter().any(|f| f.id == "MEMORY_FREE_SLOT"));
        assert!(verdict.findings.iter().any(|f| f.id == "STORAGE_FREE_SLOT"));
    }

    #[test]
    fn fixture_needs_heavy_work_xps_scores_yellow_persuasive() {
        let report = load_fixture("needs_heavy_work_xps.json");
        let verdict = evaluate_verdict(&report);
        assert_eq!(verdict.zone, VerdictZone::Yellow);
        assert_eq!(verdict.headline, "Needs heavy work");
        assert!(
            verdict
                .findings
                .iter()
                .any(|f| f.id == "BATTERY_WEAR_SEVERE")
        );
        assert!(verdict.findings.iter().any(|f| f.id == "STORAGE_WEAR_HIGH"));
        assert!(verdict.findings.iter().any(|f| f.id == "THERMAL_IDLE_WARM"));
        assert!(
            verdict
                .findings
                .iter()
                .any(|f| f.id == "ADAPTER_UNDERPOWERED")
        );
    }

    #[test]
    fn fixture_corporate_brick_autopilot_scores_red() {
        let report = load_fixture("corporate_brick_autopilot.json");
        let verdict = evaluate_verdict(&report);
        assert_eq!(verdict.zone, VerdictZone::Red);
        assert_eq!(verdict.headline, "Corporate brick");
        assert!(
            verdict
                .findings
                .iter()
                .any(|f| f.id == "SEC_CORPORATE_LOCK")
        );
    }

    #[test]
    fn fixture_dead_dgpu_code43_scores_red() {
        let report = load_fixture("gaming_dead_dgpu_code43.json");
        let verdict = evaluate_verdict(&report);
        assert_eq!(verdict.zone, VerdictZone::Red);
        assert_eq!(verdict.headline, "Hard pass");
        assert!(
            verdict
                .findings
                .iter()
                .any(|f| f.id == "GPU_DISCRETE_FAULT")
        );
        assert!(
            verdict
                .findings
                .iter()
                .any(|f| f.id == "STORAGE_PCIE_DEGRADED")
        );
    }

    #[test]
    fn fixture_macbook_8gb_soldered_scores_yellow() {
        let report = load_fixture("macbook_m2_8gb_soldered.json");
        let verdict = evaluate_verdict(&report);
        assert_eq!(verdict.zone, VerdictZone::Yellow);
        assert_eq!(verdict.headline, "Negotiate hard");
        assert!(
            verdict
                .findings
                .iter()
                .any(|f| f.id == "MEMORY_8GB_DEAD_END")
        );
    }

    #[test]
    fn fixture_failing_ssd_budget_laptop_scores_red_parts_only() {
        let report = load_fixture("failing_ssd_budget_laptop.json");
        let verdict = evaluate_verdict(&report);
        assert_eq!(verdict.zone, VerdictZone::Red);
        assert_eq!(verdict.headline, "Parts laptop only");
        assert!(
            verdict
                .findings
                .iter()
                .any(|f| f.id == "STORAGE_SMART_CRITICAL")
        );
        assert!(
            verdict
                .findings
                .iter()
                .any(|f| f.id == "STORAGE_LIFE_EXHAUSTED")
        );
        assert!(
            verdict
                .findings
                .iter()
                .any(|f| f.id == "STORAGE_MEDIA_ERRORS")
        );
        assert!(
            verdict
                .findings
                .iter()
                .any(|f| f.id == "PROBE_PARTIAL_LOCKED")
        );
    }

    #[test]
    fn edge_case_desktop_without_battery_does_not_false_positive() {
        let report = SystemReport {
            schema_version: "1.0.0".to_string(),
            collected_at: "2026-12-06T00:00:00Z".to_string(),
            probe_meta: ProbeMeta {
                os_name: "linux".to_string(),
                os_version: "6.12".to_string(),
                architecture: "x86_64".to_string(),
                privilege_tier: PrivilegeTier::Standard,
                scan_duration_ms: 5,
                locked_metrics: vec![],
                redacted: true,
            },
            identity: IdentityInfo {
                manufacturer: Some("Custom".to_string()),
                model: Some("Workstation".to_string()),
                ..Default::default()
            },
            battery: None,
            adapter: None,
            storage: vec![],
            memory: MemoryInfo {
                total_bytes: 32 * GIB,
                channel_mode: Some("Dual".to_string()),
                ..Default::default()
            },
            expansion_slots: vec![],
            cpu: Default::default(),
            thermals: Default::default(),
            gpus: vec![],
            displays: vec![],
            network: Default::default(),
            security: SecurityInfo {
                tpm_present: Some(true),
                secure_boot: Some(true),
                ..Default::default()
            },
            physical_checklist: None,
            fingerprint: None,
        };

        let verdict = evaluate_verdict(&report);
        assert_eq!(verdict.zone, VerdictZone::Green);
        assert!(
            !verdict
                .findings
                .iter()
                .any(|f| f.id == "BATTERY_DEAD_OR_MISSING")
        );
    }

    #[test]
    fn edge_case_8gb_with_free_slot_stays_green_not_dead_end() {
        let mut report = load_fixture("mint_thinkpad_t14.json");
        report.memory.total_bytes = 8 * GIB;
        report.memory.occupied_slots = Some(1);
        report.memory.free_slots = Some(1);
        report.memory.is_soldered_only = Some(false);

        let verdict = evaluate_verdict(&report);
        assert_eq!(verdict.zone, VerdictZone::Green);
        assert!(
            verdict
                .findings
                .iter()
                .any(|f| f.id == "MEMORY_UPGRADABLE_FROM_8GB")
        );
    }

    #[test]
    fn edge_case_battery_present_false_flags_warning() {
        let mut report = load_fixture("mint_thinkpad_t14.json");
        report.battery = Some(BatteryInfo {
            present: false,
            ..Default::default()
        });
        let verdict = evaluate_verdict(&report);
        assert_eq!(verdict.zone, VerdictZone::Yellow);
        assert!(
            verdict
                .findings
                .iter()
                .any(|f| f.id == "BATTERY_DEAD_OR_MISSING")
        );
    }

    #[test]
    fn worst_case_sparse_and_long_fields_never_panic() {
        let long_oem = "VeryLongOriginalEquipmentManufacturer".repeat(4);
        let long_model = "UltraExtremeEditionWorkstationModel".repeat(4);
        let report = SystemReport {
            schema_version: "1.0.0".to_string(),
            collected_at: "2026-12-09T00:00:00Z".to_string(),
            probe_meta: ProbeMeta {
                os_name: "linux".to_string(),
                os_version: "6.12".to_string(),
                architecture: "x86_64".to_string(),
                privilege_tier: PrivilegeTier::Standard,
                scan_duration_ms: 0,
                locked_metrics: vec![],
                redacted: false,
            },
            identity: IdentityInfo {
                manufacturer: Some(long_oem),
                model: Some(long_model),
                serial_number: Some("SN-1234567890".to_string()),
                ..Default::default()
            },
            battery: None,
            adapter: None,
            storage: vec![],
            memory: MemoryInfo {
                total_bytes: 0,
                ..Default::default()
            },
            expansion_slots: vec![],
            cpu: Default::default(),
            thermals: Default::default(),
            gpus: vec![],
            displays: vec![],
            network: Default::default(),
            security: SecurityInfo::default(),
            physical_checklist: None,
            fingerprint: None,
        };

        let redacted = crate::redact_report(&report);
        let verdict = evaluate_verdict(&redacted);
        let md = crate::export_markdown(&redacted, &verdict);
        let html = crate::export_html(&redacted, &verdict);
        assert!(!verdict.headline.is_empty());
        assert!(md.contains("GoodAsNew"));
        assert!(html.contains("<html"));
    }

    #[test]
    fn track_b_rules_catch_bios_lock_ram_errors_and_weak_wifi() {
        let mut report = load_fixture("mint_thinkpad_t14.json");
        report.security.bios_password_set = Some(true);
        report.security.bios_lock_source = Some("think-lmi".to_string());
        let v_bios = evaluate_verdict(&report);
        assert_eq!(v_bios.zone, VerdictZone::Red);
        assert!(v_bios.findings.iter().any(|f| f.id == "SEC_BIOS_PASSWORD"));

        let mut ram_bad = load_fixture("mint_thinkpad_t14.json");
        ram_bad.physical_checklist = Some(crate::schema::PhysicalChecklist {
            ram_sweep: Some(crate::schema::RamSweepResult {
                bytes_tested: 256 * 1024 * 1024,
                passes_completed: 3,
                bit_errors: 2,
                duration_ms: 900,
            }),
            ..Default::default()
        });
        let v_ram = evaluate_verdict(&ram_bad);
        assert_eq!(v_ram.zone, VerdictZone::Red);
        assert!(v_ram.findings.iter().any(|f| f.id == "RAM_SWEEP_ERRORS"));

        let mut wifi_weak = load_fixture("mint_thinkpad_t14.json");
        wifi_weak.network.wifi_rssi_dbm = Some(-84);
        let v_wifi = evaluate_verdict(&wifi_weak);
        assert_eq!(v_wifi.zone, VerdictZone::Yellow);
        assert!(
            v_wifi
                .findings
                .iter()
                .any(|f| f.id == "NET_WIFI_WEAK_SIGNAL")
        );

        let mut gpu_bad = load_fixture("mint_thinkpad_t14.json");
        gpu_bad.physical_checklist = Some(crate::schema::PhysicalChecklist {
            gpu_sanity: Some(crate::schema::GpuSanityResult {
                renderer: "RTX 3050".to_string(),
                avg_fps: 0.0,
                software_fallback: false,
                context_lost: true,
                gl_errors: 1,
                passed: false,
            }),
            storage_bench: Some(crate::schema::StorageBenchResult {
                seq_read_mb_s: 120.0,
                seq_write_mb_s: 45.0,
                random_4k_avg_ms: 14.0,
                max_stall_ms: 420.0,
                bytes_tested: 32 * 1024 * 1024,
                passed: false,
            }),
            thermal_stress: Some(crate::schema::ThermalStressResult {
                duration_secs: 20,
                start_temp_c: Some(48.0),
                peak_temp_c: Some(98.0),
                max_fan_rpm: Some(4200),
                throttled: true,
                passed: false,
            }),
            ..Default::default()
        });
        let v_meetup = evaluate_verdict(&gpu_bad);
        assert_eq!(v_meetup.zone, VerdictZone::Red);
        assert!(
            v_meetup
                .findings
                .iter()
                .any(|f| f.id == "GPU_SANITY_FAILED")
        );
        assert!(
            v_meetup
                .findings
                .iter()
                .any(|f| f.id == "STORAGE_BENCH_SLOW_OR_STALLED")
        );
        assert!(
            v_meetup
                .findings
                .iter()
                .any(|f| f.id == "THERMAL_STRESS_THROTTLE")
        );
    }
}
