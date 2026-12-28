use crate::*;

fn bls_key() -> BlsKey {
    BlsKey::new(vec![1; 192], vec![2; 96]).unwrap()
}

// CBOR byte string of `len` copies of `byte`.
fn bytes_hex(byte: u8, len: usize) -> String {
    let mut serializer = Serializer::new_vec();
    serializer.write_bytes(vec![byte; len]).unwrap();
    hex::encode(serializer.finalize())
}

fn pubkey_hex() -> String {
    format!("58c0{}", "01".repeat(192))
}

fn proof_hex() -> String {
    format!("5860{}", "02".repeat(96))
}

fn decode_err(hex_str: &str) -> DeserializeError {
    let mut raw = Deserializer::from(std::io::Cursor::new(hex::decode(hex_str).unwrap()));
    BlsKey::deserialize(&mut raw).unwrap_err()
}

#[test]
fn bls_key_cbor_round_trip() {
    let key = bls_key();
    let hex = format!("82{}{}", pubkey_hex(), proof_hex());
    assert_eq!(key.to_hex(), hex);
    assert_eq!(BlsKey::from_bytes(key.to_bytes()).unwrap(), key);
    assert_eq!(BlsKey::from_hex(&hex).unwrap(), key);
}

#[test]
fn bls_key_rejects_wrong_byte_string_lengths() {
    for len in [0, 96, 191, 193] {
        let err = decode_err(&format!("82{}{}", bytes_hex(1, len), proof_hex()));
        assert!(err.to_string().contains("BlsKey.bls_pubkey"));
        assert!(err
            .to_string()
            .contains(&format!("Out of range: {len} - must be in range 192 - 192")));
    }
    for len in [0, 95, 97, 192] {
        let err = decode_err(&format!("82{}{}", pubkey_hex(), bytes_hex(2, len)));
        assert!(err.to_string().contains("BlsKey.bls_possession_proof"));
        assert!(err
            .to_string()
            .contains(&format!("Out of range: {len} - must be in range 96 - 96")));
    }
}

#[test]
fn bls_key_indefinite_byte_strings() {
    let pubkey_chunk = bytes_hex(1, 96);
    let proof_chunk = bytes_hex(2, 48);
    let pubkey = format!("5f{pubkey_chunk}{pubkey_chunk}ff");
    let proof = format!("5f{proof_chunk}{proof_chunk}ff");
    assert_eq!(
        BlsKey::from_hex(&format!("82{pubkey}{proof}")).unwrap(),
        bls_key()
    );

    // Chunks total 96 bytes for the pubkey.
    let err = decode_err(&format!("825f{pubkey_chunk}ff{proof}"));
    assert!(err.to_string().contains("BlsKey.bls_pubkey"));
    // Chunks total 97 bytes for the proof.
    let err = decode_err(&format!("82{pubkey}5f{proof_chunk}{proof_chunk}4102ff"));
    assert!(err.to_string().contains("BlsKey.bls_possession_proof"));
}

#[test]
fn bls_key_indefinite_array() {
    let fields = format!("{}{}", pubkey_hex(), proof_hex());
    assert_eq!(
        BlsKey::from_hex(&format!("9f{fields}ff")).unwrap(),
        bls_key()
    );
    // No fields.
    let err = decode_err("9fff");
    assert!(err.to_string().contains("BlsKey.bls_pubkey"));
    // Only the pubkey.
    let err = decode_err(&format!("9f{}ff", pubkey_hex()));
    assert!(err.to_string().contains("BlsKey.bls_possession_proof"));
    // Non-break item after the fields.
    assert!(BlsKey::from_hex(&format!("9f{fields}f6")).is_err());
    // Extra integer.
    assert!(BlsKey::from_hex(&format!("9f{fields}01ff")).is_err());
    // Missing break.
    assert!(BlsKey::from_hex(&format!("9f{fields}")).is_err());
}

#[test]
fn bls_key_indefinite_array_reports_field_error_first() {
    let err = decode_err(&format!("9f{}{}f6", pubkey_hex(), bytes_hex(2, 95)));
    assert!(err.to_string().contains("BlsKey.bls_possession_proof"));
}

#[test]
fn bls_key_rejects_wrong_array_length() {
    let pubkey = pubkey_hex();
    let proof = proof_hex();
    let invalid = [
        // Definite length 0.
        format!("80{pubkey}{proof}"),
        // Definite length 1.
        format!("81{pubkey}"),
        // Definite length 1 followed by a proof.
        format!("81{pubkey}{proof}"),
        // Definite length 3.
        format!("83{pubkey}{proof}01"),
    ];
    for hex_str in invalid {
        let err = decode_err(&hex_str);
        assert!(err
            .to_string()
            .contains("(bls_pubkey, bls_possession_proof)"));
    }
}

#[test]
fn bls_key_rejects_invalid_cbor() {
    let pubkey = pubkey_hex();
    let proof = proof_hex();
    // Not an array.
    assert!(BlsKey::from_hex(&pubkey).is_err());
    // Missing second field.
    assert!(BlsKey::from_hex(&format!("82{pubkey}")).is_err());
    // bls_pubkey is not a byte string.
    let err = decode_err(&format!("8201{proof}"));
    assert!(err.to_string().contains("BlsKey.bls_pubkey"));
    // bls_possession_proof is not a byte string.
    let err = decode_err(&format!("82{pubkey}01"));
    assert!(err.to_string().contains("BlsKey.bls_possession_proof"));
    // Truncated proof.
    assert!(BlsKey::from_hex(&format!("82{pubkey}5860{}", "02".repeat(95))).is_err());
}
