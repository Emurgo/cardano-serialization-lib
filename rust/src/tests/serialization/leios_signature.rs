use crate::*;

fn encode(signature: &LeiosSignature) -> Vec<u8> {
    let mut serializer = Serializer::new_vec();
    cbor_event::se::Serialize::serialize(signature, &mut serializer).unwrap();
    serializer.finalize()
}

fn decode(hex: &str) -> Result<LeiosSignature, DeserializeError> {
    let mut raw = Deserializer::from(std::io::Cursor::new(hex::decode(hex).unwrap()));
    LeiosSignature::deserialize(&mut raw)
}

#[test]
fn leios_signature_cbor_round_trip() {
    let signature = LeiosSignature::from_bytes(vec![1; 48]).unwrap();
    let hex = format!("5830{}", "01".repeat(48));
    assert_eq!(hex::encode(encode(&signature)), hex);
    assert_eq!(decode(&hex).unwrap(), signature);
}

#[test]
fn leios_signature_indefinite_byte_string() {
    let chunk = format!("5818{}", "01".repeat(24));
    assert_eq!(
        decode(&format!("5f{chunk}{chunk}ff")).unwrap(),
        LeiosSignature::from_bytes(vec![1; 48]).unwrap()
    );
    // Total length 24.
    assert!(decode(&format!("5f{chunk}ff")).is_err());
    // Missing break.
    assert!(decode(&format!("5f{chunk}{chunk}")).is_err());
}

#[test]
fn leios_signature_rejects_wrong_byte_string_length() {
    assert!(decode("40").is_err());
    assert!(decode(&format!("582f{}", "01".repeat(47))).is_err());
    assert!(decode(&format!("5831{}", "01".repeat(49))).is_err());
}

#[test]
fn leios_signature_rejects_invalid_cbor() {
    // Not a byte string.
    assert!(decode("01").is_err());
    // Truncated byte string.
    assert!(decode(&format!("5830{}", "01".repeat(47))).is_err());
}
