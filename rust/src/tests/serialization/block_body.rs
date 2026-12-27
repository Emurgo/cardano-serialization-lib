use crate::*;
use std::convert::TryFrom;

fn transactions() -> BlockTransactions {
    let body = TransactionBody::new_tx_body(
        &TransactionInputs::new(),
        &TransactionOutputs::new(),
        &BigNum(1),
    );
    let tx = Transaction::new(&body, &TransactionWitnessSet::new(), None);
    BlockTransactions::try_from(vec![tx]).unwrap()
}

fn leios() -> LeiosCertificate {
    let signature = LeiosSignature::from_bytes(vec![1; 48]).unwrap();
    LeiosCertificate::new(vec![0x0f], &signature).unwrap()
}

fn peras() -> PerasCertificate {
    PerasCertificate::new(vec![1, 2, 3])
}

fn decode_err(hex_str: &str) -> DeserializeError {
    let mut raw = Deserializer::from(std::io::Cursor::new(hex::decode(hex_str).unwrap()));
    BlockBody::deserialize(&mut raw).unwrap_err()
}

#[test]
fn block_body_cbor_round_trip() {
    let empty = BlockBody::new(&BlockTransactions::new(), None, None).unwrap();
    assert_eq!(empty.to_hex(), "8380f6f6");
    assert_eq!(BlockBody::from_hex("8380f6f6").unwrap(), empty);

    let txs = transactions();
    let cases = [
        (
            Some(leios()),
            Some(peras()),
            leios().to_hex(),
            peras().to_hex(),
        ),
        (Some(leios()), None, leios().to_hex(), String::from("f6")),
        (None, Some(peras()), String::from("f6"), peras().to_hex()),
        (None, None, String::from("f6"), String::from("f6")),
    ];
    for (l, p, l_hex, p_hex) in cases {
        let value = BlockBody::new(&txs, l, p).unwrap();
        let hex = format!("83{}{l_hex}{p_hex}", txs.to_hex());
        assert_eq!(value.to_hex(), hex);
        assert_eq!(BlockBody::from_bytes(value.to_bytes()).unwrap(), value);
        assert_eq!(BlockBody::from_hex(&hex).unwrap(), value);
    }
}

#[test]
fn block_body_indefinite_array() {
    let txs = transactions();
    let fields = format!("{}{}{}", txs.to_hex(), leios().to_hex(), peras().to_hex());
    assert_eq!(
        BlockBody::from_hex(&format!("9f{fields}ff")).unwrap(),
        BlockBody::new(&txs, Some(leios()), Some(peras())).unwrap()
    );
    assert_eq!(
        BlockBody::from_hex("9f9ffff6f6ff").unwrap(),
        BlockBody::new(&BlockTransactions::new(), None, None).unwrap()
    );
    assert!(BlockBody::from_hex(&format!("9f{fields}f6")).is_err());
}

#[test]
fn block_body_indefinite_array_rejects_extra_integer() {
    assert!(BlockBody::from_hex("9f80f6f601ff").is_err());
}

#[test]
fn block_body_indefinite_array_rejects_missing_break() {
    assert!(BlockBody::from_hex("9f80f6f6").is_err());
}

#[test]
fn block_body_indefinite_array_reports_field_error_first() {
    let err = decode_err("9f80f601f6");
    assert!(err.to_string().contains("BlockBody.peras_certificate"));
}

#[test]
fn block_body_rejects_wrong_array_length() {
    // Definite length 2.
    assert!(BlockBody::from_hex("8280f6").is_err());
    // Definite length 2 followed by another item.
    assert!(BlockBody::from_hex("8280f6f6").is_err());
    // Definite length 4.
    assert!(BlockBody::from_hex("8480f6f601").is_err());
}

#[test]
fn block_body_rejects_oversized_transactions() {
    // Definite length 65536.
    let err = decode_err("839a00010000f6f6").to_string();
    assert!(err.contains("BlockBody.transactions.BlockTransactions"));
    assert!(err.contains("65536"));

    // Indefinite array with 65536 transactions.
    let tx_hex = transactions().to_hex()[2..].repeat(65536);
    let err = decode_err(&format!("839f{tx_hex}fff6f6")).to_string();
    assert!(err.contains("BlockBody.transactions.BlockTransactions"));
    assert!(err.contains("65536"));
}

#[test]
fn block_body_rejects_invalid_cbor() {
    // Not an array.
    assert!(BlockBody::from_hex("a0").is_err());
    // Missing certificate slot.
    assert!(BlockBody::from_hex("8380f6").is_err());
    // Transactions is not an array.
    assert!(decode_err("83f6f6f6")
        .to_string()
        .contains("BlockBody.transactions"));
    // Leios slot is a non-null special.
    assert!(decode_err("8380f5f6")
        .to_string()
        .contains("BlockBody.leios_certificate"));
    // Leios certificate with a wrong array length.
    assert!(BlockBody::from_hex("838081410ff6").is_err());
    // Peras slot is a non-null special.
    assert!(decode_err("8380f6f5")
        .to_string()
        .contains("BlockBody.peras_certificate"));
    // Peras slot is not a byte string.
    assert!(BlockBody::from_hex("8380f680").is_err());
}
