use crate::*;

#[test]
fn header_version_info_cbor_round_trip() {
    let info = HeaderVersionInfo::new(12, 7);
    assert_eq!(info.to_hex(), "820c07");
    assert_eq!(
        HeaderVersionInfo::from_bytes(info.to_bytes()).unwrap(),
        info
    );
    assert_eq!(HeaderVersionInfo::from_hex("820c07").unwrap(), info);

    let max = HeaderVersionInfo::new(u32::MAX, u32::MAX);
    assert_eq!(max.to_hex(), "821affffffff1affffffff");
    assert_eq!(HeaderVersionInfo::from_bytes(max.to_bytes()).unwrap(), max);
}

#[test]
fn header_version_info_matches_protocol_version_bytes() {
    let info = HeaderVersionInfo::new(12, 7);
    let protocol_version = ProtocolVersion::new(12, 7);
    assert_eq!(info.to_bytes(), protocol_version.to_bytes());
    assert_eq!(
        HeaderVersionInfo::from_bytes(protocol_version.to_bytes()).unwrap(),
        info
    );
}

#[test]
fn header_version_info_embedded_group_round_trip() {
    let info = HeaderVersionInfo::new(12, 7);
    let mut serializer = Serializer::new_vec();
    info.serialize_as_embedded_group(&mut serializer).unwrap();
    let bytes = serializer.finalize();
    assert_eq!(bytes, vec![0x0c, 0x07]);

    let mut raw = Deserializer::from(std::io::Cursor::new(bytes));
    let decoded =
        HeaderVersionInfo::deserialize_as_embedded_group(&mut raw, cbor_event::Len::Len(2))
            .unwrap();
    assert_eq!(decoded, info);
}

#[test]
fn header_version_info_indefinite_array() {
    let info = HeaderVersionInfo::new(12, 7);
    assert_eq!(HeaderVersionInfo::from_hex("9f0c07ff").unwrap(), info);
    assert!(HeaderVersionInfo::from_hex("9f0c07f6").is_err());
}

#[test]
fn header_version_info_indefinite_array_rejects_extra_integer() {
    assert!(HeaderVersionInfo::from_hex("9f0c0701ff").is_err());
}

#[test]
fn header_version_info_indefinite_array_rejects_missing_break() {
    assert!(HeaderVersionInfo::from_hex("9f0c07").is_err());
}

#[test]
fn header_version_info_rejects_wrong_array_length() {
    // Definite length 1.
    assert!(HeaderVersionInfo::from_hex("810c").is_err());
    // Definite length 1 followed by another integer.
    assert!(HeaderVersionInfo::from_hex("810c07").is_err());
    // Definite length 3.
    assert!(HeaderVersionInfo::from_hex("830c0701").is_err());
}

#[test]
fn header_version_info_rejects_invalid_cbor() {
    // Not an array.
    assert!(HeaderVersionInfo::from_hex("0c").is_err());
    // Missing second field.
    assert!(HeaderVersionInfo::from_hex("820c").is_err());
    // Value above u32::MAX.
    assert!(HeaderVersionInfo::from_hex("821b000000010000000007").is_err());
    assert!(HeaderVersionInfo::from_hex("820c1b0000000100000000").is_err());
}
