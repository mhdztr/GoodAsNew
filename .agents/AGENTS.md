# AGENTS.md — AI Operating Manual for GoodAsNew

> **SINGLE SOURCE OF TRUTH:** All project plans, specs, architecture, schemas, scoring thresholds, design tokens, and changelogs live inside `.agents/`. Never create stray root planning docs.

---

## 1. Mandatory Start-of-Iteration Protocol

Before modifying **any** file in any iteration or session, every AI agent **MUST** read in this exact order:

1. `.agents/AGENTS.md` (this file — operating rules and constraints)
2. `.agents/PHASES.md` (active phase, checklists, blockers, next step)
3. `.agents/CHANGELOG.md` (recent changes and current baseline)
4. Domain-specific specs relevant to the task:
   - Product & dealbreaker requirements → `.agents/PRD.md`
   - Verdict scoring & tone rules → `.agents/SCORING.md`
   - Rust / Tauri architecture & OS probes → `.agents/ARCHITECTURE.md`
   - Canonical structs & JSON field names → `.agents/DATA_SCHEMA.md`
   - Visual system, spacing, color, motion, anti-slop → `.agents/DESIGN.md`
   - Offline guarantee & redaction policy → `.agents/PRIVACY.md`
   - Post-v1.1 expansion specs (Tracks A, B & C) → `.agents/ROADMAP_V2.md`

---

## 2. Mandatory End-of-Iteration Protocol

Before ending any iteration that changed code, configuration, or plans:

1. **Update `.agents/CHANGELOG.md`:** Add a concise, dated bulleted entry under `[Unreleased]` describing what was added, changed, fixed, or verified.
2. **Update `.agents/PHASES.md`:** Check off completed checklist items (`[x]`), record any discovered blockers or deferred items, and keep the active next step unambiguous.
3. **Run Verification Checks:** Ensure formatting, lint, type checks, and tests pass cleanly for every touched crate/app before reporting completion.
4. **Commit & Push (No AI Attribution):** After all verification checks pass, stage, commit (using Conventional Commits), and push changes using the local Git user identity (`mhdztr`). **NEVER** add `Co-authored-by:` trailers, AI author/committer overrides, or any AI attribution in commits, PRs, or contributors lists.

---

## 3. Mandatory Design Skills Enforcement

For **all** frontend, UI, CSS, icon, animation, or visual export work:

1. Read `.agents/DESIGN.md` first.
2. Load and apply the local design skills from `.agents/skills/`:
   - `unslop` (`.agents/skills/unslop/SKILL.md`)
   - `apple-design` (`.agents/skills/apple-design/SKILL.md`)
   - `emil-design-eng` (`.agents/skills/emil-design-eng/SKILL.md`)
   - `impeccable` (`.agents/skills/impeccable/SKILL.md`)
   - `anti-ui-slop-reviewer` (`.agents/skills/anti-ui-slop-reviewer/SKILL.md`)
   - `break-ui` (`.agents/skills/break-ui/SKILL.md`)
3. **Zero AI Slop:** No multi-hue gradients, no gradient text, no colored glows or shadows, no emoji icons in UI chrome, no uppercase wide-tracked labels, no exclamation marks in interface copy, no looping/pulsing decorative animations, and no invented or placeholder hardware figures.

---

## 4. Non-Negotiable Engineering Rules

- **Git Attribution & Workflow:** Agents are authorized to run `git add`, `git commit`, and `git push` after passing verification checks, using Conventional Commits. **NEVER** add `Co-authored-by:` trailers, AI author/committer overrides, or any AI attribution in commits, PRs, or contributors lists — commits must be authored strictly by the local Git user (`mhdztr`).
- **100% Offline & Zero Telemetry:** Never add analytics, crash reporters, auto-updaters that phone home, external font CDNs, or cloud API dependencies. GoodAsNew runs completely offline on a seller's machine from a USB drive.
- **Portable-First & Lightweight:** Target release binary size `< 10 MB` with minimal RAM footprint and `< 500 ms` Tier-1 scan speed. Never require installation or elevated privileges on startup (follow the Two-Tier Privilege Model in `.agents/ARCHITECTURE.md`).
- **Canonical Schema Discipline:** Never invent field names outside `.agents/DATA_SCHEMA.md`. If a probe or UI component needs a new hardware field, update `.agents/DATA_SCHEMA.md` first, then implement it in `crates/core`.
- **Cross-Platform Parity:** All OS-specific probing lives behind the `HardwareProbe` trait in `crates/probe-linux`, `crates/probe-windows`, and `crates/probe-macos`. `crates/core` must stay 100% OS-agnostic and unit-testable via anonymized JSON fixtures.
- **No Unsolicited Fallbacks / No Fake Data:** When a hardware metric cannot be read (e.g., locked behind Admin/root or unsupported by firmware), report `None` / `unavailable` with the reason — never fabricate or extrapolate sensor values.
- **Public README Discipline:** Never expose `.agents/`, phase numbers, dev progress checklists, or internal AI workflows in `README.md`. Keep `README.md` strictly end-user and contributor facing.
