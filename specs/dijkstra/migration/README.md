# Dijkstra migration plans

This folder holds the plans for the total migration of the library to the Dijkstra protocol version.

Each plan lives in its own sub-spec.

These plans list and track the process of migrating the library to the Dijkstra protocol version.

The inventory of protocol changes is `specs/dijkstra/CHANGES.md`. Dijkstra CDDL is `specs/dijkstra/dijkstra.cddl`. The current library era spec is `specs/conway.cddl`. Rust protocol types live under `rust/src/protocol_types/`. CBOR codecs live under `rust/src/serialization/`. Crate-root types such as `Transaction`, `ProtocolVersion`, and `Withdrawals` live in `rust/src/lib.rs`.

Later sub-specs will cover changes that edit existing protocol entities. The first sub-spec lists only additions that can land as new code.

## Specs

- [00_NO_CHANGE.md](00_NO_CHANGE.md) - protocol CDDL changes that need no implementation change
- [01_ZERO_CONFLICT.md](01_ZERO_CONFLICT.md) - zero conflict additions to protocol entities
- [02_COMPATIBLE_EXPAND.md](02_COMPATIBLE_EXPAND.md) — backward-compatible expansions of existing entities
- [03_SERIALIZATION_VARIANCE.md](03_SERIALIZATION_VARIANCE.md) - existing types whose format already matches, but whose encoding and decoding must be updated
- [04_INCOMPATIBLE_CHANGE.md](04_INCOMPATIBLE_CHANGE.md) - remaining changes where old bytes fail, or where old types are removed
- [20_BUILDERS.md](20_BUILDERS.md) - draft proposal for adapting builders to Dijkstra changes
- [99_DECISIONS.md](99_DECISIONS.md) — append-only decision log

Agent rules for editing these proposal specs, including the mandatory decision record: [AGENTS.md](AGENTS.md).

## Spec entry statuses

Each spec entry has two independent statuses. One is review: `UNVERIFIED` or `VERIFIED`. The other is execution: `PROPOSAL` or `DONE`.

The default is `UNVERIFIED PROPOSAL`. The change is proposed. No human has reviewed it. It is not yet treated as a valid design or code approach.

After a human has reviewed the entry, mark it `VERIFIED`.

Execution stays `PROPOSAL` until the code change is applied. Then check the box and mark the entry `DONE`.

The four combinations are `UNVERIFIED PROPOSAL`, `VERIFIED PROPOSAL`, `UNVERIFIED DONE`, and `VERIFIED DONE`.

# Progress

| Spec | Verified | Done |
| --- | --- | --- |
| 00 | 11/11 | 11/11 |
| 01 | 13/13 | 13/13 |
| 02 | 9/9 | 0/9 |
| 03 | 1/1 | 0/1 |
| 04 | 0/14 | 0/14 |
| TOTAL | 34/48 | 24/48 |

# How the progress is done

[CHANGES.md](../CHANGES.md) was produced by analyzing the changes in the CDDL protocol definition from Conway to Dijkstra.

Several [explainers](../explainers/) clarify those changes. They draw on research into CIPs, the ledger definition, the node, and similar sources.

The items from CHANGES.md are split across the spec files in this folder by the compatibility of each change. Each item gets a generated proposed solution marked `UNVERIFIED PROPOSAL`.

A human reviews each proposed solution and may change it or move it to a different spec file. Once the human is happy with it, the entry is marked `VERIFIED PROPOSAL`.

The item and its tests are then implemented over several review rounds. The exact code that results may change during that process.

Whenever a human decides to change the proposed approach, a DECISION is recorded in [99_DECISIONS.md](99_DECISIONS.md) for history and later verification.

The parent folder, `specs/dijkstra`, keeps a log in [log.md](../log.md). Check it for all the steps done so far.
