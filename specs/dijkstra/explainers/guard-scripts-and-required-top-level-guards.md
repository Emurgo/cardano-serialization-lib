# Guard scripts

A Plutus script has no built-in kind. The same bytes can run for different **purposes**. The ledger picks the purpose from the transaction action that requires the script.

## Script purposes

Conway already had three purposes besides spend, mint, and withdrawal. They show up as redeemer tags:

| Tag | Purpose | Ledger action that runs the script |
|---|---|---|
| 0 | spend | consume a UTxO locked at that script |
| 1 | mint | mint or burn under that policy |
| 2 | cert | certificate whose credential is that script |
| 3 | reward | withdraw from a reward account whose credential is that script |
| 4 | voting | vote as a script DRep or script committee voter |
| 5 | proposing | governance proposal whose return address is that script |

Dijkstra CDDL keeps those tags and adds tag 6, `guarding`:

```
redeemer_tag =
  0 ; spend
  / 1 ; mint
  / 2 ; cert
  / 3 ; reward
  / 4 ; voting
  / 5 ; proposing
  / 6 ; guarding
```

See `specs/dijkstra/dijkstra.cddl` and [2.3.2.2 redeemer_tag](../CHANGES.md#2322-redeemer_tag).

## Running a script with no spend, mint, or withdrawal

In Conway, cert, vote, and propose already do that. A script DRep can vote. A script stake credential can delegate. A script return address can submit a proposal. None of those need a spend, a mint, or a withdrawal.

Field 14 covers a fourth case that Conway lacked: run this script because the transaction says so. Before Dijkstra, apps faked that with a dummy spend, a dummy mint, or a withdraw-zero from a staking script. Withdraw-zero still counts as a withdrawal, so the staking script runs under the reward purpose.

CIP-0112 adds **guarding**. Field 14 becomes `guards`. A key credential still means this key must sign. A script credential means this script must run. The Plutus guard gets a redeemer with tag 6, indexed into `guards`. The script can inspect the whole transaction and fail it. It does not need a UTxO, a mint, or a reward account.

That is why [2.2.1 guards](../CHANGES.md#221-guards) says field 14 replaces dummy spends and withdraw-zero. The usage line names spend, mint, and withdrawal because those were the three workarounds. Cert, vote, and propose were already real ledger actions. Guard is the new purpose whose only trigger is that this credential is listed.

## Required top-level guards

A sub-transaction maps a `credential` to optional Plutus data in `required_top_level_guards`:

```
required_top_level_guards = {+ credential => plutus_data/ nil}
```

See `specs/dijkstra/dijkstra.cddl` and [2.2.4 required_top_level_guards](../CHANGES.md#224-required_top_level_guards).

The parent must list those credentials in top-level `guards`. Top-level `guards` are a set of credentials. For a Plutus guard, the parent supplies the guarding redeemer.

The child datum is data the Guard can read. It is not the redeemer, and it is not the script argument in the redeemer sense. The parent still chooses the redeemer. The Guard still receives that redeemer and the script context.

A Plutus credential must carry a datum. A key hash or native script must not. A key hash listed in `guards` must sign.

The field has no purpose tag. The listed script runs with the Guard purpose.

If several sub-transactions list the same script with different datums, the script runs once.

Plutus V4 exposes those datums on the top transaction info, keyed by the transaction that supplied each one.

CIP-0118 says the field is sub-transaction only. Current CDDL and Haskell put key 24 on both bodies. The Agda record `TxBody` has `txRequiredTopLevelGuards` with no `InSubLevel`, and later Agda prose says the field is required by top- or sub-level transactions. Opening Agda prose still says only sub-level transactions can include required top-level guards.

## Top-level transaction with no sub-transactions

A top-level transaction can set `required_top_level_guards` even when it has no sub-transactions. No source states this case explicitly. CIP-0118 calls the field sub-transaction only. CDDL and Haskell put key 24 on the top-level body, and Haskell and Agda check that field whether or not sub-transactions exist.

Every credential in the top-level `required_top_level_guards` must also be in that transaction's `guards`. A Plutus credential needs a datum and a separate guarding redeemer. A key or native-script credential must use `nil`.

Plutus V4 scripts can read the datums. `txInfoRequiredTopLevelGuards` shows the whole map. A top-level guard also gets its own datum in `TopTxInfo.topTxInfoDatums`, keyed by the top-level transaction id.

In Haskell, any non-empty `required_top_level_guards` fails if the top-level body runs a Plutus V1 to V3 script. Agda has no such check on this field. It rejects those scripts when `guards` holds a script credential, and it allows a map of key hashes alone.
