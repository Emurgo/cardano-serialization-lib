# Log

## rule

This log tracks human attention and effort through the migration.

`next` is what humans are expected to do or execute.

`done` lists what has been done so far. A file or spec existing does not mean the work on it is finished.

`done` appends new entries at the TOP, with an incrementing simple counter.

New done entries are added at the top with the next number, written as literal text rather than a markdown ordered list, so the numbers stay put.

## next

- [WIP] review the [2.2.8.1.4 positive_interval](CHANGES.md#22814-positive_interval) move to [00_NO_CHANGE.md](migration/00_NO_CHANGE.md#--22814-positive_interval). The user decided `UnitInterval` covers these interval types, and positive is a decoder constraint
- [WIP] review the [2.2.8.1.3 max_word32](CHANGES.md#22813-max_word32) and [2.2.8.1.2 positive_word32](CHANGES.md#22812-positive_word32) move to [00_NO_CHANGE.md](migration/00_NO_CHANGE.md#--22813-max_word32). The user decided a `u32` already covers the bound, and positive is a decoder constraint
- [WIP] review the [2.2.6.1 account_balance_interval](CHANGES.md#2261-account_balance_interval) accessors in [01_ZERO_CONFLICT.md](migration/01_ZERO_CONFLICT.md#--2261-account_balance_interval). The user asked for `get_*` readers and exact/range tests
- [WIP] review the [1.3.1 nonempty_omap_sized16](CHANGES.md#131-nonempty_omap_sized16) move to [00_NO_CHANGE.md](migration/00_NO_CHANGE.md#--131-nonempty_omap_sized16). The user decided this CDDL container is not a standalone library type
- [WIP] review the [1.1.1.2 header_version_info](CHANGES.md#1112-header_version_info) move back to [01_ZERO_CONFLICT.md](migration/01_ZERO_CONFLICT.md#--1112-header_version_info). The user decided the code must reflect the existing header-slot meaning with a new type
- [04_INCOMPATIBLE_CHANGE.md](migration/04_INCOMPATIBLE_CHANGE.md) created
- specs for next steps to be added (e.g. builder changes, new builders required, nested transactions, etc)
- [WIP] specs review on high level yet. mempool_transaction and block_transaction moved into [03_SERIALIZATION_VARIANCE.md](migration/03_SERIALIZATION_VARIANCE.md) as serialization variances on existing Transaction
- [WIP] CHANGES.md human review, potential more small explainers added for better context (both humans and agents) on purpose of changes.

## done

23\. Specs were re-audited against CHANGES. Parent and summary headings now have spec references

22\. CHANGES were re-audited against the Conway and Dijkstra CDDLs. The audit findings were fixed

21\. All explainers were audited and fixed

20\. Moved 2.2.8.1.4 positive_interval from 01 to 00 and marked it verified. UnitInterval covers these interval types. Positive is a decoder constraint. See DIJK-0009

19\. Moved 2.2.8.1.3 max_word32 and 2.2.8.1.2 positive_word32 from 01 to 00. A u32 already covers the bound. Positive is a decoder constraint. See DIJK-0008

18\. Updated 2.2.6.1 account_balance_interval accessors: `as_exact` becomes `get_exact`; added exact/range tests and bound getters. See DIJK-0007

17\. Moved 1.3.1 nonempty_omap_sized16 from 01 to 00. The container is not a standalone protocol entity. EbReferences covers the map. See DIJK-0006

16\. Decided header_version_info: Conway already used that slot for the same semantics. Dijkstra only renames. New type HeaderVersionInfo moves back to 01. See DIJK-0005

15\. Marked 1.1.1.2 header_version_info unverified again. The meaning change still needs consideration, including whether code must reflect it

14\. Added migration spec 04_incompatible_change for remaining CHANGES.md sections that old bytes cannot keep, or that remove old types

13\. Added new migration spec 03_serialization_variance with block_tx and mempool_tx moved there as a unified update on existing Transaction

12\. Added status tracking to migration spec entries: unverified/verified (means human been on it) + proposal/done (if applied)

11\. 00_no_change migration spec added for when CDDL change is compatible with existing code. Might still require comments and docs or whatever. But not functional change.

10\. this log added

9\. dijkstra folder organized

8\. 99_decisions initiated in migration, to track ANY human decisions about the proposal spec changes

7\. Migration specs initiated with 01_zero_conflict and 02_compatible_expand, these are draft proposals

6\. Explainer docs created for new plutus redeemer type and for leios RB/EBs

5\. Explanations found and linked for nearly all changes with no CIP reference

4\. CDDL changes matched to reference CIPs

3\. audit of CDDL changes performed

2\. Protocol changes organized in a structured document

1\. conway > dijkstra CDDL analyzed for changes
