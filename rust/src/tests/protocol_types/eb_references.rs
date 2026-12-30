use crate::*;

fn hash(i: u32) -> TransactionHash {
    let mut bytes = [0; 32];
    bytes[..4].copy_from_slice(&i.to_be_bytes());
    TransactionHash::from(bytes)
}

fn references(entries: &[(u32, u32)]) -> EbReferences {
    let mut references = EbReferences::new();
    for &(key, value) in entries {
        references.insert(&hash(key), value).unwrap();
    }
    references
}

fn json_of_len(len: u32) -> String {
    let entries: Vec<_> = (0..len).map(|i| (hash(i), i)).collect();
    serde_json::to_string(&entries).unwrap()
}

#[test]
fn eb_references_new_insert_get_len_keys() {
    let mut references = EbReferences::new();
    assert_eq!(references.len(), 0);
    assert_eq!(references.keys().len(), 0);
    assert_eq!(references.get(&hash(1)), None);

    assert_eq!(references.insert(&hash(2), 20).unwrap(), None);
    assert_eq!(references.insert(&hash(1), 10).unwrap(), None);
    assert_eq!(references.len(), 2);
    assert_eq!(references.get(&hash(1)), Some(10));
    assert_eq!(references.get(&hash(2)), Some(20));
    assert_eq!(
        references.keys(),
        TransactionHashes::from(vec![hash(2), hash(1)])
    );

    assert_eq!(references.insert(&hash(2), 30).unwrap(), Some(20));
    assert_eq!(references.len(), 2);
    assert_eq!(references.get(&hash(2)), Some(30));
    assert_eq!(
        references.keys(),
        TransactionHashes::from(vec![hash(1), hash(2)])
    );
}

#[test]
fn eb_references_transaction_hashes_wrapper() {
    let mut hashes = TransactionHashes::new();
    hashes.add(&hash(2));
    hashes.add(&hash(1));
    assert_eq!(hashes.len(), 2);
    assert_eq!(hashes.get(0), hash(2));
    assert_eq!(hashes.get(1), hash(1));
    let json = hashes.to_json().unwrap();
    assert_eq!(TransactionHashes::from_json(&json).unwrap(), hashes);
}

#[test]
fn eb_references_accepts_full_u32_range() {
    let references = references(&[(1, 0), (2, u32::MAX)]);
    assert_eq!(references.get(&hash(1)), Some(0));
    assert_eq!(references.get(&hash(2)), Some(u32::MAX));
}

#[test]
fn eb_references_insert_length_bounds() {
    let mut full = EbReferences::new();
    for i in 0..65535 {
        full.insert(&hash(i), i).unwrap();
    }
    assert_eq!(full.len(), 65535);

    let err = full.insert(&hash(65535), 1).unwrap_err();
    assert!(err.as_string().unwrap().contains("65536"));
    assert_eq!(full.len(), 65535);
    assert_eq!(full.get(&hash(65535)), None);

    // Replacing an existing key keeps the length.
    assert_eq!(full.insert(&hash(0), 7).unwrap(), Some(0));
    assert_eq!(full.len(), 65535);
    assert_eq!(full.get(&hash(0)), Some(7));
}

#[test]
fn eb_references_clone_and_eq() {
    let value = references(&[(1, 10), (2, 20)]);
    assert_eq!(value.clone(), value);
    assert_eq!(value, references(&[(1, 10), (2, 20)]));
    assert_ne!(value, references(&[(1, 10), (2, 21)]));
    assert_ne!(value, references(&[(1, 10), (3, 20)]));
    // Order is significant.
    assert_ne!(value, references(&[(2, 20), (1, 10)]));
}

#[test]
fn eb_references_json_round_trip() {
    let references = references(&[(2, 20), (1, u32::MAX)]);
    let json = references.to_json().unwrap();
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(
        value,
        serde_json::json!([[hash(2).to_hex(), 20], [hash(1).to_hex(), u32::MAX]])
    );
    assert_eq!(EbReferences::from_json(&json).unwrap(), references);
}

#[test]
fn eb_references_empty_json_serialization() {
    let json = EbReferences::new().to_json().unwrap();
    assert_eq!(json, "[]");
    assert!(EbReferences::from_json(&json).is_err());
}

#[test]
fn eb_references_json_schema() {
    assert_eq!(EbReferences::schema_name(), "EbReferences");
    assert_eq!(
        EbReferences::is_referenceable(),
        Vec::<(TransactionHash, u32)>::is_referenceable()
    );
    let schema = serde_json::to_value(schemars::schema_for!(EbReferences)).unwrap();
    assert_eq!(schema["title"], "EbReferences");
    assert_eq!(schema["type"], "array");
    let pair = &schema["items"];
    assert_eq!(pair["type"], "array");
    assert_eq!(pair["minItems"], 2);
    assert_eq!(pair["maxItems"], 2);
    assert_eq!(pair["items"][0]["type"], "string");
    assert_eq!(pair["items"][1]["type"], "integer");
    assert_eq!(pair["items"][1]["format"], "uint32");
}

#[test]
fn eb_references_json_length_bounds() {
    let err = EbReferences::from_json("[]").unwrap_err();
    assert!(err.as_string().unwrap().contains("1 - 65535"));
    assert_eq!(EbReferences::from_json(&json_of_len(1)).unwrap().len(), 1);
    assert_eq!(
        EbReferences::from_json(&json_of_len(65535)).unwrap().len(),
        65535
    );
    let err = EbReferences::from_json(&json_of_len(65536)).unwrap_err();
    assert!(err.as_string().unwrap().contains("65536"));
}

#[test]
fn eb_references_rejects_invalid_json() {
    let key = hash(1).to_hex();
    // Duplicate key.
    let err = EbReferences::from_json(&format!(r#"[["{key}",1],["{key}",2]]"#)).unwrap_err();
    let err = err.as_string().unwrap();
    assert!(err.contains("duplicate"));
    assert!(err.contains(&key));
    // Not an array.
    assert!(EbReferences::from_json("{}").is_err());
    // Element is not a pair.
    assert!(EbReferences::from_json("[1]").is_err());
    // Short hash.
    assert!(EbReferences::from_json(r#"[["00",1]]"#).is_err());
    // Value above u32::MAX.
    assert!(EbReferences::from_json(&format!(r#"[["{key}",4294967296]]"#)).is_err());
    assert!(EbReferences::from_json("[").is_err());
}
