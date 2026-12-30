use crate::*;

fn certificate(signers: Vec<u8>) -> LeiosCertificate {
    let signature = LeiosSignature::from_bytes(vec![1; 48]).unwrap();
    LeiosCertificate::new(signers, &signature).unwrap()
}

// CBOR byte string of 48 bytes, all 0x01.
fn signature_hex() -> String {
    format!("5830{}", "01".repeat(48))
}

fn decode_err(hex_str: &str) -> DeserializeError {
    let mut raw = Deserializer::from(std::io::Cursor::new(hex::decode(hex_str).unwrap()));
    LeiosCertificate::deserialize(&mut raw).unwrap_err()
}

#[test]
fn leios_certificate_cbor_round_trip() {
    let value = certificate(vec![0x0f]);
    let hex = format!("82410f{}", signature_hex());
    assert_eq!(value.to_hex(), hex);
    assert_eq!(
        LeiosCertificate::from_bytes(value.to_bytes()).unwrap(),
        value
    );
    assert_eq!(LeiosCertificate::from_hex(&hex).unwrap(), value);
}

#[test]
fn leios_certificate_signers_length_bounds() {
    let sig = signature_hex();

    let empty = certificate(vec![]);
    assert_eq!(empty.to_hex(), format!("8240{sig}"));
    assert_eq!(
        LeiosCertificate::from_bytes(empty.to_bytes()).unwrap(),
        empty
    );

    let max = certificate(vec![2; 8192]);
    assert_eq!(max.to_hex(), format!("82592000{}{sig}", "02".repeat(8192)));
    assert_eq!(LeiosCertificate::from_bytes(max.to_bytes()).unwrap(), max);

    let too_long = format!("82592001{}{sig}", "02".repeat(8193));
    let err = decode_err(&too_long);
    assert!(err.to_string().contains("8193"));
}

#[test]
fn leios_certificate_indefinite_signers() {
    let sig = signature_hex();
    assert_eq!(
        LeiosCertificate::from_hex(&format!("825f4101420203ff{sig}")).unwrap(),
        certificate(vec![1, 2, 3])
    );

    // Two 4096-byte chunks total exactly 8192 bytes.
    let chunk = format!("591000{}", "02".repeat(4096));
    assert_eq!(
        LeiosCertificate::from_hex(&format!("825f{chunk}{chunk}ff{sig}")).unwrap(),
        certificate(vec![2; 8192])
    );

    // Chunks total 8193 bytes.
    let err = decode_err(&format!("825f{chunk}{chunk}4102ff{sig}"));
    assert!(err.to_string().contains("8193"));
}

#[test]
fn leios_certificate_indefinite_array() {
    let sig = signature_hex();
    assert_eq!(
        LeiosCertificate::from_hex(&format!("9f410f{sig}ff")).unwrap(),
        certificate(vec![0x0f])
    );
    assert!(LeiosCertificate::from_hex(&format!("9f410f{sig}f6")).is_err());
}

#[test]
fn leios_certificate_indefinite_array_rejects_extra_integer() {
    assert!(LeiosCertificate::from_hex(&format!("9f410f{}01ff", signature_hex())).is_err());
}

#[test]
fn leios_certificate_indefinite_array_rejects_missing_break() {
    assert!(LeiosCertificate::from_hex(&format!("9f410f{}", signature_hex())).is_err());
}

#[test]
fn leios_certificate_indefinite_array_reports_field_error_first() {
    // Invalid signature followed by a non-break item.
    let short_sig = format!("582f{}", "01".repeat(47));
    let err = decode_err(&format!("9f410f{short_sig}f6"));
    assert!(err.to_string().contains("LeiosCertificate.signature"));
}

#[test]
fn leios_certificate_rejects_wrong_array_length() {
    let sig = signature_hex();
    // Definite length 1.
    assert!(LeiosCertificate::from_hex("81410f").is_err());
    // Definite length 1 followed by a signature.
    assert!(LeiosCertificate::from_hex(&format!("81410f{sig}")).is_err());
    // Definite length 3.
    assert!(LeiosCertificate::from_hex(&format!("83410f{sig}01")).is_err());
}

#[test]
fn leios_certificate_rejects_invalid_cbor() {
    let sig = signature_hex();
    // Not an array.
    assert!(LeiosCertificate::from_hex(&sig).is_err());
    // Missing second field.
    assert!(LeiosCertificate::from_hex("82410f").is_err());
    // Signers is not a byte string.
    assert!(LeiosCertificate::from_hex(&format!("8201{sig}")).is_err());
    // Signature shorter than 48 bytes.
    let short_sig = format!("582f{}", "01".repeat(47));
    assert!(LeiosCertificate::from_hex(&format!("82410f{short_sig}")).is_err());
}
