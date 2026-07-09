---
name: Senti Control Centre
description: The operating headquarters of Senti — one adaptive terminal, a different workspace per role.
colors:
  bg-primary: "#040810"
  bg-secondary: "#020609"
  bg-card: "#060C18"
  border-color: "#0A1828"
  text-primary: "#D0E8FF"
  text-secondary: "#B0C8E0"
  text-muted: "#6B8AA8"
  accent-blue: "#3B7FFF"
  accent-amber: "#F5A000"
  accent-green: "#00C896"
  accent-red: "#FF3858"
  bg-hover: "rgba(59,127,255,0.06)"
  bg-active: "rgba(59,127,255,0.12)"
  ink-on-accent: "#030810"
typography:
  display:
    fontFamily: "Syne, sans-serif"
    fontSize: "16px"
    fontWeight: 700
    lineHeight: 1.2
    letterSpacing: "normal"
  title:
    fontFamily: "Syne, sans-serif"
    fontSize: "20px"
    fontWeight: 700
    lineHeight: 1.2
  body:
    fontFamily: "Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif"
    fontSize: "11px"
    fontWeight: 500
    lineHeight: 1.4
  label:
    fontFamily: "Inter, sans-serif"
    fontSize: "8px"
    fontWeight: 700
    letterSpacing: "0.12em"
    fontFeature: "uppercase"
  mono:
    fontFamily: "JetBrains Mono, monospace"
    fontWeight: 500
rounded:
  sm: "3px"
  md: "7px"
  lg: "10px"
  full: "50%"
spacing:
  xs: "4px"
  sm: "8px"
  md: "12px"
  lg: "16px"
  xl: "24px"
components:
  button-primary:
    backgroundColor: "{colors.accent-blue}"
    textColor: "{colors.ink-on-accent}"
    rounded: "{rounded.md}"
    padding: "8px 16px"
  button-ghost:
    backgroundColor: "transparent"
    textColor: "{colors.text-muted}"
    rounded: "{rounded.md}"
    padding: "8px 16px"
  button-danger:
    backgroundColor: "rgba(255,56,88,0.15)"
    textColor: "{colors.accent-red}"
    rounded: "{rounded.md}"
    padding: "8px 16px"
  button-success:
    backgroundColor: "{colors.accent-green}"
    textColor: "{colors.ink-on-accent}"
    rounded: "{rounded.md}"
    padding: "8px 16px"
  card:
    backgroundColor: "{colors.bg-card}"
    rounded: "{rounded.lg}"
    padding: "16px"
  nav-item:
    backgroundColor: "transparent"
    textColor: "{colors.text-secondary}"
    rounded: "{rounded.md}"
    padding: "5px 8px"
  nav-item-active:
    backgroundColor: "{colors.bg-active}"
    textColor: "{colors.accent-blue}"
    rounded: "{rounded.md}"
    padding: "5px 8px"
---

# Design System: Senti Control Centre

## 1. Overview

**Creative North Star: "The Mission Control Deck"**

The Control Centre is not a SaaS admin dashboard wearing the company's logo. It's the room the company actually runs from: deep navy like a night-ops floor, an electric-blue status light for the one accent that means "this is active, this is you, this is now," dense readouts over decorative padding. Every screen assumes its reader is a professional in the middle of a workday, not a visitor being onboarded — information density is respect for their time, not a failure to simplify.

The same shell serves a superadmin, a CFO, and a support agent; only the assembled workspace changes. That constraint shapes the visual system directly: nothing here can be "designed for" one role's taste, because every role sees the same components. The system has to stay legible at 8-13px type across a hundred-plus different nav configurations, which is why hierarchy comes from weight and color, not from size alone, and why the palette stays disciplined — one accent blue doing almost all of the color work, with amber, green, and red reserved strictly for status meaning (tag/live/danger), never decoration.

This explicitly rejects: generic cheerful SaaS-cream admin templates, rounded-everything softness, decorative gradients or glassmorphism, anything that could be mistaken for a demo template rather than the instrument a real fintech runs on.

