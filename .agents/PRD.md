# PRD.md — GoodAsNew Product Requirements Document

## 1. Product Vision & Positioning

**GoodAsNew** is a lightweight, zero-install, cross-platform hardware inspection and dealbreaker detector built for people buying, selling, or trading second-hand laptops (plus refurbishers and r/hardwareswap / Marketplace flippers).

Existing hardware tools fall into two unusable extremes for a 5-minute coffee-shop meetup:
1. Bloated 150 MB+ suites with installers, ads, background services, or telemetry.
2. Cryptic raw dumps (`HWiNFO`, `smartctl`, `ioreg`) that require deep expertise to interpret under pressure.

**GoodAsNew** drops onto a USB stick or downloads in seconds, runs in `< 500 ms` without an installer or admin prompt, and immediately delivers:
- **A selective, judgmental, persuasive Verdict Banner** (Green / Yellow / Red) explaining *what's actually wrong*, whether it's *cheaply fixable vs permanent*, and what leverage a buyer has.
- **Concise "10-Second Meetup" Dashboard** with plain-English health snapshots and upgradeability/slot availability.
- **Super Detailed Deep Dive** exposing every raw sensor, SMBIOS table, SMART attribute, EDID panel model, and security/lock state.
- **Interactive Physical Meetup Tests** + **Marketplace Listing Card (PNG)** and **Full Report (HTML/PDF/Markdown/JSON)** exports with default-ON privacy redaction.

---

## 2. Target Platforms & Form Factors

| Artifact | Target | Budget |
| :--- | :--- | :--- |
| Desktop Portable App | Windows x64/ARM64 (`.exe`), macOS Universal (`.dmg`/`.app`), Linux x64 (`.AppImage`, `.tar.gz`) | `< 10 MB` binary, `< 70 MB` RAM |
| Companion CLI | `goodasnew` binary for Windows, macOS, Linux | `< 4 MB` binary, `< 15 MB` RAM |

---

## 3. Dual-Mode User Experience

### 3.1 Mode 1 — Concise ("10-Second Meetup Screen")
Designed to be read across a cafe table in 10 seconds:
1. **Verdict Inspection Seal (Top Banner):**
   - Clear **GREEN**, **YELLOW**, or **RED** zone classification.
   - Candid headline + persuasive, realistic explanation (e.g., *"Needs heavy work: battery is cooked at 54% and storage is small, but both are socketed — use for \$60–80 off"* rather than robotic *"WARNING"* or crying *"DON'T BUY"* over a \$40 battery).
