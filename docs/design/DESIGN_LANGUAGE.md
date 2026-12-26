# Design language: customer apps

For the Landing, Personal, Business and Institutional web apps and the two mobile apps. The Control Centre (staff) has
its own: `DESIGN.md` and `PRODUCT.md` in the repository root.

This records what the apps do today and the rules for changing them. What customers need from it is untested: see
[the research plan](../ux/RESEARCH_PLAN.md).

## Principles

1. **Say only what is known.** Show a figure only when the backend returned it. Loading, empty, failed and out-of-date
   are four different states, each with its own words. Never put a sample name, balance or badge where a real one goes.
2. **The number comes first.** Amount, then what it is, then how it was worked out.
3. **One accent.** The app's colour marks the main action, the current selection and focus. Everything else is neutral.
4. **Ask before anything that moves money or cannot be undone**, and name the amount and the person in the question.
5. **Built for a mid-range phone on a poor connection.** Nothing essential depends on hover, web fonts or animation.

## Colour

Each app keeps its own identity. The values live in the files below and nowhere else; components use the names.

| App | Identity | Tokens |
|---|---|---|
| Landing | Deep teal on tinted white | `apps/web/landing/tailwind.config.js` |
| Personal web | Teal `#0F766E`, dark mode `#2DD4BF` | `apps/web/personal/src/index.css` |
| Business web | Navy `#1E3A5F`, blue `#2563EB` | `apps/web/business/tailwind.config.js`, `src/index.css` |
| Institutional web | Slate, gold `#D97706` on dark only | `apps/web/institutional/tailwind.config.js`, `src/index.css` |
| Personal mobile | Teal `#0F766E` | `apps/mobile/personal/src/theme/colors.ts` |
| Business mobile | Indigo `#4F46E5` | `apps/mobile/business/src/theme/colors.ts` |

- **Text reaches 4.5:1** on the surface it sits on, placeholders and hints included.
  `python scripts/ci/check_contrast.py` checks the token pairs; `--all` prints them. Add a pair there with each new token.
- Text on a primary fill uses the "on primary" token, not white: in dark mode the fill is light.
- Meaning is never carried by colour alone. Money in and out has a sign or a word; a status has its name.
- Green, amber and red mean success, needs attention and failed or destructive. They are not decoration.

Known difference: Business is navy on the web and indigo on mobile. Choosing one is a brand decision, still open.

## Type

Plus Jakarta Sans in the apps; Public Sans with Source Serif 4 headlines on Landing. System fonts follow in every stack.

- Body text 14 to 16 px. Nothing a customer must read is under 12 px. Several Business screens still use 9 to 10 px
  labels: raise them when you touch them.
- One `h1` per page. Sentence case. Capitals only for labels of up to four words.
- Figures in columns are right-aligned with tabular numerals.

## Money, dates and words

| | Rule | Example |
|---|---|---|
| Amount | `KES`, a space, comma thousands. Cents only when they are not zero or the document is legal | KES 25,400 |
| Negative | Minus sign before the currency | -KES 3,400 |
| Date | Day, short month, year | 3 Nov 2026 |
| Estimate | Say so, and say what it is based on | About KES 1,200, at the rate of 3 Nov |
| Old figure | Say when it was saved | Showing figures saved 3 Nov, 09:30 |

- Plain English a person reads once. "Money in", not "inflow". Explain a tax term the first time it appears on a page.
- A button says what it does: "Save transaction", not "OK".
- An error says what happened, whether anything was saved, and what to do next. No codes, no blame.
- Kiswahili can be chosen as the language of answers in Personal. The screens themselves are in English only.

## Layout and controls

- Spacing in steps of 4 px. Corners 8 to 16 px, fully round for main buttons.
- Touch targets at least 44 by 44 px on phones. No sideways scrolling at 360 px; wide tables scroll in their own box.
- One main action per view. Destructive actions are never the main one and are never placed next to it unlabelled.
- Every input has a visible label. Placeholders are examples, not labels.
- Focus is always visible. Everything works from the keyboard.

## Motion

Short (up to about 300 ms) and only to show what changed. Content is visible without it. With "reduce motion" on,
changes are immediate.

## Answers from Senti

- Senti's words are visibly different from figures taken from the customer's records.
- An answer that used the calculation engine can show the working; one that did not must not look as if it had.
- Senti does not know: it says so, and says what it would need.
- An action Senti proposes is a proposal until the person confirms it.

## Before merging a screen

- [ ] Loading, empty, error, offline and long-text states exist
- [ ] `check_contrast.py` passes and `tests/ui` covers the main flow
- [ ] Works at 360 px, with the keyboard and with reduced motion
- [ ] No invented data
