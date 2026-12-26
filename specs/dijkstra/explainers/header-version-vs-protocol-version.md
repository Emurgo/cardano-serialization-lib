# Header version vs protocol version

Conway headers carry `protocol_version`: two `uint32` values, `[major, minor]`. Dijkstra keeps that same CBOR pair in the same header slot. The pair still has the same shape as `ProtocolVersion`. Dijkstra names the pair `header_version_info`, and names the two numbers `highest_supported_major_version` and `self_reported_software_tag`.

```
header_version_info =
  [ highest_supported_major_version : uint .size 4
  , self_reported_software_tag : uint .size 4
  ]
```

See `specs/dijkstra/dijkstra.cddl` and [1.1.1.2 header_version_info](../CHANGES.md#1112-header_version_info).

## Two numbers, two jobs

The first number is the highest major the producer supports. It is not the era’s protocol version. A node sets it to the latest major it can understand, including the next hard fork it is ready for.

The second number is a software tag the producer reports about itself. The ledger does not interpret it. CIP-0203 still calls that field “minor version” because that is the term the ecosystem uses. CIP-0203 says the value is self-reported, and there is no way to validate that the block was actually produced by the software it claims.

Hard-fork actions still use the real `protocol_version`. That pair is the ledger protocol version. It is a different field from the header pair. See [2.2.8.2 protocol_version](../CHANGES.md#2282-protocol_version).

## Last Conway headers and first Dijkstra headers

Last Conway headers are not forced to `[12, ...]`. Conway headers today are usually major 11. Conway CDDL already allows 12, so a producer can advertise Dijkstra while the chain is still Conway.

Dijkstra era major is 12. First Dijkstra headers must be at least 12. They are not `[13, ...]`. A producer that already understands 13 may write 13. Major 13 is not required.

Some local notes still say Dijkstra is major 13. That does not match the ledger. Ledger `Era.hs` sets Dijkstra `ProtVerLow` and `ProtVerHigh` to 12. Intersect hard-fork planning names Phase 1 as protocol version 12.

## Why the field was renamed

The header slot used `ProtVer` even though the producer was reporting its own capability, not the ledger-state protocol version. `ProtVer` era bounds were the wrong rule for a producer-reported value.

[Ledger issue 5763](https://github.com/IntersectMBO/cardano-ledger/issues/5763) asked to change the meaning of the field to “highest protocol version that this block producer is capable of understanding”, and to decode it with a type other than `ProtVer`. [PR 6084](https://github.com/IntersectMBO/cardano-ledger/pull/6084) adds `BlockHeaderVersionInfo` on the Dijkstra header. Same wire format as `ProtVer`. Neither field is validated on decode the way `ProtVer` is.

## CIP-0164 and CIP-0203

[CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164) only swaps the name in the header CDDL, from `protocol_version` to `header_version_info`. It does not define the pair and does not say why the header stops carrying `protocol_version`.

[CIP-0203](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0203) documents the rename. Ledger rules only depend on the major version. The minor version has no impact on block validity, hard-fork initiation, or era selection. In the Dijkstra era the ledger makes this explicit: the header carries `header_version_info` instead of `protocol_version`, with the second field renamed to `self_reported_software_tag`.

## CSL `ProtocolVersion`

CSL `ProtocolVersion` can still decode the pair. The bytes match: two `u32`s, getters `major` and `minor`, no era check. Reuse hides the new names. It is misleading if a caller treats the header major as the era version. Hard-fork actions still need the real `protocol_version`.
