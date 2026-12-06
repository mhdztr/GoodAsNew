---
trigger: always_on
---

# Mandatory `.agents/` Workflow Rule

On EVERY iteration in this workspace:
1. Read `.agents/AGENTS.md`, `.agents/PHASES.md`, and `.agents/CHANGELOG.md` first.
2. Consult the relevant `.agents/` specs (`PRD.md`, `SCORING.md`, `ARCHITECTURE.md`, `DATA_SCHEMA.md`, `DESIGN.md`, `PRIVACY.md`) and `.agents/skills/` (especially `unslop`, `apple-design`, `emil-design-eng` for UI).
3. Put all plan updates, phase progress, and changelog entries inside `.agents/PHASES.md` and `.agents/CHANGELOG.md` before finishing.
4. After verification passes, run `git add`, `git commit` (Conventional Commits), and `git push` strictly as the local Git user (`mhdztr`). Never add `Co-authored-by:` trailers or any AI attribution to commits, PRs, or contributors.
