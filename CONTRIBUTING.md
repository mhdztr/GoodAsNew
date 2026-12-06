# Contributing to GoodAsNew

Thank you for helping make second-hand laptop trading safer and more transparent.

## Ground Rules

1. **Read `.agents/` first:** Check `.agents/PHASES.md`, `.agents/ARCHITECTURE.md`, `.agents/DATA_SCHEMA.md`, and `.agents/DESIGN.md` before writing code so changes stay aligned with the canonical schema and anti-slop design rules.
2. **Keep it 100% offline & tiny:** Do not introduce telemetry, remote fonts, network calls, or heavy dependencies.
3. **Hardware quirks are gold:** Different laptop OEMs expose battery, SMART, and SMBIOS tables in quirky ways. Real anonymized dumps belong in `fixtures/` with unit tests.

## Pull Request Checklist

- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` passes
- [ ] `cargo test --workspace` passes
- [ ] `pnpm check` and `pnpm build` in `apps/desktop` pass (for UI changes)
- [ ] Sensitive identifiers in any test fixtures are fully anonymized
- [ ] `.agents/CHANGELOG.md` and `.agents/PHASES.md` updated where relevant

## Commit Style

Use [Conventional Commits](https://www.conventionalcommits.org/):
- `feat(core): add NVMe media error dealbreaker rule`
- `probe(linux): parse SMBIOS Type 17 SODIMM slots`
- `ui(verdict): refine yellow leverage copy contrast`
- `docs: update phase 2 scoring thresholds`
