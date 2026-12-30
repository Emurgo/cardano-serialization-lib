use crate::*;
use std::convert::TryFrom;

fn transaction(fee: u64, aux: Option<AuxiliaryData>, is_valid: bool) -> Transaction {
    let body = TransactionBody::new_tx_body(
        &TransactionInputs::new(),
        &TransactionOutputs::new(),
        &BigNum(fee),
    );
    let mut tx = Transaction::new(&body, &TransactionWitnessSet::new(), aux);
    tx.set_is_valid(is_valid);
    tx
}

fn aux() -> AuxiliaryData {
    AuxiliaryData::from_hex("a10102").unwrap()
}

// Fields of a block_transaction without the array header.
fn fields_hex(tx: &Transaction) -> String {
    let aux = tx
        .auxiliary_data()
        .map(|a| a.to_hex())
        .unwrap_or_else(|| String::from("f6"));
    let flag = if tx.is_valid() { "f5" } else { "f4" };
    format!(
        "{}{}{aux}{flag}",
        tx.body().to_hex(),
        tx.witness_set().to_hex()
    )
}

fn tx_hex(tx: &Transaction) -> String {
    format!("84{}", fields_hex(tx))
}

fn decode_err(hex_str: &str) -> DeserializeError {
    let mut raw = Deserializer::from(std::io::Cursor::new(hex::decode(hex_str).unwrap()));
    BlockTransactions::deserialize(&mut raw).unwrap_err()
}

#[test]
fn block_transactions_cbor_round_trip() {
    let empty = BlockTransactions::new();
    assert_eq!(empty.to_hex(), "80");
    assert_eq!(BlockTransactions::from_hex("80").unwrap(), empty);

    let first = transaction(1, None, true);
    let second = transaction(2, Some(aux()), false);
    let value = BlockTransactions::try_from(vec![first.clone(), second.clone()]).unwrap();
    let hex = format!("82{}{}", tx_hex(&first), tx_hex(&second));
    assert_eq!(value.to_hex(), hex);
    assert_eq!(
        BlockTransactions::from_bytes(value.to_bytes()).unwrap(),
        value
    );
    assert_eq!(BlockTransactions::from_hex(&hex).unwrap(), value);
}

#[test]
fn block_transactions_uses_block_transaction_encoding() {
    let tx = transaction(1, Some(aux()), false);
    let value = BlockTransactions::try_from(vec![tx.clone()]).unwrap();
    assert!(value.to_hex().ends_with(&format!("{}f4", aux().to_hex())));

    // Conway order: is_valid before auxiliary data.
    let err = decode_err(&format!("81{}", tx.to_hex()));
    assert!(err
        .to_string()
        .contains("BlockTransactions.Transaction.auxiliary_data"));

    // Mempool order: no is_valid flag.
    let prefix = format!("{}{}", tx.body().to_hex(), tx.witness_set().to_hex());
    assert!(BlockTransactions::from_hex(&format!("8183{prefix}f6")).is_err());
    assert!(BlockTransactions::from_hex(&format!("819f{prefix}f6ff")).is_err());
}

#[test]
fn block_transactions_length_bounds() {
    let tx = transaction(1, None, true);
    let max = BlockTransactions::try_from(vec![tx.clone(); 65535]).unwrap();
    let bytes = max.to_bytes();
    assert_eq!(hex::encode(&bytes[..3]), "99ffff");
    assert_eq!(BlockTransactions::from_bytes(bytes).unwrap().len(), 65535);

    // Definite length 65536 fails before any element is read.
    let err = decode_err("9a00010000");
    assert!(err.to_string().contains("65536"));

    let element = tx_hex(&tx);
    let elements = element.repeat(65535);
    assert_eq!(
        BlockTransactions::from_hex(&format!("9f{elements}ff"))
            .unwrap()
            .len(),
        65535
    );
    let err = decode_err(&format!("9f{elements}{element}ff"));
    assert!(err.to_string().contains("65536"));
}

