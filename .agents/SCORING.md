# SCORING.md — Verdict Engine & Dealbreaker Thresholds

## 1. Philosophy: Selective, Judgmental & Persuasive

Most diagnostic apps either show raw numbers with zero opinion, or flash scary red warnings for harmless wear. **GoodAsNew** behaves like a seasoned hardware tech inspecting a laptop beside you:

1. **Separate fixable/negotiable wear from permanent dealbreakers.**
   - A \$40 replaceable battery at 58% health on a ThinkPad is **NOT** a "walk away" — it is a **Yellow** bargaining chip (*"Needs a fresh battery — knock \$50–70 off the asking price"*).
   - Corporate MDM/Autopilot/DEP enrollment or a dying soldered SSD **IS** a hard **Red** walk-away.
2. **Be candid, concise, and persuasive.**
   - Use plain, punchy verdicts (`"Needs heavy work"` instead of robotic `"CRITICAL ERROR"` or `"DO NOT BUY"` unless it genuinely belongs in the trash or has a corporate lock).
3. **Never penalize missing data as a defect.**
   - If a probe field requires Tier-2 elevation or isn't exposed by firmware, show `Unverified` / `Locked` with a prompt to elevate — never invent a Red flag for unread sensors.

---

## 2. Top-Level Zones & Dynamic Verdict Labels

| Zone | Criteria | Dynamic Verdict Titles | Tone |
| :--- | :--- | :--- | :--- |
| **GREEN** | `0` Red findings AND `<= 1` minor Info/Amber advisory | *"Actually Good As New"*, *"Clean Machine"*, *"Solid Pickup"* | Confident, concise, calls out upgrade headroom |
| **YELLOW** | `0` Red findings, OR fixable/negotiable issues (`>= 1` Warning, or `>= 2` minor advisories) | *"Solid Bones, Needs Love"*, *"Negotiate Hard"*, *"Needs Heavy Work"* | Persuasive & pragmatic; states cost/fixability and negotiation leverage |
| **RED** | `>= 1` Critical/Fatal Dealbreaker, OR `>= 3` high-severity warnings stacked into a money pit | *"Hard Pass"*, *"Corporate Brick"*, *"Walk Away"*, *"Parts Laptop Only"* | Unapologetically blunt; lists exact dealbreaker(s) |

---

## 3. Finding Severities & Fixability

Every rule outputs a structured `Finding`:
- **Severity:** `Positive` | `Info` | `Warning` | `Critical`
- **Fixability:**
  - `NotApplicable` (strength or informational note)
  - `CheapAndEasy` (e.g., open RAM slot, replaceable battery/SSD < \$60)
  - `ModerateRepair` (e.g., thermal repaste + fan swap, soldered battery replacement, dGPU driver/BIOS triage)
  - `PermanentOrExpensive` (e.g., soldered 8GB RAM, soldered failing Apple Silicon SSD, cracked/swapped panel)
  - `DealbreakerLock` (e.g., MDM/DEP/Autopilot/Activation Lock/BIOS password)

---

## 4. Concrete Threshold Matrix

### 4.1 Ownership, Locks & Security (Highest Priority)
| Condition | Severity | Fixability | Effect |
| :--- | :--- | :--- | :--- |
| Windows Autopilot / Intune MDM / Domain Join active | `Critical` | `DealbreakerLock` | **Instant RED** (*"Corporate Brick"*) |
| macOS DEP / MDM Enrollment or Activation Lock ON | `Critical` | `DealbreakerLock` | **Instant RED** (*"Corporate Brick"*) |
| Computrace / Absolute persistence active | `Critical` | `DealbreakerLock` | **Instant RED** |
| BIOS/UEFI Supervisor Password detected (where readable) | `Warning` / `Critical` | `DealbreakerLock` | **RED** if locked down, **Warning** if read-only |
| Windows KMS / non-genuine / unactivated license | `Warning` | `CheapAndEasy` | **YELLOW** (*"Verify OS license"*) |
| TPM 2.0 + Secure Boot enabled | `Positive` | `NotApplicable` | Noted as strength |

### 4.2 Storage (SSD / HDD SMART)
| Condition | Severity | Fixability | Effect |
| :--- | :--- | :--- | :--- |
| NVMe Critical Warning bit != 0 OR SMART overall FAIL | `Critical` | `PermanentOrExpensive` / `ModerateRepair` | **RED** if soldered or primary boot failure risk; **RED** if immediate data-loss risk |
| Remaining Life <= 10% (or Wear >= 90%) | `Critical` | Depends on soldered vs M.2 | **RED** if soldered; **RED/Severe Warning** if socketed (*"Drive on borrowed time"*) |
| Remaining Life 11–35% (or Wear 65–89%) | `Warning` | `CheapAndEasy` (if socketed) | **YELLOW** (*"SSD heavily used — budget for replacement"*) |
| Reallocated / Pending / Uncorrectable Sectors > 0 (HDD) or Media Errors > 0 (NVMe) | `Critical` | Depends on count & socket | `> 0` uncorrectable / growing media errors → **RED** |
| Unsafe Shutdowns disproportionately high (> 200 and > 20% of power cycles) | `Info` / `Warning` | `NotApplicable` | Advisory on hard-shutdown history |
| NVMe running at degraded PCIe link (e.g., x1/Gen1 on Gen3/4 drive) | `Warning` | `ModerateRepair` | **YELLOW** (check slot/thermal pad/BIOS) |
| Free M.2 / SATA expansion slot available | `Positive` | `NotApplicable` | Highlighted as upgrade win |
| Drive Temp >= 70°C at idle | `Warning` | `ModerateRepair` | **YELLOW** (missing thermal pad / airflow issue) |

