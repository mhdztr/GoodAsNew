# GoodAsNew

**Is that second-hand laptop actually good as new?**

GoodAsNew is a lightweight, zero-install, 100% offline hardware inspection app and companion CLI built for buying, selling, and trading used laptops on **Windows**, **macOS**, and **Linux**.

Drop it onto a USB flash drive, run it at a meetup without touching an installer, and get a straight-talking **Green / Yellow / Red** verdict in under 5 seconds — plus every raw SMART, SMBIOS, EDID, slot availability, and corporate-lock detail when you want to dig deeper.

---

## Why GoodAsNew

- **Portable & tiny:** Built with Rust + Tauri v2 + Svelte 5 (targeting `< 10 MB` portable binaries, zero Electron bloat).
- **Selective & judgmental Verdict Engine:** Separates cheap, fixable wear (*"Battery is cooked at 54%, knock \$60 off"*) from true dealbreakers (*"Intune/Autopilot corporate lock — walk away"*).
- **Dual-Mode UI:**
  - **Concise ("10-Second Meetup"):** Verdict banner, battery/SSD health, memory & expansion slot availability, and instant red flags.
  - **Super Detailed ("Deep Dive"):** Searchable hardware tree with raw SMART attributes, EDID LCD panel IDs (catches cheap TN swaps), PCIe link widths, and BIOS/security flags.
- **Privacy Shield ON by default:** Automatically masks serial numbers, MAC addresses, hostnames, and license keys before screenshots or exports.
- **100% offline, zero telemetry:** No network calls, no analytics, no background services.

---

## Workspace Structure

```text
GoodAsNew/
├── .agents/              # Living specs, 10-phase roadmap, design tokens & changelog
├── crates/
│   ├── core/             # OS-agnostic schema, Verdict Engine, EDID/SMBIOS parsers, exporters
│   ├── probe-linux/      # Linux native probes (sysfs, DMI/SMBIOS, EDID, NVMe/SATA ioctls)
│   ├── probe-windows/    # Windows native probes (Win32 IOCTLs, DXGI, Registry EDID/MDM)
│   ├── probe-macos/      # macOS native probes (IOKit, sysctl, DEP/Activation Lock)
│   └── cli/              # Standalone companion CLI (`goodasnew`)
├── apps/
│   └── desktop/          # Tauri v2 + Svelte 5 + Tailwind v4 desktop app
└── fixtures/             # Anonymized real-world laptop snapshots for testing
```

---

## Development Quickstart

### Prerequisites
- Rust stable toolchain (`rustc` / `cargo`)
- Node.js 20+ & `pnpm`
- Linux desktop builds require WebKitGTK & GTK3 dev headers (`libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `librsvg2-dev`).

### Run Checks & Tests
```bash
# Frontend check & build
cd apps/desktop
pnpm install
pnpm check
pnpm build

# Rust workspace format, lint & tests
cd ../..
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Run companion CLI
cargo run -p goodasnew-cli -- --version
```

---

## Documentation & Roadmap

- [Master Roadmap (Phases 0–10)](.agents/PHASES.md)
- [Product Requirements](.agents/PRD.md)
- [Verdict Scoring & Thresholds](.agents/SCORING.md)
- [Technical Architecture](.agents/ARCHITECTURE.md)
- [Canonical Data Schema](.agents/DATA_SCHEMA.md)
- [Design System](.agents/DESIGN.md)
- [Privacy Policy](.agents/PRIVACY.md)
- [Contributing Guide](CONTRIBUTING.md)

---

## License

MIT — see [LICENSE](LICENSE).
