<div align="center">
  <img src="assets/app-icon.png" width="96" height="96" alt="GoodAsNew app icon" />
  <h1>GoodAsNew</h1>
  <p><strong>Is that second-hand laptop actually good as new?</strong></p>
  <p>
    A lightweight, zero-install, 100% offline hardware inspection app and companion CLI built for buying, selling, and trading used laptops on <strong>Windows</strong>, <strong>macOS</strong>, and <strong>Linux</strong>.
  </p>
  <p>
    <a href="https://github.com/mhdztr/GoodAsNew/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/mhdztr/GoodAsNew/ci.yml?branch=main&style=flat-square&label=CI" alt="CI status" /></a>
    <a href="https://github.com/mhdztr/GoodAsNew/actions/workflows/security.yml"><img src="https://img.shields.io/github/actions/workflow/status/mhdztr/GoodAsNew/security.yml?branch=main&style=flat-square&label=Security%20Audit" alt="Security Audit status" /></a>
    <img src="https://img.shields.io/badge/Platforms-Windows%20%7C%20macOS%20%7C%20Linux-27272A?style=flat-square" alt="Platforms: Windows, macOS, Linux" />
    <img src="https://img.shields.io/badge/Network-100%25%20Offline-22C55E?style=flat-square" alt="100% Offline, Zero Telemetry" />
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-3F3F46?style=flat-square" alt="MIT License" /></a>
  </p>
</div>

---

Drop **GoodAsNew** onto a USB flash drive, run it directly on a seller's machine without installing anything, and get a straight-talking **Green / Yellow / Red** verdict in seconds. Open the concise meetup screen for an instant go/no-go decision, or switch to the deep-dive dossier for raw SMART endurance, SMBIOS RAM slot maps, EDID panel IDs, and corporate lock checks.

## The Verdict System

Existing tools either dump cryptic raw tables or flash scary alarms over harmless wear. **GoodAsNew** separates cheap, fixable maintenance from permanent hardware or ownership dealbreakers:

| Zone | Example Verdicts | What It Means |
| :--- | :--- | :--- |
| **Green** | *Actually Good As New*, *Clean machine* | No dealbreakers found; healthy battery, clean ownership, and solid storage health. |
| **Yellow** | *Solid bones, needs love*, *Negotiate hard*, *Needs heavy work* | Fixable wear or upgrade ceilings (e.g., worn replaceable battery, 8 GB soldered RAM, warm idle thermals) with clear negotiation leverage. |
| **Red** | *Corporate brick*, *Hard pass*, *Parts laptop only*, *Walk away* | Reserved for real dealbreakers: MDM/Autopilot/DEP enrollment, Activation Lock, failing SSDs with media errors, dead discrete GPUs (`Code 43`), or stacked critical faults. |

---

## What GoodAsNew Checks

| Subsystem | Inspected Telemetry & Dealbreakers |
| :--- | :--- |
| **Ownership & Locks** | Windows Intune/MDM, Autopilot, Domain Join, Computrace (`rpcnet`), BitLocker, TPM, Secure Boot, and OS license channel (`Retail`/`OEM`/`KMS`); macOS DEP/MDM, Activation Lock, and FileVault; Linux TPM 2.0, UEFI Secure Boot, and LUKS. |
| **Battery & Charger** | Design vs. full-charge capacity health %, cycle count, voltage, live draw, AC/USB-PD wattage check, and automatic filtering of wireless peripherals (e.g., game controllers). |
| **Storage & Free Bays** | NVMe, SATA, and eMMC health, remaining life %, TBW, power-on hours, unsafe shutdowns, media/bad sectors, PCIe Gen & lane width throttling, idle temps, and available M.2/SATA bays. |
| **Memory & Upgradeability** | Exact slot-by-slot map: SODIMM vs. soldered (`Row of chips` / Apple Unified), occupied vs. free slots, DDR/LPDDR speed, dual-channel status, and maximum platform RAM. |
| **GPU, CPU & Thermals** | Integrated & discrete GPU health (catches disabled or `Code 43` discrete GPUs), core/thread topology, caches, virtualization flags, idle temperatures, fan RPMs, and throttling state. |
| **Display Authenticity (EDID)** | Exact LCD panel model ID (e.g., `B140HAN01.3`, `N156HRA-EA1`) to spot cheap TN panel swaps, native resolution, refresh rate (Hz), physical diagonal size, and color bit depth. |
| **Connectivity & Firmware** | Physical Wi-Fi adapter & standard (`Wi-Fi 5`/`6`/`6E`/`7`), Ethernet adapter, and BIOS/UEFI vendor, version, and release date. |

---

## Privacy Shield & Zero-Wall Design

- **100% Offline, Zero Telemetry:** Makes zero outbound network calls, phones home to nothing, and leaves no background services behind.
- **Privacy Shield ON by Default:** Automatically masks chassis/board serial numbers, drive serials, MAC addresses, and hostnames across terminal output and exported reports (`--no-redact` opts out).
- **No Admin Wall on Launch:** Opens immediately at standard user privileges. Metrics gated by OS permissions (such as raw Linux NVMe SMART ioctls or SMBIOS tables) are flagged transparently without blocking the rest of the scan.

