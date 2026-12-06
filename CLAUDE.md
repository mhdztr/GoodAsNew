# Claude Code Instructions — GoodAsNew

On every turn/iteration, read `.agents/AGENTS.md`, `.agents/PHASES.md`, and `.agents/CHANGELOG.md` before taking action, and consult the relevant specs inside `.agents/` (`PRD.md`, `SCORING.md`, `ARCHITECTURE.md`, `DATA_SCHEMA.md`, `DESIGN.md`, `PRIVACY.md`).

For UI work, load the design skills in `.agents/skills/` (`unslop`, `apple-design`, `emil-design-eng`, `anti-ui-slop-reviewer`, `break-ui`) and strictly adhere to `.agents/DESIGN.md`.

Before concluding any iteration, update `.agents/CHANGELOG.md` and `.agents/PHASES.md`. After verification passes, commit (Conventional Commits) and push strictly as the local Git user (`mhdztr`), with zero `Co-authored-by:` trailers or AI attribution.
