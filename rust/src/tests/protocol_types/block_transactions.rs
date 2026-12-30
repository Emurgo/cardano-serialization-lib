use crate::*;
use std::convert::TryFrom;

fn transaction(fee: u64) -> Transaction {
    let body = TransactionBody::new_tx_body(
        &TransactionInputs::new(),
        &TransactionOutputs::new(),
        &BigNum(fee),
    );
    Transaction::new(&body, &TransactionWitnessSet::new(), None)
}

fn transactions(txs: Vec<Transaction>) -> BlockTransactions {
    BlockTransactions::try_from(txs).unwrap()
}

#[test]
fn block_transactions_new_add_get_len() {
    let mut transactions = BlockTransactions::new();
    assert_eq!(transactions.len(), 0);
    transactions.add(&transaction(1)).unwrap();
    transactions.add(&transaction(2)).unwrap();
    assert_eq!(transactions.len(), 2);
    assert_eq!(transactions.get(0), transaction(1));
    assert_eq!(transactions.get(1), transaction(2));
}

#[test]
fn block_transactions_add_and_try_from_length_bounds() {
    let tx = transaction(1);
    let mut full = transactions(vec![tx.clone(); 65534]);
    full.add(&tx).unwrap();
    assert_eq!(full.len(), 65535);

    let err = full.add(&tx).unwrap_err();
    assert!(err.as_string().unwrap().contains("65536"));
    assert_eq!(full.len(), 65535);

    assert_eq!(transactions(vec![tx.clone(); 65535]).len(), 65535);
    let err = BlockTransactions::try_from(vec![tx; 65536]).unwrap_err();
    assert!(err.as_string().unwrap().contains("65536"));
}

#[test]
fn block_transactions_clone_and_eq() {
    let value = transactions(vec![transaction(1)]);
    assert_eq!(value.clone(), value);
    assert_eq!(value, transactions(vec![transaction(1)]));
    assert_ne!(value, transactions(vec![transaction(2)]));
}

#[test]
fn block_transactions_json_round_trip() {
    let transactions = transactions(vec![transaction(1), transaction(2)]);
    let json = transactions.to_json().unwrap();
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value.as_array().unwrap().len(), 2);
    assert_eq!(BlockTransactions::from_json(&json).unwrap(), transactions);
    assert_eq!(BlockTransactions::new().to_json().unwrap(), "[]");
}

#[test]
fn block_transactions_json_round_trip_invalid_with_auxiliary_data() {
    let aux = AuxiliaryData::from_hex("a10102").unwrap();
    let mut tx = Transaction::new(
        &transaction(1).body(),
        &TransactionWitnessSet::new(),
        Some(aux.clone()),
    );
    tx.set_is_valid(false);
    let value = transactions(vec![tx]);

    let json = value.to_json().unwrap();
    let decoded = BlockTransactions::from_json(&json).unwrap();
    assert_eq!(decoded, value);
    assert!(!decoded.get(0).is_valid());
    assert_eq!(decoded.get(0).auxiliary_data(), Some(aux));
}

#[test]
fn block_transactions_json_length_bounds() {
    let tx = transaction(1).to_json().unwrap();
    let json = |len: usize| format!("[{}]", vec![tx.as_str(); len].join(","));

    assert_eq!(
        BlockTransactions::from_json(&json(65535)).unwrap().len(),
        65535
    );
    let err = BlockTransactions::from_json(&json(65536)).unwrap_err();
    assert!(err.as_string().unwrap().contains("65536"));
}

#[test]
fn block_transactions_rejects_invalid_json() {
    // Not an array.
    assert!(BlockTransactions::from_json("{}").is_err());
    // Element is not a transaction.
    assert!(BlockTransactions::from_json("[1]").is_err());
    assert!(BlockTransactions::from_json("[").is_err());
}