---

## Companion CLI Usage

```bash
# Concise 10-second meetup verdict (Privacy Shield ON)
goodasnew

# Full hardware deep-dive breakdown
goodasnew --full

# Export self-contained offline HTML or Markdown dossier
goodasnew --export html -o inspection.html
goodasnew --export md -o listing-notes.md

# Machine-readable JSON output
goodasnew --json

# Reveal full serial numbers and MAC addresses
goodasnew --full --no-redact

# Print OS-specific command for a Tier-2 elevated scan
goodasnew --elevate-hint
```

---

## Tech Stack

<p>
  <img src="https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Tauri_v2-24C8D8?style=flat-square&logo=tauri&logoColor=181A1D" alt="Tauri v2" />
  <img src="https://img.shields.io/badge/Svelte_5-FF3E00?style=flat-square&logo=svelte&logoColor=white" alt="Svelte 5" />
  <img src="https://img.shields.io/badge/TypeScript-3178C6?style=flat-square&logo=typescript&logoColor=white" alt="TypeScript" />
  <img src="https://img.shields.io/badge/Tailwind_CSS_v4-06B6D4?style=flat-square&logo=tailwindcss&logoColor=white" alt="Tailwind CSS v4" />
</p>

| Layer | Technology | Role |
| :--- | :--- | :--- |
| **Core Engine** | Rust (`goodasnew-core`) | OS-agnostic `SystemReport` schema, zero-unsafe SMBIOS/EDID/NVMe binary parsers, Verdict Engine, Privacy Shield redactor, and HTML/Markdown exporters |
| **OS Telemetry** | Native Rust Probes | Direct Linux `sysfs`/DMI/DRM/NVMe ioctls, Windows Win32 (`GetSystemFirmwareTable`, `IOCTL_STORAGE_QUERY_PROPERTY`, CIM/Registry), and macOS `sysctl`/`ioreg`/`system_profiler`/`profiles` |
| **Companion CLI** | Rust (`goodasnew-cli`) | Standalone `~666 KB` release binary with ANSI terminal UI and report exports |
| **Desktop App** | Tauri v2 + Svelte 5 + Tailwind CSS v4 + Lucide | Native OS WebView shell targeting `< 10 MB` portable binaries with zero Electron bloat |

---

## Repository Structure

```text
GoodAsNew/
├── assets/                   # Vector emblem and brand assets
├── crates/
│   ├── core/                 # Schema, Verdict Engine, SMBIOS/EDID/NVMe parsers, exporters
│   ├── probe-linux/          # Native Linux hardware probes
│   ├── probe-windows/        # Native Windows hardware probes
│   ├── probe-macos/          # Native macOS hardware probes
│   └── cli/                  # Standalone companion CLI (`goodasnew`)
├── apps/
│   └── desktop/              # Tauri v2 + Svelte 5 + Tailwind CSS v4 desktop app
├── fixtures/                 # Anonymized real-world laptop snapshots for automated testing
└── packaging/                # Scoop, Winget, Homebrew, and AUR package manifests
```

---

## Downloads & Portable Usage

Download the latest portable binaries, OS installers, and companion CLI from [GitHub Releases](https://github.com/mhdztr/GoodAsNew/releases):

- **Windows:** `GoodAsNew-portable-windows-x64.exe` (zero-install USB portable), `GoodAsNew_1.3.0_x64-setup.exe`, or `goodasnew-cli-windows-x64.exe`
- **macOS:** `GoodAsNew_1.3.0_universal.dmg` (Apple Silicon + Intel) or `goodasnew-cli-macos-universal.tar.gz`
- **Linux:** `GoodAsNew_1.3.0_amd64.AppImage`, `.deb`, or `goodasnew-linux-x64.tar.gz`
- **Multi-OS USB Kit:** `GoodAsNew-USB-Kit-v1.3.0.zip` (all 3 operating systems + `reports/` + `START_HERE.txt` in one archive)

All release artifacts ship with verified `SHA256SUMS.txt`. Package manifests for Scoop, Winget, Homebrew, and Arch AUR live in [`packaging/`](packaging/).

---

## Building from Source

### Prerequisites

- **Rust** stable toolchain (`rustc` / `cargo`)
- **Node.js 20+** and **pnpm**
- **Linux desktop builds:** WebKitGTK and GTK3 development headers (`libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf`)

### Build & Test

```bash
# Desktop UI typecheck and production bundle
cd apps/desktop
pnpm install
pnpm check
pnpm build

# Workspace formatting, lint, and tests
cd ../..
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Build size-optimized standalone CLI
cargo build --release -p goodasnew-cli
```

---

## Contributing, Security & License

- Read [CONTRIBUTING.md](CONTRIBUTING.md) and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) before opening a pull request.
- Report security or privacy issues privately via [SECURITY.md](SECURITY.md).
- Licensed under the [MIT License](LICENSE).