### 4.3 Battery & Power
| Condition | Severity | Fixability | Effect |
| :--- | :--- | :--- | :--- |
| Battery missing when model expects internal battery, or reports `0%` health / dead cells | `Warning` / `Critical` | `CheapAndEasy`–`ModerateRepair` | **YELLOW** (*"Needs Heavy Work"*) unless combined with board power faults → **RED** |
| Health < 60% | `Warning` | `CheapAndEasy` (removable) / `ModerateRepair` (glued) | **YELLOW** (*"Needs new battery — use for \$50–80 off"*) |
| Health 60–79% | `Warning` | `CheapAndEasy` | **YELLOW** (*"Noticeable battery wear"*) |
| Health 80–89% | `Info` | `NotApplicable` | **GREEN** (normal used wear) |
| Health >= 90% | `Positive` | `NotApplicable` | **GREEN** (*"Battery barely broken in"*) |
| Cycle Count >= 800 (with degraded health) | `Warning` | `ModerateRepair` | Reinforces battery replacement note |
| AC Adapter significantly under-wattage (< 75% of expected) | `Warning` | `CheapAndEasy` | **YELLOW** (*"Wrong/underpowered charger attached"*) |

### 4.4 Memory & Upgradeability
| Condition | Severity | Fixability | Effect |
| :--- | :--- | :--- | :--- |
| Total RAM <= 8 GB AND `0` free upgradable slots (fully soldered or all slots maxed) | `Warning` | `PermanentOrExpensive` | **YELLOW** (*"Stuck at 8GB forever — no upgrade path"*) |
| Total RAM <= 8 GB AND `>= 1` empty SODIMM slot | `Info` | `CheapAndEasy` | **GREEN** or soft **Info** (*"8GB now, 1 empty slot makes 16GB+ cheap"*) |
| Total RAM >= 16 GB in Dual-Channel | `Positive` | `NotApplicable` | Highlighted as strength |
| Single-channel mismatch with populated + empty slot | `Info` | `CheapAndEasy` | Noted as easy performance boost |

### 4.5 GPU, CPU & Thermals
| Condition | Severity | Fixability | Effect |
| :--- | :--- | :--- | :--- |
| Discrete GPU present on bus with error/disabled/Code 43/missing driver failure | `Critical` | `PermanentOrExpensive` | **Instant RED** (*"Dead or failing discrete GPU"*) |
| CPU idle temperature >= 80°C or active `PROCHOT`/thermal throttling at idle | `Critical` | `ModerateRepair` | **RED** (*"Severe idle overheating — blocked fan, dead pump, or failing cooling"*) |
| CPU idle temperature 65–79°C | `Warning` | `ModerateRepair` | **YELLOW** (*"Runs hot at idle — likely needs fan cleaning & repaste"*) |
| Fan RPM = 0 during 20s stress check (when machine has active fan) | `Critical` | `ModerateRepair` | **RED** (*"Dead cooling fan"*) |

### 4.6 Compound "Money Pit" Rule
Even if no single finding is `Critical`, **`>= 3` distinct `Warning` findings across different subsystems** (e.g., cooked battery + dying SSD + overheating CPU + soldered 8GB RAM) automatically escalates to **YELLOW ("Needs Heavy Work")** or **RED ("Money Pit / Parts Only")** depending on total estimated repairability.

### 4.7 Planned Rules (`Phase 12` / Track B)
| Condition | Severity | Fixability | Effect |
| :--- | :--- | :--- | :--- |
| BIOS supervisor / setup password enabled (`bios_password_set == true`) | `Critical` | `DealbreakerLock` | **Instant RED** (*"BIOS password locked — ask seller to clear before paying"*) |
| RAM integrity sweep detects `bit_errors > 0` | `Critical` | `ModerateRepair` (socketed) / `PermanentOrExpensive` (soldered) | **Instant RED** (*"Memory errors detected — faulty RAM stick or board channel"*) |
| Linux SATA SMART `Reallocated_Sector_Ct > 0` or `Current_Pending_Sector > 0` or `Offline_Uncorrectable > 0` | `Critical` | `CheapAndEasy` | **RED** (*"Failing SATA drive with bad sectors — replace immediately"*) |
| 60s battery drain test shows `>= 5%` drop under light load or severe voltage sag | `Warning` | `CheapAndEasy` | **YELLOW** (*"Rapid battery drain under light load — unstable cells"*) |
| Wi-Fi adapter present and connected with RSSI `<= -80 dBm` or Bluetooth radio fault | `Warning` | `CheapAndEasy` | **YELLOW** (*"Weak Wi-Fi signal or radio fault — check internal antenna cables"*) |
