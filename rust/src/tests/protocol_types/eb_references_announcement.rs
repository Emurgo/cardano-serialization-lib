use crate::*;

#[test]
fn eb_references_announcement_new_and_getters() {
    let hash = BlockHash::from([1; 32]);
    let announcement = EbReferencesAnnouncement::new(&hash, 7);
    assert_eq!(announcement.eb_hash(), hash);
    assert_eq!(announcement.eb_size(), 7);
}

#[test]
fn eb_references_announcement_accepts_full_u32_range() {
    let hash = BlockHash::from([1; 32]);
    assert_eq!(EbReferencesAnnouncement::new(&hash, 0).eb_size(), 0);
    assert_eq!(
        EbReferencesAnnouncement::new(&hash, u32::MAX).eb_size(),
        u32::MAX
    );
}

#[test]
fn eb_references_announcement_clone_and_eq() {
    let hash = BlockHash::from([1; 32]);
    let other_hash = BlockHash::from([2; 32]);
    let announcement = EbReferencesAnnouncement::new(&hash, 7);
    assert_eq!(announcement.clone(), announcement);
    assert_eq!(announcement, EbReferencesAnnouncement::new(&hash, 7));
    assert_ne!(announcement, EbReferencesAnnouncement::new(&hash, 8));
    assert_ne!(announcement, EbReferencesAnnouncement::new(&other_hash, 7));
}

#[test]
fn eb_references_announcement_json_round_trip() {
    let hash = BlockHash::from([1; 32]);
    let announcement = EbReferencesAnnouncement::new(&hash, 7);
    let json = announcement.to_json().unwrap();
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value["eb_hash"], "01".repeat(32));
    assert_eq!(value["eb_size"], 7);
    assert_eq!(
        EbReferencesAnnouncement::from_json(&json).unwrap(),
        announcement
    );
}
