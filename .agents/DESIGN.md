# DESIGN.md — GoodAsNew Visual & Interaction System

> Grounded in `.agents/skills/unslop/SKILL.md`, `.agents/skills/apple-design/SKILL.md`, and `.agents/skills/emil-design-eng/SKILL.md`. Every UI screen and exported card MUST pass every rule below.

---

## 1. Design Direction

- **Product:** Lightweight, zero-install second-hand laptop inspector for buyers, sellers, and refurbishers.
- **Character:** `exact, candid, bench-tested`.
- **World:** Precision repair bench, optical inspection loupe, anodized graphite instrument panel, crisp diagnostic spec sheet.
- **Key Moments (where richness lives):**
  1. **Verdict Inspection Seal** — The single top-level Green / Yellow / Red verdict card carrying clear semantic color, candid headline, and persuasive repair/negotiation summary.
  2. **Hardware & Slot Map** — Visual representation of occupied vs empty vs soldered RAM and storage slots, plus battery wear gauge.
- **Signature Detail:** Tabular monospace telemetry tags (`tabular-nums`), `1px` caliper hairline dividers, and live **Privacy Shield** blur over sensitive identifiers.

---

## 2. Spacing & Grid

- Strictly **4px base grid**: `4, 8, 12, 16, 20, 24, 32, 40, 48`.
- Card internal padding: `20px` or `24px`. Compact panels / sidebar: `16px`. Window outer gutter: `24px`.
- Equal things share equal heights, gaps, and radii. Icons, labels, and numeric readouts sit in strictly aligned columns.

---

## 3. Color Palette (One Neutral Ramp + Quiet Chrome)

### Dark Bench Theme (Default)
- `--bg-canvas`: `#111214` (anodized graphite)
- `--bg-surface`: `#181A1D` (card / instrument panel)
- `--bg-elevated`: `#202328` (hover / active surface step)
- `--border-hairline`: `rgba(244, 244, 245, 0.08)`
- `--text-primary`: `#F4F4F5`
- `--text-secondary`: `#A1A1AA`
- `--text-muted`: `#71717A`

### Light Lab Sheet Theme (Optional Toggle + Print/PDF Base)
- `--bg-canvas`: `#F7F7F8`
- `--bg-surface`: `#FFFFFF`
- `--bg-elevated`: `#EFEFF1`
- `--border-hairline`: `rgba(24, 24, 27, 0.09)`
- `--text-primary`: `#141416`
- `--text-secondary`: `#52525B`
- `--text-muted`: `#71717A`

### Semantic Status Colors (Toned Down, 4.5:1+ Contrast, Only Where Meaning Lives)
- **Green Zone (Clean):** `#22C55E` (muted surface tint `rgba(34, 197, 94, 0.10)`, border `rgba(34, 197, 94, 0.28)`)
- **Yellow Zone (Needs Work / Negotiate):** `#EAB308` (muted surface tint `rgba(234, 179, 8, 0.10)`, border `rgba(234, 179, 8, 0.28)`)
- **Red Zone (Dealbreaker / Hard Pass):** `#EF4444` (muted surface tint `rgba(239, 68, 68, 0.10)`, border `rgba(239, 68, 68, 0.28)`)

---

## 4. Typography & Copy Discipline

- **UI Font:** Native system sans (`-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif`) for instant zero-network load and OS familiarity.
- **Telemetry / Numbers Font:** System monospace (`ui-monospace, "SFMono-Regular", Menlo, Consolas, monospace`) with `font-variant-numeric: tabular-nums`.
- **Weights:** `400` (regular), `500` (medium), `600` (semibold max — no 700–900 headings).
- **Casing & Tracking:** Sentence case everywhere (`Battery health`, never `BATTERY HEALTH` with wide tracking). Negative tracking (`-0.02em`) only on large display headlines; `0` on body; slightly positive (`+0.01em`) on small mono tags.
- **Copy Rules:** Plain, exact words. No exclamation marks in interface chrome. No trailing periods on headings, buttons, or labels.

---

## 5. Icons, Radii & Motion

- **Icons:** Exclusively `lucide-svelte` at `16px` (`18px` in hero verdict) with `strokeWidth={1.5}`. One fixed-width icon box (`20px`) per row so labels align vertically.
- **Nested Radii:** Controls/buttons `8px`, inner chips/badges `6px`, cards `12px`, outer panels `16px`.
- **Motion (Apple + Emil Kowalski principles):**
  - Pointer-down feedback is instant (`transform: scale(0.98)` on `:active`, `100ms ease-out`).
  - Animate only `transform` and `opacity` — never width, height, margin, or large blurs.
  - Critically damped transitions (`cubic-bezier(0.22, 1, 0.36, 1)`, `160–240ms`), zero overshoot bounce on menus/tabs.
  - Respect `@media (prefers-reduced-motion: reduce)` unconditionally.

---

## 6. Anti-Slop Negative Prompt (Checklist Before Every UI PR)

- [ ] Zero multi-hue gradients on backgrounds, buttons, or cards.
- [ ] Zero gradient text.
- [ ] Zero colored glows, neon borders, or colored box-shadows.
- [ ] Zero emoji used as icons or decorative labels.
- [ ] Zero uppercase wide-tracked eyebrow labels.
- [ ] Zero looping/pulsing decorative animations (`animate-pulse`, `animate-ping` on static UI).
- [ ] Zero fake/placeholder numbers (`123,456`, `[X]`).
- [ ] Passes `break-ui` worst-case data stress (long ThinkPad/ASUS model names, missing sensors, desktop with no battery, 4 storage drives).
