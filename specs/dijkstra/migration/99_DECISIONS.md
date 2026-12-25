# Decisions

This file tracks architectural design decisions about implementation details. Those details change as humans modify what the specs propose.

## Tracking rule

- Simple targeted changes within the same spec and section, such as fixes to proposed code, naming, or wording, do not need a decision record.
- Any STRUCTURAL change must be accompanied by a new append-only record in this file. Structural means moving a proposed change to a higher-complexity spec, completely replacing a proposed change with another solution, or drastically changing the proposed code or API.
- Each record explains, for history: what was proposed initially, what it is changing to, and why.
- Any other change that is worth recording so it is not accidentally rolled back may also be added.
