# Architecture Decision Records

Each record explains one significant decision: its context, the options, and the consequences.

| ADR                                      | Title                    | Status   |
| ---------------------------------------- | ------------------------ | -------- |
| [0001](0001-choice-of-technology.md)     | Choice of technology     | Accepted |
| [0002](0002-localization-with-fluent.md) | Localization with Fluent | Accepted |

## When to write one

Write a record when a decision is expensive to reverse, affects several crates, or would surprise a new contributor. Examples are the i18n library, the first command station protocol, or a change to the crate layout.

## How to write one

1. Copy [template.md](template.md) to `NNNN-short-title.md`, with the next free number.
2. Open it as `Proposed`, and mark it `Accepted` when the decision is agreed.
3. Add it to the table above.

Do not rewrite an accepted record when the decision changes. Write a new one, and mark the old one `Superseded by ADR-NNNN`.
