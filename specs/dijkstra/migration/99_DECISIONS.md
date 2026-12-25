# Decisions

This file tracks architectural design decisions about implementation details. Those details change as humans modify what the specs propose.

## Tracking rule

- Simple targeted changes within the same spec and section, such as fixes to proposed code, naming, or wording, do not need a decision record.
- Any STRUCTURAL change must be accompanied by a new append-only record in this file. Structural means moving a proposed change to a higher-complexity spec, completely replacing a proposed change with another solution, or drastically changing the proposed code or API.
- Each record explains, for history: what was proposed initially, what it is changing to, and why.
- Any other change that is worth recording so it is not accidentally rolled back may also be added.

## DIJK-0001

CHANGE: `1.1.1.2 header_version_info` moved from `01_ZERO_CONFLICT.md` to `00_NO_CHANGE.md`. The proposal now reuses the existing `ProtocolVersion` type instead of adding `HeaderVersionInfo`.

REASON: The existing `ProtocolVersion` struct is fully binary compatible with the changed CDDL type and will serve better the adaptation of any existing usage without having to change to a new type. A type alias `HeaderVersionInfo = ProtocolVersion` and duplicate getters such as `highest_supported_major_version(&self)` that would just return the major field were considered. Both were rejected for the moment as a completely unnecessary complication of the API. Unless the change brings a functional or behavioral difference, there is no need to multiply names without a purpose. Comments and documentation will be added to cover the fact that the existing entity handles both the old and the new protocol type.
