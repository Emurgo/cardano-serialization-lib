use crate::*;

fn announcement(eb_size: u32) -> EbReferencesAnnouncement {
    EbReferencesAnnouncement::new(&BlockHash::from([1; 32]), eb_size)
}

// CBOR byte string of 32 bytes, all 0x01.
fn hash_hex() -> String {
    format!("5820{}", "01".repeat(32))
}

#[test]
fn eb_references_announcement_cbor_round_trip() {
    let value = announcement(7);
    let hex = format!("82{}07", hash_hex());
    assert_eq!(value.to_hex(), hex);
    assert_eq!(
        EbReferencesAnnouncement::from_bytes(value.to_bytes()).unwrap(),
        value
    );
    assert_eq!(EbReferencesAnnouncement::from_hex(&hex).unwrap(), value);

    let max = announcement(u32::MAX);
    assert_eq!(max.to_hex(), format!("82{}1affffffff", hash_hex()));
    assert_eq!(
        EbReferencesAnnouncement::from_bytes(max.to_bytes()).unwrap(),
        max
    );
}

#[test]
fn eb_references_announcement_embedded_group_round_trip() {
    let value = announcement(7);
    let mut serializer = Serializer::new_vec();
    value.serialize_as_embedded_group(&mut serializer).unwrap();
    let bytes = serializer.finalize();
    assert_eq!(hex::encode(&bytes), format!("{}07", hash_hex()));

    let mut raw = Deserializer::from(std::io::Cursor::new(bytes));
    let decoded =
        EbReferencesAnnouncement::deserialize_as_embedded_group(&mut raw, cbor_event::Len::Len(2))
            .unwrap();
    assert_eq!(decoded, value);
}

#[test]
fn eb_references_announcement_indefinite_array() {
    let hash = hash_hex();
    assert_eq!(
        EbReferencesAnnouncement::from_hex(&format!("9f{hash}07ff")).unwrap(),
        announcement(7)
    );
    assert!(EbReferencesAnnouncement::from_hex(&format!("9f{hash}07f6")).is_err());
}

#[test]
fn eb_references_announcement_indefinite_array_rejects_extra_integer() {
    assert!(EbReferencesAnnouncement::from_hex(&format!("9f{}0701ff", hash_hex())).is_err());
}

#[test]
fn eb_references_announcement_indefinite_array_rejects_missing_break() {
    assert!(EbReferencesAnnouncement::from_hex(&format!("9f{}07", hash_hex())).is_err());
}

#[test]
fn eb_references_announcement_rejects_wrong_array_length() {
    let hash = hash_hex();
    // Definite length 1.
    assert!(EbReferencesAnnouncement::from_hex(&format!("81{hash}")).is_err());
    // Definite length 1 followed by another integer.
    assert!(EbReferencesAnnouncement::from_hex(&format!("81{hash}07")).is_err());
    // Definite length 3.
    assert!(EbReferencesAnnouncement::from_hex(&format!("83{hash}0701")).is_err());
}

#[test]
fn eb_references_announcement_rejects_invalid_cbor() {
    let hash = hash_hex();
    // Not an array.
    assert!(EbReferencesAnnouncement::from_hex(&hash).is_err());
    // Missing second field.
    assert!(EbReferencesAnnouncement::from_hex(&format!("82{hash}")).is_err());
    // Hash is not a byte string.
    assert!(EbReferencesAnnouncement::from_hex("820c07").is_err());
    // Hash shorter than 32 bytes.
    let short_hash = format!("581f{}", "01".repeat(31));
    assert!(EbReferencesAnnouncement::from_hex(&format!("82{short_hash}07")).is_err());
    // Size above u32::MAX.
    assert!(EbReferencesAnnouncement::from_hex(&format!("82{hash}1b0000000100000000")).is_err());
}
