use crate::*;

#[test]
fn peras_certificate_cbor_round_trip() {
    let value = PerasCertificate::new(vec![1, 2, 3]);
    let hex = "43010203";
    assert_eq!(value.to_hex(), hex);
    assert_eq!(
        PerasCertificate::from_bytes(value.to_bytes()).unwrap(),
        value
    );
    assert_eq!(PerasCertificate::from_hex(hex).unwrap(), value);

    let empty = PerasCertificate::new(vec![]);
    assert_eq!(empty.to_hex(), "40");
    assert_eq!(
        PerasCertificate::from_bytes(empty.to_bytes()).unwrap(),
        empty
    );

    let long = PerasCertificate::new(vec![4; 300]);
    assert_eq!(long.to_hex(), format!("59012c{}", "04".repeat(300)));
    assert_eq!(PerasCertificate::from_bytes(long.to_bytes()).unwrap(), long);
}

#[test]
fn peras_certificate_indefinite_byte_string() {
    assert_eq!(
        PerasCertificate::from_hex("5f4101420203ff").unwrap(),
        PerasCertificate::new(vec![1, 2, 3])
    );
    // Missing break.
    assert!(PerasCertificate::from_hex("5f4101").is_err());
    // Chunk is not a byte string.
    assert!(PerasCertificate::from_hex("5f01ff").is_err());
}

#[test]
fn peras_certificate_rejects_invalid_cbor() {
    // Not a byte string.
    assert!(PerasCertificate::from_hex("01").is_err());
    assert!(PerasCertificate::from_hex("80").is_err());
    // Truncated byte string.
    assert!(PerasCertificate::from_hex("430102").is_err());
}
