# User research plan

**Status: planned, not started.** No research with customers has been recorded in this repository. Until it has,
statements about what customers want are assumptions, including those in the design language.

## What we need to learn

| # | Question | Decision it changes |
|---|---|---|
| 1 | Do people understand a tax or pay figure Senti gives, and do they trust it enough to act on it? | How much working to show |
| 2 | How do people record cash and M-Pesa spending today, and when do they stop? | What the Budget screen asks for |
| 3 | Do business owners understand an item in Issues Found, and what do they do next? | Wording, order, one-click fixes |
| 4 | Which language do people want for screens and for answers: English, Kiswahili, Sheng? | Whether to translate the screens |
| 5 | What do people do when the connection drops half-way? | Offline behaviour and messages |
| 6 | Can people who use a screen reader or large text finish the main tasks? | Accessibility work beyond the automatic checks |

## Round 1: interviews and task sessions

| Group | People | Mix |
|---|---|---|
| Employed, uses M-Pesa daily | 6 | Nairobi and at least one other county; at least 2 on low-cost Android phones |
| Owner of a small business | 6 | Retail, services and one with employees |
| Bookkeeper or accountant for small businesses | 4 | At least 2 with several clients |
| Uses a screen reader or large text | 3 | In any of the groups above |

Forty-five minutes each, in the language the person prefers. A test account with made-up figures: never the person's own.

1. **Talk (15 min).** "Tell me about the last time you worked out what you owed or were owed." "Show me how you keep
   track now, without opening anything private." "When did a figure last turn out wrong? What happened?"
2. **Tasks (25 min).** Personal: record a KES 350 lunch; find how much went on food this month; ask what the PAYE is on
   a salary of KES 85,000 and explain the answer back. Business: find who owes the most; open an item in Issues Found
   and say what you would do; send an invoice. Turn the connection off during one task.
3. **Close (5 min).** "What would stop you using this?" "What was missing?"

Write down for each task: finished alone, finished with help or not finished; what the person expected; their own words.
Do not explain the screen or defend it.

## Consent and data

The Data Protection Act, 2019 applies. Have the wording checked by whoever is responsible for data protection.

- Before starting, the person agrees in writing or on the recording to: the purpose, what is recorded, who sees it,
  how long it is kept, and that they can stop or have it deleted at any time.
- Notes use a number (P01), not a name. The list that joins them is kept apart, with access for the research lead only.
- Recordings are deleted 90 days after the round's report. Nothing about a participant goes into this repository,
  a public tool or an AI model.
- Payment for time does not depend on the answers.

## After the round

Within a week: a one-page report in `docs/ux/` with what was seen, how many people it was seen with, and the decision
for each question above. Sixteen to nineteen people show problems and reasons, not percentages: do not report shares.
Then change the design language, or note that it held.

## Needed to start

- A research lead and a second note-taker
- A budget for recruitment and participants' time
- The consent form, approved
- A test environment with the made-up accounts (`tests/ui/support/data.ts` has suitable figures)
