# Leios blocks

**Ouroboros Linear Leios** is a throughput layer on top of Praos. Slot leaders still make ordinary Praos blocks. When those blocks cannot carry the waiting txs, the same producer can also make a second, larger block of extra txs. A stake committee votes on that extra block. If enough stake votes yes, a later Praos block certifies it and those txs enter the ledger.

“Linear” here is the design in [CIP-0164](https://github.com/cardano-foundation/CIPs/tree/master/CIP-0164), titled Ouroboros Linear Leios: one endorser block per ranking block, announced by that ranking block, certified by a later ranking block. The chain of ranking blocks stays the chain that fork choice follows.

## Ranking block vs endorser block

**Ranking block (RB)** is the Praos block, renamed. It still has a header, KES signature, VRF, and a body. The RB chain is what nodes sync, rank, and select. Leios only extends the RB so it can announce and later certify an endorser block.

**Endorser block (EB)** is not a chain block. It is an ordered map from tx hash to tx size:

```
eb_references = nonempty_omap_sized16<hash32, uint .size 4>
```

The EB is that map. Its id is the hash of those bytes. It holds references, not full tx bodies, so nodes reuse txs they already have and fetch only the missing ones. The announcing RB’s producer makes the EB. Empty EBs should not be announced.

EBs never become separate on-chain blocks. Certified EB txs apply to the ledger just before the certifying RB. Chain selection still uses RB density only.

See [1.3 eb_references](../CHANGES.md#13-eb_references).

## How one EB gets onto the ledger

1. A pool wins a slot, produces an RB, and may announce an EB in the RB header: `[eb_hash, eb_size]`.
2. Nodes fetch the EB map, then any referenced txs they lack.
3. After an announcement window, the epoch committee (top `N_c` pools by stake) validates the EB against the ledger state of the announcing RB and votes.
4. If votes cover at least quorum `τ` of active stake (CIP example: 75%), the EB is certified. Votes aggregate into one bitfield plus one BLS signature.
5. A later RB in the same epoch may include that certificate only if it is at least `ceil((3·L_hdr + L_vote + L_diff) / slotLength)` slots after the announcing RB. CIP Step 5 says a certifying RB contains either a certificate or its own transactions, and that when a certificate is included, no further transactions are allowed. The Clients section says a cert block's on-chain body is empty by convention. The State Transitions section says RBs can include both certificates and their own transactions. If the next RB comes too soon, the EB is dropped. An EB announced by the last RB of an epoch is never certified.

Inclusion is opportunistic. Some EBs die because the next RB arrives before certification finishes. An RB with no certificate may still carry txs itself.

## Other Leios pieces in CHANGES.md

These are the Dijkstra encodings that only make sense once RB and EB are clear.

### Header

See [1.1.1 header_body](../CHANGES.md#111-header_body) and [1.1.1.3 eb_references_announcement](../CHANGES.md#1113-eb_references_announcement).

- `block_body_contains_leios_cert`: this RB certifies the EB announced by the previous RB. The EB hash is already on the previous header.
- `eb_references_announcement / nil`: this RB announces a new EB. `eb_size` is the size of the reference map, not of the txs. Both header fields are always present so the header has a fixed shape.

### Body

See [1.2 block_body](../CHANGES.md#12-block_body) and [1.2.2 leios_certificate](../CHANGES.md#122-leios_certificate).

- `leios_certificate / nil`: `[signers bitfield, 48-byte BLS signature]`. Always a slot in the body. Wallets do not build this.
- CIP-0164’s ranking-block CDDL stops at the Leios cert. Dijkstra also has a Peras cert slot from CIP-0140. That is a separate protocol.

### Votes stay off-chain

CHANGES.md only records the on-chain certificate. A vote is `[announcing_rb_hash, voter_id, signature]`. The certificate does not repeat the EB hash; nodes take the announcing RB from chain context.

### Pool registration

See [2.2.2.3 pool_registration_cert](../CHANGES.md#2223-pool_registration_cert).

Voting needs a third pool key beside VRF and KES. It rides in optional `bls_key` on pool params: pubkey plus proof of possession, to stop rogue-key attacks on BLS aggregates. Omit or `nil` keeps Conway registrations valid. A top-stake pool with no valid key still sits on the committee, but that seat cannot sign.

CIP-0164 CDDL uses compressed MinSig sizes: 96-byte G2 key, 48-byte proof. The upstream ledger CDDL uses uncompressed BLS12-381 points: a 192-byte G2 pubkey and a 96-byte G1 proof. This library follows the ledger encoding.

### header_version_info

See [1.1.1.2 header_version_info](../CHANGES.md#1112-header_version_info).

CIP-0164 swaps `protocol_version` for this pair in the header CDDL. Ledger meaning: field 0 is the producer’s highest supported major; field 1 is a self-reported software tag. Hard-fork votes still use `protocol_version`. CIP-0164 requires a new major because Leios changes consensus. CHANGES.md notes that hard-fork initiation may name major 13 for the Dijkstra era. Ledger era bounds set Dijkstra `ProtVerLow` and `ProtVerHigh` to 12. Intersect hard-fork planning names Phase 1 as protocol version 12.

### Protocol params 40–48

See [2.2.8.1 protocol_param_update](../CHANGES.md#2281-protocol_param_update).

Timing in milliseconds: announcement, vote, diffusion. Then committee size, quorum, max EB map size, max EB tx size, max EB ex units, max ref-script size per EB. Those caps exist so EBs and their txs can diffuse and validate in time.

### Hard fork

See [2.2.8.2 protocol_version](../CHANGES.md#2282-protocol_version).

Leios changes how a valid chain is built, so it needs a new major and a new ledger era.

### What wallets can ignore

Tx builders that never touch blocks stay on the mempool format. Header announcements, certificates, and `eb_references` are for nodes, chain-sync, and indexers. Pool operators who want a voting seat must re-register with `bls_key`.