**Key Characteristics:**
- Deep, near-black navy field with a single electric-blue accent — not a "dark mode toggle," the actual designed state
- Extreme type density (8-13px is the system's normal range, not an edge case)
- Syne for anything that identifies (logo, page titles, modal titles); Inter for everything that's read; JetBrains Mono reserved for numeric/technical readouts
- Flat surfaces, border-separated, no drop shadows anywhere
- Status color is earned, not decorative: amber = brand tag, green = live/success, red = danger/alert, blue = active/selected — never used interchangeably

## 2. Colors

A near-monochrome navy field with one working accent and three status colors on strict duty, not a "palette" in the decorative sense.

### Primary
- **Signal Blue** (#3B7FFF): the one accent. Primary buttons, active nav state, focus/selection, links. Used sparingly enough that when it appears, it means "this is the active thing."

### Neutral
- **Void** (#040810): primary page background — the deepest layer.
- **Deep Void** (#020609): sidebar/topbar background — one step darker than the page, establishing the shell as a frame around content, not content itself.
- **Console Card** (#060C18): card and modal surface — one step lighter than the page, the only depth cue in a shadow-free system.
- **Circuit Line** (#0A1828): all borders and dividers.
- **Ice** (#D0E8FF): primary text — titles, active values, anything that must read first.
- **Signal Haze** (#B0C8E0): secondary/body text — the system's default reading color.
- **Dim Channel** (#6B8AA8): muted text — labels, hints, disabled, timestamps. (Originally #3A5570, measured at ~2.6:1 against Void — below even the 3:1 large-text floor. Lightened to clear 4.5:1 against the PRODUCT.md WCAG AA commitment.)

### Named Rules
**The One Signal Rule.** Signal Blue is the only color used for interaction state (active, hover-to-active, focus, links, primary actions). If a second "accent" color starts appearing on interactive elements, that's drift — route it back to blue or make it a status color, not a second accent.

**The Status-Only Rule.** Amber (#F5A000), Green (#00C896), and Red (#FF3858) never decorate. Amber marks the platform tag/badge. Green marks live/success/positive-state pulses. Red marks danger/alert/notification-count. None of the three appears on a button, card, or heading unless that specific state is true.

### Light Theme

Dark is the default, designed state (see Key Characteristics), but light mode is a real second experience, not a color-inverted fallback — it stays in the same cool blue-gray family the brand uses (PRODUCT.md's anti-references explicitly rule out generic SaaS-cream), and keeps dark mode's structural logic (the shell reads one step more "recessed" than the content in both themes).

- **Background** `#EAEFF5` (primary), `#DEE6EF` (shell/secondary), `#FFFFFF` (card) — cool blue-gray, never warm/cream.
- **Border** `#C2CEDC`.
- **Text** `#0B1524` (primary, a near-black navy — the same ink family as dark mode's near-black background, inverted), `#33465C` (secondary), `#4F6B84` (muted).
- **Text-safe accent variants.** The saturated accent/status hues (#3B7FFF, #00C896, #F5A000, #FF3858) were tuned only against Void and fail WCAG AA badly as text on a light background (measured: blue 3.21:1, green 1.87:1, amber 1.83:1, red 3.05:1 — all well under the 4.5:1 floor). Rather than change the brand hues themselves, each has a deepened, light-mode-specific text variant used anywhere the color IS the foreground (Badge text, active nav, links, status values): `--accent-blue-text` (#2A5CCC, 5.19:1), `--accent-green-text` (#007A55, 4.64:1), `--accent-amber-text` (#8A5C00, 5.03:1), `--accent-red-text` (#C81E42, 4.88:1). Backgrounds, borders, and translucent fills keep the original saturated hues unchanged in both themes — this variant exists purely for the text-contrast case. In dark mode all four `-text` variants alias directly to their shared token since the originals already clear AA there (5.41/9.46/9.26/5.69:1).
- **`--ink-on-accent` (#030810).** A separate, theme-independent case: white text sitting directly *on* a solid accent fill (button labels, badge-circle counts, avatar initials) — not text on the page background. Every accent hue fails badly with white text regardless of theme (blue 3.71:1, red 3.52:1, green 2.16:1, amber 2.12:1, since the fill color itself doesn't change between themes) but clears comfortably with near-black (5.42–9.47:1). This single dark ink, not four separate light/dark variants, replaces white across every solid-fill button and badge.

## 3. Typography

**Display Font:** Syne (weights 600/700/800), with sans-serif fallback
**Body Font:** Inter (weights 300-700), with system-sans fallback (`-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto`)
**Label/Mono Font:** JetBrains Mono (weights 400/500), for numeric and technical readouts specifically

**Character:** Syne's geometric weight gives page titles and the sidebar wordmark a stamped, engineered quality against the otherwise-quiet Inter body copy — the pairing reads as "instrument panel," not "blog." JetBrains Mono is reserved, not decorative: it shows up where a value needs to be scanned digit-by-digit (IDs, timestamps, metrics), not in prose.

### Hierarchy
- **Title** (700 weight, 20px, 1.2 line-height, Syne): page-level `<h1>`, one per screen, via `PageHeader`.
- **Display** (700 weight, 16px, 1.2 line-height, Syne): the sidebar wordmark and modal titles — identifies, doesn't explain.
- **Body** (500 weight, 11px, 1.4 line-height, Inter): the system's default text size. Nearly everything reads at 11px; this is deliberate density, not an oversight.
- **Label** (700 weight, 8px, uppercase, 0.12em tracking, Inter): nav category headers, form field labels, badges. The smallest text in the system — earns its size only because tracking and weight keep it legible.

### Named Rules
**The 11px Default Rule.** Body text is 11px unless there's a specific reason to go smaller (labels) or larger (titles). Don't reach for 13-14px "for readability" — that reads as the system losing its nerve, and breaks the density every other screen commits to.

**The Uppercase-Earns-Its-Keep Rule.** All-caps + letter-spacing is reserved for short labels (nav categories, badges, field labels) — never body copy, never anything longer than 3-4 words. It's a wayfinding device here, not a decorative flourish.

## 4. Elevation

Flat by default. No `box-shadow` appears anywhere in the sampled component set (cards, modals, dropdowns) — depth is conveyed entirely through the three-step neutral ramp (Deep Void → Void → Console Card) and 1px borders, the way a physical console panel uses material and seam lines rather than cast shadow. This is confirmed as the intended rule, not an oversight to fix.

### Named Rules
**The No-Shadow Rule.** Depth comes from background-layer stepping (`bg-secondary` → `bg-primary` → `bg-card`) and `border-color` hairlines, never from `box-shadow`. A component asking "how do I make this feel elevated" should reach for a lighter background step or a border, not a shadow.

## 5. Components

### Buttons
- **Shape:** 7px radius (`rounded.md`), consistent across all variants.
- **Primary:** Signal Blue background, `--ink-on-accent` text, no border. Padding scales by size (`sm` 5px/10px, `md` 8px/16px, `lg` 10px/22px); font scales 10-13px alongside. 700 weight always — buttons are never light-weight.
- **Ghost:** transparent background, muted text, 1px border-color border. The default for secondary/tertiary actions.
- **Danger:** translucent red background (`rgba(255,56,88,.15)`), red text (`--accent-red-text`), red-tinted border — never solid red fill; the translucency keeps it from competing with an actual alert state.
- **Success:** solid green background, `--ink-on-accent` text — matching the system's "green means positive/live" convention.
- **Disabled:** 0.5 opacity across all variants, cursor `not-allowed`, no other treatment change.

### Cards / Containers
- **Corner Style:** 10px radius (`rounded.lg`), one step larger than buttons — cards read as containers, buttons as controls.
- **Background:** Console Card (#060C18).
- **Shadow Strategy:** none — see Elevation.
- **Border:** 1px, border-color.
- **Internal Padding:** 16px, with 14px bottom margin between stacked cards.

### Inputs / Fields
- **Style:** Void background (one step darker than the card it sits in, reversing the usual lighter-means-interactive pattern — here darker means "you can type here," a deliberate console-style inversion), 1px border-color border, 7px radius.
- **Focus:** `outline: 2px solid var(--accent-blue) !important; outline-offset: 2px` on `:focus-visible`, applied globally to inputs, buttons, links, and `[role="option"]`/`[tabindex]` elements. The base `Input`/`Select` components in `PageHeader.tsx` also had their inline `outline:'none'` removed directly rather than relying solely on the override.
- **Labels:** always the Label typography role (8px, uppercase, tracked), positioned above the field via `FormField`, never inline or floating.

### Navigation
- **Structure:** fixed 220px sidebar, category-grouped (uppercase Label-style section headers: INFRASTRUCTURE, ML & MODELS, PLATFORM, SECURITY, COMPLIANCE, TEAM & OPS, etc.), items resolved dynamically per role's assigned workspace template.
- **Item style:** 6px radius, 5px/8px padding, 11px/500-weight text, Signal Haze color at rest.
- **Hover:** `bg-hover` (blue at 6% opacity) background, text brightens to Ice.
- **Active:** `bg-active` (blue at 12% opacity) background, text becomes Signal Blue, weight jumps to 700 — the only place weight itself carries interactive state.
- **Icons:** single Unicode glyphs (◎ ♡ ⬆ ☁ ⚠ ⇄ ◫ ◇ ✓ ⚑ ⊛ ◈, etc.), not an icon font or SVG library, despite `lucide-react` being an installed dependency. Consistent across the whole nav, but worth a deliberate decision (see Do's and Don'ts) rather than continuing by inertia.

### Status Indicators
- **Live pulse:** 6px circle, Success green, `pulse` keyframe animation (opacity 1→0.3→1, 2s infinite) — used specifically for "this is live right now" states.
- **Notification badge:** 14px circle, Danger red, white 8px/700-weight count, positioned top-right-absolute over its parent icon.
- **Role tag:** small pill (3px radius), translucent Signal Blue background + border, Signal Blue text, uppercase — used to show a user's active role/context inline.
- **Toast:** transient, self-dismissing (6s) notification card, bottom-right, `role="status" aria-live="polite"`, stacks up to 4 — the visible counterpart to the notification bell for one-off mutation feedback (approve/reject, save, etc.).

## 6. Do's and Don'ts

### Do:
- **Do** keep body text at 11px (Inter, 500 weight) as the system default; treat any drift toward 13-14px as a regression, not a readability fix.
- **Do** use Signal Blue (#3B7FFF) as the only interactive-state color — active nav, primary buttons, focus, links.
- **Do** convey depth through the three-step background ramp (#020609 → #040810 → #060C18) and 1px borders, never `box-shadow`.
- **Do** reserve amber/green/red strictly for their earned status meanings (tag/live/danger) — never as decoration or a fourth "accent."
- **Do** use Syne only where something is being identified (page title, wordmark, modal title) — never in body copy or buttons.
- **Do** keep uppercase+tracked text to labels and nav categories, 3-4 words max.

### Don't:
- **Don't** introduce a second accent color alongside Signal Blue. If something needs to stand out, use weight, the existing status colors (if the meaning actually applies), or spacing — not a new hue.
- **Don't** add `box-shadow` anywhere, including "just for the modal." The no-shadow rule is a system commitment, not a default that hasn't been overridden yet.
- **Don't** round corners past 10px (cards) or below 3px (small pills/badges) — the radius scale is intentionally narrow; a 16-20px "friendly" radius on any component would read as an off-brand SaaS template, exactly what this system explicitly rejects.
- **Don't** let body text creep above 12px "for readability." The density is the design; solve real readability problems with hierarchy (weight, color) and spacing, not larger type.
- **Don't** use gradient text, glassmorphism, or any decorative blur/glow — none currently exist in the system and none fit the mission-control-deck read.
- **Don't** ship an input or interactive element with no visible `:focus-visible` state — a global rule now covers this; don't add a new inline `outline:'none'` without also relying on or extending it.
- **Don't** use the raw saturated accent/status hex values as text color. Use the `-text` variant (`--accent-blue-text`, `--accent-green-text`, `--accent-amber-text`, `--accent-red-text`) for foreground/text cases; reserve the raw hues for backgrounds, borders, and translucent fills.
