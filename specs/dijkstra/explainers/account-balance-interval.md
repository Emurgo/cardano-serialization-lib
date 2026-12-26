# Account balance intervals

A transaction can optionally name an account and an ADA balance interval. For phase-1 validity, the balance that level observes must fall inside that interval, or the ledger rejects the transaction. The check uses the balance before that level's own certificates, withdrawals, and deposits. `[100, 200)` accepts 100 and 199, and rejects 200.

```
account_balance_interval =
  [inclusive_lower_bound : coin, exclusive_upper_bound : coin/ nil]
  / [inclusive_lower_bound : coin/ nil, exclusive_upper_bound : coin]
  / coin
```

See `specs/dijkstra/dijkstra.cddl` and [2.2.6.1 account_balance_interval](../CHANGES.md#2261-account_balance_interval).

The top-level body and each sub-transaction body may carry `account_balance_intervals`. Nested processing applies sub-transactions before the top level, so a top-level map sees balances those sub-transactions already moved. `starting_account_balance_intervals` sits on the top-level body only and asserts against the balances at the start of the whole transaction. See [2.2.6 account_balance_intervals](../CHANGES.md#226-account_balance_intervals) and [2.2.7 starting_account_balance_intervals](../CHANGES.md#227-starting_account_balance_intervals).

Plutus V4 can see the asserted interval in the script context. It sees the live exact balance only when the transaction opts into an exact assertion. A bare `coin` and `[n, n+1)` accept the same balances, and they stay distinct so a script can tell an exact assertion from a range. Plutus V1 through V3 cannot see these fields.

CIP-0159 gives one reason a transaction would want the check. The minting example says the transaction that mints another token is valid only if the account balance is less than 1 million. Intervals avoid exact global balance state: an increment does not invalidate other transactions until an upper bound is met, and an exact live balance would change script inputs and fees between the mempool and inclusion. The minting example uses a native count token, which the CIP places in a later phase. Dijkstra phase 1 is ADA only.

Current Plutus V4 carries `starting_account_balance_intervals` on the guarding top-transaction info. CIP-0159 phase 1 says that field is not exposed.

# Starting account balance intervals

Only the top-level body can carry `starting_account_balance_intervals`. Nested transactions cannot. CIP-0159 and the CDDL both say the field is top-level only. `specs/dijkstra/dijkstra.cddl` puts key 27 on `transaction_body` and omits it from `sub_transaction_body`.

Nested transactions are processed first, and they can already move the account through withdrawals, deposits, and certificates. A top-level `account_balance_intervals` check sees the balances those nested transactions left behind. The top-level starting field checks the balance at the start of the whole transaction.

If two nested transactions assert the same account, the second sees the balance after the first. Each nested map is checked against the balance that level observes, before that nested transaction's own certificates, withdrawals, and deposits. The first nested transaction still sees the start-of-batch balance. A later nested transaction does not, and it has no starting field that would assert the start regardless of position.

CIP-0159 states that sub-transactions run before the top level. CIP-0118 does not state that order. The ledger rules do.