2. **Chassis Identity Header:**
   - Exact model (e.g., *ThinkPad X1 Carbon Gen 10*, *MacBook Pro 14" M2 Pro*), CPU tier, OS, BIOS/manufacture age, and a masked Serial Number with one-click reveal.
3. **4 Core Health & Upgradeability Cards:**
   - **Battery & Power:** Health %, cycle count, design vs current mWh, AC adapter wattage check.
   - **Storage & Slots:** Drive health %, TBW, power-on hours, SMART status, plus free M.2/SATA slot visibility.
   - **Memory & Upgradeability:** Total RAM, speed, Dual/Single channel, **exact free vs occupied vs soldered slot count**.
   - **Trust & Red Flags:** Locks/MDM, dead/disabled dGPU, panel swap clues, thermal throttling.

### 3.2 Mode 2 — Super Detailed ("Pro / Deep Dive")
Tabbed/searchable hardware dossier with copy-to-clipboard on every row and plain-English hover explanations:
- **CPU & Thermals:** Architecture, P/E core topology, clocks, caches, VT-x/AMD-V, live temps, fan RPM, throttle flags.
- **Memory:** Full per-DIMM slot map (slot locator, manufacturer, part number, serial masked, DDR generation, MT/s, soldered vs SODIMM, max supported RAM).
- **Storage:** Per-drive bus/protocol (NVMe PCIe Gen & negotiated lane width vs max width, SATA, eMMC), controller, firmware, full raw SMART table with decoded meanings.
- **Battery:** Chemistry, manufacturer, manufacture date, design vs full-charge vs remaining mWh, voltage, live Watt draw, cycle count.
- **Display (EDID):** Exact panel model ID (e.g., `B140HAN01.3`), manufacturer code, native resolution, refresh rate (Hz), physical diagonal size, bit depth, HDR capability.
- **GPU:** iGPU & dGPU models, VRAM size/type, driver version, PCIe link width, device health/error state.
- **Connectivity & Ports:** Wi-Fi chipset (Intel AX210 vs budget Realtek, CNVi/soldered vs M.2), Bluetooth version, Ethernet link, USB4/Thunderbolt controllers.
- **Ownership, Locks & Security:** BIOS/UEFI vendor & date, Secure Boot, TPM 2.0, MDM/Autopilot/DEP, Activation Lock/Find My, BitLocker/FileVault, Computrace/Absolute clues, OS license channel.

---

## 4. Complete "Check Everything" Dealbreaker Matrix

| Category | Required Checks | Dealbreaker / Leverage Value |
| :--- | :--- | :--- |
| **Battery & Power** | Health %, Cycle Count, Design vs Full Charge mWh, Voltage, Live draw, Chemistry, Mfr Date, AC Adapter Wattage | Catches swollen/dead batteries, reset counters, and cheap underpowered chargers |
| **Storage & Slots** | NVMe PCIe Gen & lane width (`x4` vs `x2`), SATA, eMMC; Wear/Life %, TBW, Power-On Hours, Unsafe Shutdowns, Media/Reallocated/Pending Sectors, Available Spare %, Temp, **Free M.2/SATA slots** | Catches dying SSDs, throttled slots, and hidden soldered-only storage |
| **Memory & Slots** | Total & usable RAM, Speed (MT/s), Type, Dual-Channel status, **Occupied vs Empty vs Soldered slots**, Max platform RAM | Separates easy \$25 upgrades from permanently crippled 8GB soldered laptops |
| **CPU & Thermals** | Model, Gen, Core/Thread topology, Caches, Virtualization, Idle Temps, Fan RPM, `PROCHOT`/Thermal/Power throttle flags | Catches dried paste, dead fans, or defective heatsinks |
| **GPU** | iGPU + dGPU presence, VRAM, Driver, PCIe link, **Dead/Disabled/Code-43 dGPU detection** | Catches classic "gaming laptop with dead RTX GPU" scams |
| **Display (EDID)** | Exact Panel Model ID, Resolution, Hz, Physical inches, Bit Depth, HDR | Catches aftermarket low-gamut TN swaps on IPS/OLED listings |
| **Ownership & Locks** | Windows MDM/Intune/Autopilot/Domain/BitLocker/Computrace/License; macOS DEP/MDM/Activation Lock/FileVault/SIP; Linux Secure Boot/TPM/BIOS age | Instant walk-away protection against stolen or corporate-locked laptops |
| **Connectivity & Chassis** | Model, SKU, Board Rev, BIOS Date, Serial (masked), Wi-Fi chip + socketed vs soldered, BT, Ethernet, Thunderbolt/USB4 | Verifies exact generation/SKU and repairability |

---

## 5. Interactive Physical Meetup Tests (Built-In)

Quick 1-minute physical checks whose results feed into the exported report:
1. **Dead Pixel & Backlight Bleed Tester:** Fullscreen solid color cycler (`Red`, `Green`, `Blue`, `White`, `Black`, `50% Gray`, gradient).
2. **Keyboard Tester:** Visual ANSI/ISO key grid highlighting pressed keys + flagging stuck or chattering keys.
3. **Audio & Mic Test:** Left/right stereo pan + low-frequency speaker rattle test + live microphone input meter.
4. **Webcam & Trackpad Test:** Instant camera preview + trackpad pointer/scroll/click check.
5. **Quick 20-Second Stress & Fan Check:** Optional controlled CPU load to verify fans spin cleanly without grinding and thermals stabilize.
6. **Physical Port & Body Checklist:** Tap-to-mark checklist for USB-A/C ports, HDMI, audio jack, SD slot, hinges, and chassis condition.

---

## 6. Exports, CLI & Privacy

- **Privacy Shield (ON by default):** Redacts Serial Numbers, MAC addresses, Hostnames, Usernames, and OS Product Keys across screenshots and exports.
- **Marketplace Listing Card (PNG):** Crisp, high-contrast summary image designed for Facebook Marketplace, eBay, Carousell, and Reddit (`r/hardwareswap`).
- **Full Diagnostic Report:** Self-contained HTML, print-ready PDF, Markdown, and raw/redacted JSON.
- **Companion CLI (`goodasnew`):** Scriptable terminal output (`--concise`, `--full`, `--json`, `--export`, `--redact/--no-redact`) for refurbishers and power users.

---

## 7. Planned Expansion (`v1.2–v1.4` — Tracks A, B & C)

Full engineering specifications live in `.agents/ROADMAP_V2.md`:

- **Track A — Meetup & Buyer Trust (`v1.2`):** Side-by-side laptop comparison (`Compare` mode), tamper-evident SHA-256 verification fingerprint (`GAN-XXXX-XXXX-XXXX`) on PNG/HTML/MD exports, offline asking-price & repair-cost negotiation calculator, and a live 60-second battery drain + USB-C PD charger handshake test.
- **Track B — Deeper Hardware & Scammer Traps (`v1.3`):** Native Linux SATA SMART (`SG_IO`) and macOS NVMe SMART (`IONVMeSMARTInterface`), display refresh/motion & touchscreen digitizer grid testers, BIOS supervisor password / firmware lock detection, Wi-Fi RSSI + Bluetooth radio sanity checks (catching detached antennas), and a bounded 15-second RAM integrity sweep.
- **Track C — Flipper & Refurbisher Workflow (`v1.4`):** Opt-in local inspection history + batch CSV inventory export, CLI `goodasnew diff before.json after.json` refurbishment proof reports, and a single multi-OS `GoodAsNew-USB-Kit.zip` release bundle.
