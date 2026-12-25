# Agent rules

Rules for editing proposal specs in this folder.

## DECISIONS REQUIRED

Any change to an existing proposal spec (for example `01_ZERO_CONFLICT.md`) that STRUCTURALLY changes how that change is reflected in the code MUST append a record in `99_DECISIONS.md`. Structural means the type shape, form, API, location, or meaning is changing.

The record MUST have a unique sequential identifier, for example `DIJK-0001`. The record MUST explain WHY the change should be done and what the motivation is, so the reason is preserved and not accidentally changed back.

The updated section in the proposal spec MUST then reference the decision record, like: `See previous decisions: [DIJK-0001](link)`.
