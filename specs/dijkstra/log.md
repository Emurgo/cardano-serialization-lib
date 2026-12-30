# Log

## rule

This log tracks human attention and effort through the migration.

`next` is what humans are expected to do or execute.

`done` lists what has been done so far. A file or spec existing does not mean the work on it is finished.

`done` appends new entries at the TOP, with an incrementing simple counter.

New done entries are added at the top with the next number, written as literal text rather than a markdown ordered list, so the numbers stay put.

## next

- specs for next steps to be added (e.g. builder changes, new builders required, nested transactions, etc)
- [WIP] specs review on high level yet. mempool_transaction and block_transaction moved into [03_SERIALIZATION_VARIANCE.md](migration/03_SERIALIZATION_VARIANCE.md) as serialization variances on existing Transaction
- [WIP] CHANGES.md human review, potential more small explainers added for better context (both humans and agents) on purpose of changes.

## done

46\. Verified spec entry: 04 1.1.1 header_body

45\. Updated 04 1.1.1 header_body to carry serialization_format in JSON as a required field, so a JSON round trip keeps the CBOR format. PartialEq includes the format again. Derived JSON decoding does not reject Dijkstra with two VRF certs. See DIJK-0028

44\. Decided to abandon JSON compatibility between major library versions. JSON is reliable only within one major version, and CBOR parsing and round trips are kept across versions where possible. Removed the JSON compatibility handling from 04 1.1.1 header_body, which now has one JSON shape with header_version_info and the new fields. The CBOR round trip through serialization_format stays. Removed the old JSON mapping from DIJK-0027. See DIJK-0028

43\. Updated 04 1.1.1 header_body to keep one HeaderBody and one shared decoder with a hidden serialization_format (HeaderBodySerdeFormat::Conway or Dijkstra), so both layouts round-trip. The Conway format ignores the new fields and writes header_version_info as protocol_version in JSON. Dijkstra CBOR uses the 12-item CDDL layout, and new_dijkstra builds Dijkstra headers. Renamed the 03 transaction format enum to TransactionSerdeFormat. See DIJK-0027

42\. Implemented spec entry: 04 1.1.1.1 vrf_cert

41\. Verified spec entry: 04 1.1.1.1 vrf_cert

40\. Implemented spec entry: 02 2.2.1 guards

39\. Implemented spec entry: 02 2.2 transaction_body

38\. Implemented spec entry: 01 2.2.8.1.5 max_pledge_leverage

37\. Remaining 02 and 03 spec entries marked verified (2026-12-28)

36\. Moved 2.2.7 starting_account_balance_intervals from 01 to 00 and marked it verified done. Removed the StartingAccountBalanceIntervals alias, so AccountBalanceIntervals covers both maps. See DIJK-0025

35\. Allowed an empty AccountBalanceIntervals map, and so an empty StartingAccountBalanceIntervals map, in 01 2.2.6 account_balance_intervals and 01 2.2.7 starting_account_balance_intervals. Emptiness is checked at transaction building, and body encoding in 02 2.2 transaction_body omits an empty map. See DIJK-0024

34\. Implemented spec entries: 01 2.2.6.1 account_balance_interval; 01 2.2.6 account_balance_intervals; 01 2.2.7 starting_account_balance_intervals

33\. Verified spec entries: 02 2.2.2.3.1 pool_params; 02 2.2.8.1 protocol_param_update. Merged 02 2.6 language into 02 2.5 script as 2.5 script and 2.6 language. See DIJK-0023

32\. Allowed an empty DirectDeposits map in 01 2.2.5 direct_deposits. Emptiness is checked at transaction building, and body encoding in 02 2.2 transaction_body omits an empty map. See DIJK-0022

31\. Implemented spec entry: 01 2.2.5 direct_deposits

30\. Implemented spec entry: 01 2.2.4 required_top_level_guards

29\. Proposed code was updated ahead of implementation from the drift check. Spec entries changed: 01 2.2.4 required_top_level_guards; 01 2.2.5 direct_deposits; 01 2.2.6.1 account_balance_interval; 01 2.2.6 account_balance_intervals; 01 2.2.8.1.5 max_pledge_leverage; 02 2.2.1 guards; 02 2.2.2.3.1 pool_params; 02 2.2.8.1 protocol_param_update; 02 2.6 language; 02 2.5 script; 03 1.2.1 block_transaction and 2.1 mempool_transaction; 04 1.1.1 header_body; 04 1. block; 04 2.3 transaction_witness_set. JSON-form decisions still open: 02 2.2.2.3.1 pool_params `bls_key` as `Option<Option<BlsKey>>`; 02 2.2.8.1 protocol_param_update `peras_bootstrap_round` as `Option<Option<u32>>`. See DIJK-0018, DIJK-0019, DIJK-0020, DIJK-0021

28\. Implemented spec entries: 01 1.1.1.2 header_version_info; 01 1.1.1.3 eb_references_announcement; 01 1.2.2.1 leios_signature; 01 1.2.2 leios_certificate; 01 1.2.3 peras_certificate; 01 1.2 block_body; 01 1.3 eb_references. Verified spec entries: 02 2.2 transaction_body; 02 2.2.1 guards

27\. All entries in the 01 spec are verified

26\. All 00 spec entries are done. Some required a note in [doc/ERA_COMPATIBILITY.md](../../doc/ERA_COMPATIBILITY.md). The others are just no-op

25\. The proposed code was re-audited and fixed. Spec entries changed: 01 1.1.1.2 header_version_info; 01 1.2.2 leios_certificate; 01 1.2 block_body; 01 1.3 eb_references; 01 2.2.2.3.1.1 bls_key; 01 2.2.4 required_top_level_guards; 01 2.2.5 direct_deposits; 01 2.2.6.1 account_balance_interval; 01 2.2.8.1.5 max_pledge_leverage; 01 2.5.1.1 script_require_guard; 02 2.2 transaction_body; 02 2.2.1 guards; 02 2.2.2.3.1 pool_params; 02 2.2.8.1 protocol_param_update; 02 2.3 transaction_witness_set; 03 1.2.1 block_transaction and 2.1 mempool_transaction; 04 1.1.1 header_body; 04 1. block; 04 2.2.3.2 sub_transaction_body; 04 2.2.3 sub_transactions

24\. The log was audited and the next section was cleaned of already finished things: review the 2.2.8.1.4 positive_interval move to 00_NO_CHANGE.md; review the 2.2.8.1.3 max_word32 and 2.2.8.1.2 positive_word32 move to 00_NO_CHANGE.md; review the 1.3.1 nonempty_omap_sized16 move to 00_NO_CHANGE.md; review the 1.1.1.2 header_version_info move back to 01_ZERO_CONFLICT.md; 04_INCOMPATIBLE_CHANGE.md created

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
