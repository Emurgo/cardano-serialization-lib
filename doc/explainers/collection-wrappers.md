# Collection wrappers

This library exposes protocol objects to JavaScript through `wasm_bindgen`. Collection wrapper types are the standard pattern for that boundary. A list of custom class types becomes a named `#[wasm_bindgen]` class. Callers build and read that class with `new`, `len`, `get`, and `add`.

## Why the named class exists

`wasm_bindgen` cannot usefully export `Vec` of custom class types. `Transaction`, `TransactionBody`, `TransactionOutput`, and the other protocol structs are exported classes. A public `Vec<Transaction>` would not give JavaScript a usable list of those objects.

The generator this library came from, `cddl-codegen`, names the same rule. An array of non-primitives such as `[foo]` becomes a wrapper class. That class carries `len()`, `get(usize)`, and `add`. Current docs are [Wasm Differences](https://github.com/dcSpark/cddl-codegen/blob/master/docs/docs/wasm_differences.mdx). They also give the ownership reason: a bare `Vec<Foo>` argument takes ownership of every element, and `wasm_bindgen` has no `Vec<&Foo>` form. A named list class crosses as one object passed by reference.

Commit [`c06b7fa`](https://github.com/Emurgo/cardano-serialization-lib/commit/c06b7fa) (2020) already recorded the WASM limit while the library was being generated: nested `Vec` values cannot go to WASM through `wasm_bindgen`, so the generator emits wrapper types.

[Issue 276](https://github.com/Emurgo/cardano-serialization-lib/issues/276) asks in 2021 for a more idiomatic Rust API. A comment on that issue says templated types cannot go to WASM as themselves. The listed exception is `Vec<T>` when `T` is a primitive WASM can send, such as `u32`. Another comment names `ScriptHashes` as a wrapper around `Vec<T>`.

[Issue 743](https://github.com/Emurgo/cardano-serialization-lib/issues/743) records the later constraint on this API. Maintainers treated the WASM/JS surface as the hard requirement. Rust later gained iterator traits on the same Vec wrappers. The JS class methods stayed.

`#[wasm_bindgen]` on these types is the real attribute on wasm32 builds. Native builds stub it. The named types still exist in native Rust.

## The list API

A typical array wrapper is a tuple struct over `Vec<T>`:

```rust
#[wasm_bindgen]
pub struct TransactionBodies(pub(crate) Vec<TransactionBody>);
```

The methods JavaScript uses are `new`, `len`, `get`, and `add`. `get` returns a clone. `add` takes the element by reference and stores a clone. Parent methods take the wrapper by reference, matching the generator rule that a list class crosses by reference.

`TransactionBodies` is the existing peer on a Conway `Block`. `Block::transaction_bodies()` returns `TransactionBodies`. JavaScript reads `len` and `get`. Other array wrappers follow the same shape: `TransactionOutputs`, `TransactionWitnessSets`, `ScriptHashes`, `GenesisHashes`, and the rest of the homogeneous lists of custom types.

Map wrappers use the same idea with `new`, `len`, `insert`, and `get`. `Withdrawals` also has `keys()`. `AuxiliaryDataSet` has `indices()`, and it has no `keys` method. `Withdrawals::insert` takes the key by reference. `AuxiliaryDataSet::insert` takes `TransactionIndex` by value.

## Primitive vectors

A `Vec` of primitives can cross the WASM boundary. `TransactionIndexes` is `Vec<TransactionIndex>`, and `TransactionIndex` is `u32`. WASM exposes that as `Uint32Array`. On `Block`, `invalid_transactions()` is that raw vector. `transaction_bodies()` and `transaction_witness_sets()` return wrapper classes. `Vec<u8>` also crosses, as byte data.

That split is the practical test: custom class elements need a named collection; a `u32` list can stay a primitive vector.

## Sets

Some collections are CDDL sets. Types such as `TransactionInputs`, `Certificates`, and `Vkeywitnesses` store an ordered `Vec`, drop or detect duplicates, and write CBOR tag 258. They also keep whether the incoming encoding was tagged or untagged, so a round trip can restore it.

Tag 258 and dedup are extra set behavior on top of the collection type. The WASM reason still applies to those types. Each element is a custom class, so the public API is still a named `#[wasm_bindgen]` class with list-style access. Array wrappers such as `TransactionBodies` serialize as a CBOR array and skip tag 258.

## `BlockTransactions`

`Transaction` is a `#[wasm_bindgen]` class. A Dijkstra body list of full transactions is the same case as a Conway body list of `TransactionBody` values. The migration proposal `BlockTransactions(Vec<Transaction>)` follows the `TransactionBodies` pattern: a named wrapper with `new`, `len`, `get`, and `add`. Current Rust has no `BlockTransactions`. The CDDL for that field is an array, so the proposed type is the array form. Tag 258 and dedup do not belong on it.
