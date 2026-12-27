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

fn transactions() -> BlockTransactions {
    BlockTransactions::try_from(vec![transaction(1), transaction(2)]).unwrap()
}

fn leios() -> LeiosCertificate {
    let signature = LeiosSignature::from_bytes(vec![1; 48]).unwrap();
    LeiosCertificate::new(vec![0x0f], &signature).unwrap()
}

fn peras() -> PerasCertificate {
    PerasCertificate::new(vec![1, 2, 3])
}

#[test]
fn block_body_new_and_getters() {
    let body = BlockBody::new(&transactions(), Some(leios()), Some(peras())).unwrap();
    assert_eq!(body.transactions(), transactions());
    assert_eq!(body.leios_certificate(), Some(leios()));
    assert_eq!(body.peras_certificate(), Some(peras()));

    let empty = BlockBody::new(&BlockTransactions::new(), None, None).unwrap();
    assert_eq!(empty.transactions().len(), 0);
    assert_eq!(empty.leios_certificate(), None);
    assert_eq!(empty.peras_certificate(), None);
}

#[test]
fn block_body_transactions_length_bounds() {
    let mut transactions = BlockTransactions::try_from(vec![transaction(1); 65535]).unwrap();
    assert_eq!(
        BlockBody::new(&transactions, None, None)
            .unwrap()
            .transactions()
            .len(),
        65535
    );
    // Bypass the BlockTransactions limit to reach the BlockBody check.
    transactions.0.push(transaction(1));
    let err = BlockBody::new(&transactions, None, None).unwrap_err();
    assert!(err.as_string().unwrap().contains("65536"));
}

#[test]
fn block_body_clone_and_eq() {
    let body = BlockBody::new(&transactions(), Some(leios()), Some(peras())).unwrap();
    assert_eq!(body.clone(), body);
    assert_eq!(
        body,
        BlockBody::new(&transactions(), Some(leios()), Some(peras())).unwrap()
    );
    assert_ne!(
        body,
        BlockBody::new(&BlockTransactions::new(), Some(leios()), Some(peras())).unwrap()
    );
    assert_ne!(
        body,
        BlockBody::new(&transactions(), None, Some(peras())).unwrap()
    );
    assert_ne!(
        body,
        BlockBody::new(&transactions(), Some(leios()), None).unwrap()
    );
}

#[test]
fn block_body_json_round_trip() {
    let body = BlockBody::new(&transactions(), Some(leios()), Some(peras())).unwrap();
    let json = body.to_json().unwrap();
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value["transactions"].as_array().unwrap().len(), 2);
    assert_eq!(
        value["leios_certificate"]["signers"],
        serde_json::json!([15])
    );
    assert_eq!(value["peras_certificate"], "010203");
    assert_eq!(BlockBody::from_json(&json).unwrap(), body);

    let empty = BlockBody::new(&BlockTransactions::new(), None, None).unwrap();
    let json = empty.to_json().unwrap();
    assert_eq!(BlockBody::from_json(&json).unwrap(), empty);
}

#[test]
fn block_body_json_enforces_nested_constraints() {
    let tx = transaction(1).to_json().unwrap();
    let too_many = format!(
        "{{\"transactions\":[{}],\"leios_certificate\":null,\"peras_certificate\":null}}",
        vec![tx.as_str(); 65536].join(",")
    );
    let err = BlockBody::from_json(&too_many).unwrap_err();
    assert!(err.as_string().unwrap().contains("65536"));

    let long_signers = serde_json::json!({
        "transactions": [],
        "leios_certificate": { "signers": vec![0; 8193], "signature": "01".repeat(48) },
        "peras_certificate": null,
    });
    let err = BlockBody::from_json(&long_signers.to_string()).unwrap_err();
    assert!(err.as_string().unwrap().contains("8193"));
}

#[test]
fn block_body_rejects_invalid_json() {
    let invalid = [
        // Missing transactions.
        serde_json::json!({ "leios_certificate": null, "peras_certificate": null }),
        // Transactions is not an array.
        serde_json::json!({ "transactions": 1 }),
        // Leios signature shorter than 48 bytes.
        serde_json::json!({
            "transactions": [],
            "leios_certificate": { "signers": [1], "signature": "01" },
        }),
        // Peras certificate is not hex.
        serde_json::json!({ "transactions": [], "peras_certificate": "zz" }),
    ];
    for value in invalid {
        assert!(BlockBody::from_json(&value.to_string()).is_err());
    }
    assert!(BlockBody::from_json("{").is_err());
}