#[test]
fn block_transactions_auxiliary_data_forms() {
    let tx = transaction(1, None, false);
    let prefix = format!("{}{}", tx.body().to_hex(), tx.witness_set().to_hex());
    for aux_hex in [
        // Tagged form.
        "d90103a100a10102",
        // Array form.
        "82a1010280",
    ] {
        let hex = format!("8184{prefix}{aux_hex}f4");
        let value = BlockTransactions::from_hex(&hex).unwrap();
        let decoded = value.get(0);
        assert_eq!(
            decoded.auxiliary_data(),
            Some(AuxiliaryData::from_hex(aux_hex).unwrap())
        );
        assert!(!decoded.is_valid());
        assert_eq!(value.to_hex(), hex);
    }
}

#[test]
fn block_transactions_indefinite_array() {
    let tx = transaction(1, None, true);
    let value = BlockTransactions::try_from(vec![tx.clone()]).unwrap();
    assert_eq!(
        BlockTransactions::from_hex("9fff").unwrap(),
        BlockTransactions::new()
    );
    assert_eq!(
        BlockTransactions::from_hex(&format!("9f{}ff", tx_hex(&tx))).unwrap(),
        value
    );
    // Indefinite block_transaction.
    assert_eq!(
        BlockTransactions::from_hex(&format!("819f{}ff", fields_hex(&tx))).unwrap(),
        value
    );
    // Missing break.
    assert!(BlockTransactions::from_hex(&format!("9f{}", tx_hex(&tx))).is_err());
    // Extra item in an indefinite block_transaction.
    assert!(BlockTransactions::from_hex(&format!("819f{}f6ff", fields_hex(&tx))).is_err());
    assert!(BlockTransactions::from_hex(&format!("819f{}01ff", fields_hex(&tx))).is_err());
    // Missing break in an indefinite block_transaction.
    assert!(BlockTransactions::from_hex(&format!("819f{}", fields_hex(&tx))).is_err());
}

#[test]
fn block_transactions_rejects_wrong_transaction_length() {
    let fields = fields_hex(&transaction(1, None, true));
    assert!(BlockTransactions::from_hex(&format!("8183{fields}")).is_err());
    assert!(BlockTransactions::from_hex(&format!("8185{fields}01")).is_err());
}

#[test]
fn block_transactions_rejects_invalid_cbor() {
    let tx = transaction(1, None, true);
    let prefix = format!("{}{}", tx.body().to_hex(), tx.witness_set().to_hex());
    // Not an array.
    assert!(BlockTransactions::from_hex("a0").is_err());
    // Fewer elements than declared.
    assert!(BlockTransactions::from_hex(&format!("82{}", tx_hex(&tx))).is_err());
    // Break inside a definite array.
    assert!(BlockTransactions::from_hex("81ff").is_err());
    // Element is not a transaction.
    assert!(BlockTransactions::from_hex("8101").is_err());
    assert!(BlockTransactions::from_hex("9ff6ff").is_err());
    // is_valid is not a bool.
    let err = decode_err(&format!("8184{prefix}f6f6"));
    assert!(err.to_string().contains("is_valid"));
    assert!(BlockTransactions::from_hex(&format!("8184{prefix}f601")).is_err());
}

#[test]
fn block_transactions_reports_field_errors() {
    let tx = transaction(1, None, true);
    let body = tx.body().to_hex();
    let witnesses = tx.witness_set().to_hex();
    for (hex, field) in [
        (format!("818401{witnesses}f6f5"), "body"),
        (format!("8184{body}01f6f5"), "witness_set"),
        (format!("8184{body}{witnesses}01f5"), "auxiliary_data"),
        // Auxiliary data with the wrong tag.
        (format!("8184{body}{witnesses}d818a0f5"), "auxiliary_data"),
    ] {
        let err = decode_err(&hex).to_string();
        assert!(
            err.contains(&format!("BlockTransactions.Transaction.{field}")),
            "{}",
            err
        );
    }
}
