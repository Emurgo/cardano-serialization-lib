# Header version vs protocol version

Conway and earlier eras already used this header slot for producer capability. The first number was already the highest major the producer supports. The second was already a self-reported software tag. Dijkstra names that existing meaning in the header CDDL.

The main source is [ledger issue 5763](https://github.com/IntersectMBO/cardano-ledger/issues/5763). The issue is titled "Change semantics of protocol version in BlockHeader". The body says the major was already set to the highest major the node can understand, and the minor was already a self-reported software tag. The same body proposes to officially change the semantics and the decoder type.

## Same slot, same meaning

The first number was already the highest major the producer supports. It was already not the era’s protocol version. A node already set it to the latest major it could understand, including the next hard fork it was ready for.

The second number was already a software tag the producer reports about itself. The ledger already did not interpret it.

Conway named that pair `protocol_version`, and named the two numbers `major` and `minor`. The CDDL name said protocol version. The slot already carried producer capability.

Dijkstra keeps the same CBOR pair in the same header slot: two `uint .size 4` values. Dijkstra names the pair `header_version_info`, and names the two numbers `highest_supported_major_version` and `self_reported_software_tag`. Those names match the meaning the slot already had.

```
header_version_info =
  [ highest_supported_major_version : uint .size 4
  , self_reported_software_tag : uint .size 4
  ]
```

See `specs/dijkstra/dijkstra.cddl` and [1.1.1.2 header_version_info](../CHANGES.md#1112-header_version_info).

## Two numbers, two jobs

The first number is the highest major the producer supports. A node sets it to the latest major it can understand, including the next hard fork it is ready for.

The second number is a software tag the producer reports about itself. The ledger does not interpret it. CIP-0203 still calls that field “minor version” because that is the term the ecosystem uses. CIP-0203 says the value is self-reported, and there is no way to validate that the block was actually produced by the software it claims.

Hard-fork actions still use the real `protocol_version`. That pair is the ledger protocol version. It is a different field from the header pair. See [2.2.8.2 protocol_version](../CHANGES.md#2282-protocol_version).

## Last Conway headers and first Dijkstra headers

Last Conway headers are not forced to `[12, ...]`. Conway era high is 11. Issue 5763's comment says Conway BBODY currently allows 11 or 12. Conway CDDL already allows 12, so a producer can advertise Dijkstra while the chain is still Conway.

Dijkstra era major is 12. First Dijkstra headers must be at least 12. They are not `[13, ...]`. A producer that already understands 13 may write 13. Major 13 is not required.

Some local notes still say Dijkstra is major 13. That does not match the ledger. Ledger `Cardano.Ledger.Internal.Definition.Era` sets Dijkstra `ProtVerLow` and `ProtVerHigh` to 12. Dijkstra `Era.hs` re-exports the era and does not set those bounds. Intersect hard-fork planning names Phase 1 as protocol version 12.

## Why the names change

Issue 5763 is the main source. The header slot used `ProtVer` even though the producer was already reporting its own capability. `ProtVer` era bounds were the wrong rule for that already existing producer-reported value. Issue 5763 asked to record that existing meaning as “highest protocol version that this block producer is capable of understanding”, and to decode it with a type other than `ProtVer`.

[PR 6084](https://github.com/IntersectMBO/cardano-ledger/pull/6084) adds `BlockHeaderVersionInfo` on the Dijkstra header. Same wire format as `ProtVer`. Neither field is validated on decode the way `ProtVer` is.

## CIP-0164 and CIP-0203

[CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164) only swaps the name in the header CDDL, from `protocol_version` to `header_version_info`. It does not define the pair and does not say why the header stops carrying the name `protocol_version`.

[CIP-0203](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0203) documents the rename. Ledger rules only depend on the major version. The minor version has no impact on block validity, hard-fork initiation, or era selection. In the Dijkstra era the ledger makes the already existing meaning explicit: the header carries `header_version_info` instead of the name `protocol_version`, with the second field named `self_reported_software_tag`.

## CSL type

The bytes still match two `u32`s. CSL `ProtocolVersion` can still decode those bytes, with getters `major` and `minor`, and with no era check. Current `HeaderBody` still stores `protocol_version: ProtocolVersion`. That reuse hides the names that now match the existing meaning. Hard-fork actions still need the real `protocol_version`, so that type stays for governance. The migration proposal names a header-slot type, `HeaderVersionInfo`, with the Dijkstra field names. Current Rust has no `HeaderVersionInfo`.
