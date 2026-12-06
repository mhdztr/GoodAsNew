# CHANGELOG.md — GoodAsNew

All notable changes to this project will be documented in this file.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Conventional Commits](https://www.conventionalcommits.org/).

---

## [Unreleased]

### Changed (2026-12-06 — CI & Dependency Maintenance)
- Updated GitHub Actions (`actions/checkout@v7`, `actions/setup-node@v7`, `pnpm/action-setup@v6` with pnpm `12`, `actions/upload-artifact@v7`, `actions/download-artifact@v8`) to resolve CI `pnpm` v9/v12 workspace mismatch.
- Upgraded desktop dependencies (`lucide-svelte` `1.0.1`, `typescript` `6.0.3`, `@sveltejs/vite-plugin-svelte` `6.2.4`, `vite` `6.4.6`) and added `apps/desktop/src/vite-env.d.ts` for TypeScript 6 strict side-effect CSS imports.

### Added (2026-12-06 — Phase 0 Initialization)
- Created `GoodAsNew` project workspace in `/home/pinefeast/Projects/GoodAsNew`.
- Copied 46+ design, animation, and review skills from `Nakhoda` into `.agents/skills/`, `.agent/`, and `skills/`.
- Authored living project documentation in `.agents/`: `AGENTS.md`, `PRD.md`, `SCORING.md`, `ARCHITECTURE.md`, `DATA_SCHEMA.md`, `DESIGN.md`, `PRIVACY.md`, `PHASES.md` (10-phase roadmap), and `CHANGELOG.md`.
- Added mandatory AI entry pointers (`AGENTS.md`, `CLAUDE.md`, `.github/copilot-instructions.md`, `.agent/rules/always-read-agents.md`) enforcing `.agents/` read/write discipline on every iteration.
- Added full GitHub repository setup: MIT `LICENSE`, `README.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `.gitignore`, issue/PR templates, `dependabot.yml`, and CI/Release/Security GitHub Actions workflows.
- Scaffolded size-optimized Rust workspace (`crates/core`, `crates/probe-linux`, `crates/probe-windows`, `crates/probe-macos`, `crates/cli`) and Tauri v2 + Svelte 5 + Tailwind v4 desktop app (`apps/desktop`) following `.agents/DESIGN.md`.
- Verified Phase 0 baseline: `pnpm check`, `pnpm build`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (5 unit tests), and `goodasnew --version` all pass.
- Updated Git workflow policy so agents commit and push strictly as the local Git user (`mhdztr`) with zero AI attribution/co-author trailers, and published `mhdztr/GoodAsNew` on GitHub.
