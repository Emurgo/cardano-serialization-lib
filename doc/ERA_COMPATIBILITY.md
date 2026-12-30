# Dijkstra

## nonempty_omap_sized16

See [1.3.1 nonempty_omap_sized16](../specs/dijkstra/migration/00_NO_CHANGE.md#x-131-nonempty_omap_sized16).

`nonempty_omap_sized16` is not implemented as a separate entity. It is not a standalone protocol entity available for use. See [DIJK-0006](../specs/dijkstra/migration/99_DECISIONS.md#dijk-0006).

The actual entity that uses it is `EbReferences`. That entity is implemented using underlying Rust collections. [1.3 eb_references](../specs/dijkstra/migration/01_ZERO_CONFLICT.md#x-13-eb_references) stores `EbReferences` as `LinkedHashMap<TransactionHash, u32>`.

`wasm_bindgen` cannot export a generic struct. The library already realises generic CDDL containers as concrete collections. `EbReferences` is the only Dijkstra use of this container, so there is no extra Rust type for `nonempty_omap_sized16`. The bounds live on `EbReferences`.

## starting_account_balance_intervals

See [2.2.7 starting_account_balance_intervals](../specs/dijkstra/migration/00_NO_CHANGE.md#x-227-starting_account_balance_intervals).

`starting_account_balance_intervals` is not a separate library type. Its CDDL is a complete duplicate of `account_balance_intervals`, so the library uses `AccountBalanceIntervals` for both. See [DIJK-0025](../specs/dijkstra/migration/99_DECISIONS.md#dijk-0025).

## max_word32 and positive_word32

See [2.2.8.1.3 max_word32](../specs/dijkstra/migration/00_NO_CHANGE.md#x-22813-max_word32) and [2.2.8.1.2 positive_word32](../specs/dijkstra/migration/00_NO_CHANGE.md#x-22812-positive_word32).

`max_word32` and `positive_word32` are not implemented as library types. The library uses `u32`. See [DIJK-0008](../specs/dijkstra/migration/99_DECISIONS.md#dijk-0008).

`max_word32` is `u32::MAX`, so a `u32` already complies.

`positive_word32` is `1 .. max_word32`. A `u32` holds every value in that range. Positive is a non-zero decoder constraint: decode `u32` and reject `0`. Built-in `NonZeroU32` can be used instead.

## positive_interval

See [2.2.8.1.4 positive_interval](../specs/dijkstra/migration/00_NO_CHANGE.md#x-22814-positive_interval).

`positive_interval` is not a separate library type. The library uses existing `UnitInterval` for `unit_interval`, `nonnegative_interval`, and `positive_interval`. All three are tag 30 with a 2-array of unsigned integers. See [DIJK-0009](../specs/dijkstra/migration/99_DECISIONS.md#dijk-0009).

Positive is a decoder constraint: after `UnitInterval` decode, reject a zero numerator or a zero denominator.

## slot_interval

See [2.2.8.1.6 slot_interval](../specs/dijkstra/migration/00_NO_CHANGE.md#x-22816-slot_interval).

`slot_interval` is not a separate library type. The library reuses existing `Slot32`. See [DIJK-0010](../specs/dijkstra/migration/99_DECISIONS.md#dijk-0010).

`slot_interval` is `uint .size 4`, and `Slot32` is `u32`. The encoding already matches, and `Slot32` holds every `uint .size 4` value.

## plutus_v4_script

See [2.5.2 plutus_v4_script](../specs/dijkstra/migration/00_NO_CHANGE.md#x-252-plutus_v4_script).

No Plutus script version is ever implemented as a standalone type. Each version is a version tag on generic bytes: one `PlutusScript` holds the script bytes and a `LanguageKind` tag. See [DIJK-0012](../specs/dijkstra/migration/99_DECISIONS.md#dijk-0012).

`plutus_v4_script` is `bytes`, like `plutus_v1_script`, `plutus_v2_script`, and `plutus_v3_script`. It is a `PlutusScript` tagged `LanguageKind::PlutusV4`.
