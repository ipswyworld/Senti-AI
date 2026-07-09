# Product

## Register

product

## Users

Senti's own staff, not Senti's customers: superadmins, C-suite (CEO/CTO/CFO/CIO/CDO/CAIO/CISO/CRO/CCO/CLO/CMO and more), department directors, engineers, security/compliance officers, HR, support, and operations — signing in daily to actually run the company. Roughly 140 distinct roles across 9 categories (leadership, engineering, data/ML, product/business, finance, security/governance, customer support, HR, system). Each signs into the exact same shell; the workspace assembles differently per role, department, permissions, and current context (incidents, feature flags, environment).

## Product Purpose

The Senti Control Centre is the operating headquarters of Senti — not an admin dashboard bolted onto the product, but the system staff actually use to manage people, the AI workforce, infrastructure, customers, finance, security, and operations. Its own design philosophy (captured in the project's planning history) is explicit: one adaptive UI template assembled per signed-in identity, not dozens of role-specific dashboards maintained in parallel. Success looks like: a CFO and a Security Director both open the same URL and each sees exactly the workspace their job needs, with no separate app to build or maintain per role.

## Brand Personality

Precise and authoritative. Terminal-native, dense-but-legible, engineered — closer to a trading terminal or a mission-control console than a friendly SaaS admin template. It should read as a serious instrument, not a consumer app wearing a suit.

Explicitly NOT: generic cheerful SaaS-cream admin dashboards, rounded-everything friendliness, decorative gradients or glassmorphism for their own sake, anything that could be mistaken for a demo/template rather than an operating system for a real fintech company.

## Design Principles

- **One shell, many workspaces.** The adaptive-workspace model is the whole point — components (nav, widgets, quick actions, AI panel) assemble from role/department/permissions/context, never a second hardcoded dashboard per role.
- **Density with legibility, not density with clutter.** This is a tool for people making financial and security decisions all day; information density is a feature, but every dense screen still needs real hierarchy, not just smaller text.
- **Show state, not chrome.** Given the "operating headquarters" framing, the UI's job is to surface what's actually happening (incidents, approvals, alerts, live metrics) — decoration that doesn't carry information is waste.
- **Trustworthy over trendy.** This runs a regulated fintech's internal operations; visual choices should read as engineered and dependable over demonstrative or trend-chasing.
- **Same rules regardless of role.** A CEO's workspace and a support agent's workspace should feel like the same product wearing different data, not two different products.

## Accessibility & Inclusion

WCAG AA baseline: ≥4.5:1 text contrast (including placeholder text), full keyboard navigation, `prefers-reduced-motion` respected throughout. No additional constraints specified beyond the standard professional-tool baseline.
