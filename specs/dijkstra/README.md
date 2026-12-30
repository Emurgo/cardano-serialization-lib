# Dijkstra

This folder is about the new protocol version.

- [dijkstra.cddl](dijkstra.cddl) is the actual Dijkstra CDDL.
- [CHANGES.md](CHANGES.md) is the structured list of all protocol-level entity changes into the new version.
- [explainers/](explainers/) holds short explanations of some changes in the protocol.
  - [explainers/guard-scripts-and-required-top-level-guards.md](explainers/guard-scripts-and-required-top-level-guards.md) explains Plutus script purposes and how a script can run with no spend, mint, or withdrawal.
  - [explainers/leios-blocks.md](explainers/leios-blocks.md) explains ranking blocks, endorser blocks, and the other Leios pieces on the wire.
  - [explainers/header-version-vs-protocol-version.md](explainers/header-version-vs-protocol-version.md) explains why the header pair is not the era protocol version.
- [migration/](migration/) tracks the migration process.
  - [migration/README.md](migration/README.md) describes the migration plans.
  - [migration/00_NO_CHANGE.md](migration/00_NO_CHANGE.md) lists protocol CDDL changes that need no implementation change.
  - [migration/01_ZERO_CONFLICT.md](migration/01_ZERO_CONFLICT.md) lists additions that can land as new code without editing existing protocol entities.
  - [migration/02_COMPATIBLE_EXPAND.md](migration/02_COMPATIBLE_EXPAND.md) lists backward-compatible expansions of existing entities.
  - [migration/03_SERIALIZATION_VARIANCE.md](migration/03_SERIALIZATION_VARIANCE.md) lists entries where existing code already matches the format, but encoding and decoding must be updated.
  - [migration/04_INCOMPATIBLE_CHANGE.md](migration/04_INCOMPATIBLE_CHANGE.md) lists remaining changes where old bytes fail, or where old types are removed.
  - [migration/20_BUILDERS.md](migration/20_BUILDERS.md) is a draft proposal for adapting builders to Dijkstra changes.
  - [migration/99_DECISIONS.md](migration/99_DECISIONS.md) is the append-only decision log.
- [log.md](log.md) tracks human attention and effort through the migration.
