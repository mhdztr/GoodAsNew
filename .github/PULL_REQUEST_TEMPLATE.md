## Summary
<!-- What does this PR change, and which phase in .agents/PHASES.md does it advance? -->

## Verification
- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] `pnpm check && pnpm build` (if UI changed)
- [ ] Updated `.agents/CHANGELOG.md` and `.agents/PHASES.md`
- [ ] No unredacted hardware serials or network calls added
