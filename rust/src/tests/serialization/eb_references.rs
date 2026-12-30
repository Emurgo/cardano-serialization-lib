use crate::*;

fn hash(i: u32) -> TransactionHash {
    let mut bytes = [0; 32];
    bytes[..4].copy_from_slice(&i.to_be_bytes());
    TransactionHash::from(bytes)
}

fn key_hex(i: u32) -> String {
    format!("5820{}", hash(i).to_hex())
}

fn references(entries: &[(u32, u32)]) -> EbReferences {
    let mut references = EbReferences::new();
    for &(key, value) in entries {
        references.insert(&hash(key), value).unwrap();
    }
    references
}

fn decode_err(hex_str: &str) -> DeserializeError {
    let mut raw = Deserializer::from(std::io::Cursor::new(hex::decode(hex_str).unwrap()));
    EbReferences::deserialize(&mut raw).unwrap_err()
}

#[test]
fn eb_references_cbor_round_trip() {
    let value = references(&[(2, 7), (1, u32::MAX)]);
    let hex = format!("a2{}07{}1affffffff", key_hex(2), key_hex(1));
    assert_eq!(value.to_hex(), hex);
    assert_eq!(EbReferences::from_bytes(value.to_bytes()).unwrap(), value);
    assert_eq!(EbReferences::from_hex(&hex).unwrap(), value);
    assert_eq!(
        EbReferences::from_hex(&hex).unwrap().keys(),
        TransactionHashes::from(vec![hash(2), hash(1)])
    );
}

#[test]
fn eb_references_transaction_hashes_cbor() {
    let hashes = TransactionHashes::from(vec![hash(2), hash(1)]);
    let entries = format!("{}{}", key_hex(2), key_hex(1));
    assert_eq!(hashes.to_hex(), format!("82{entries}"));
    assert_eq!(
        TransactionHashes::from_bytes(hashes.to_bytes()).unwrap(),
        hashes
    );
    assert_eq!(
        TransactionHashes::from_hex(&format!("9f{entries}ff")).unwrap(),
        hashes
    );
}

#[test]
fn eb_references_empty_cbor_serialization() {
    let empty = EbReferences::new();
    assert_eq!(empty.to_hex(), "a0");
    assert!(EbReferences::from_bytes(empty.to_bytes()).is_err());
}

#[test]
fn eb_references_indefinite_map() {
    let value = references(&[(2, 7), (1, 8)]);
    let entries = format!("{}07{}08", key_hex(2), key_hex(1));
    assert_eq!(
        EbReferences::from_hex(&format!("bf{entries}ff")).unwrap(),
        value
    );
    // Missing break.
    assert!(EbReferences::from_hex(&format!("bf{entries}")).is_err());
    // Special value other than break.
    assert!(EbReferences::from_hex(&format!("bf{entries}f6")).is_err());
}

#[test]
fn eb_references_length_bounds() {
    for empty in ["a0", "bfff"] {
        assert!(decode_err(empty).to_string().contains("1 - 65535"));
    }

    let single = references(&[(1, 7)]);
    let entry = format!("{}07", key_hex(1));
    assert_eq!(single.to_hex(), format!("a1{entry}"));
    assert_eq!(
        EbReferences::from_hex(&format!("a1{entry}")).unwrap(),
        single
    );
    assert_eq!(
        EbReferences::from_hex(&format!("bf{entry}ff")).unwrap(),
        single
    );

    let mut max = EbReferences::new();
    for i in 0..65535 {
        max.insert(&hash(i), 1).unwrap();
    }
    let bytes = max.to_bytes();
    assert_eq!(hex::encode(&bytes[..3]), "b9ffff");
    assert_eq!(EbReferences::from_bytes(bytes.clone()).unwrap(), max);

    // Definite length 65536 fails before any entry is read.
    let err = decode_err("ba00010000");
    assert!(err.to_string().contains("65536"));

    // Definite length 2^32 + 1, which a truncating 32-bit cast would read as 1.
    let err = decode_err("bb0000000100000001");
    assert!(err.to_string().contains("1 - 65535"));

    let entries = hex::encode(&bytes[3..]);
    assert_eq!(
        EbReferences::from_hex(&format!("bf{entries}ff"))
            .unwrap()
            .len(),
        65535
    );
    let err = decode_err(&format!("bf{entries}{}01ff", key_hex(65535)));
    assert!(err.to_string().contains("65536"));
}

#[test]
fn eb_references_rejects_duplicate_keys() {
    let key = key_hex(1);
    for hex in [format!("a2{key}01{key}02"), format!("bf{key}01{key}02ff")] {
        let err = decode_err(&hex);
        let err = err.to_string();
        assert!(err.contains("Duplicate key"));
        assert!(err.contains(&hash(1).to_hex()));
    }
}

#[test]
fn eb_references_rejects_invalid_cbor() {
    let key = key_hex(1);
    // Not a map.
    assert!(EbReferences::from_hex(&format!("82{key}01")).is_err());
    // Fewer entries than declared.
    assert!(EbReferences::from_hex(&format!("a2{key}01")).is_err());
    // Break inside a definite map.
    assert!(EbReferences::from_hex(&format!("a2{key}01ff")).is_err());
    assert!(EbReferences::from_hex("a1ff").is_err());
    // Key is not a hash.
    assert!(EbReferences::from_hex("a10101").is_err());
    assert!(EbReferences::from_hex("a1410001").is_err());
    // Value is missing or not a u32.
    assert!(EbReferences::from_hex(&format!("a1{key}")).is_err());
    assert!(EbReferences::from_hex(&format!("a1{key}f6")).is_err());
    assert!(EbReferences::from_hex(&format!("a1{key}1b0000000100000000")).is_err());
}
