use crate::*;

#[test]
fn header_version_info_new_and_getters() {
    let info = HeaderVersionInfo::new(12, 7);
    assert_eq!(info.highest_supported_major_version(), 12);
    assert_eq!(info.self_reported_software_tag(), 7);
}

#[test]
fn header_version_info_accepts_full_u32_range() {
    let low = HeaderVersionInfo::new(0, 0);
    assert_eq!(low.highest_supported_major_version(), 0);
    assert_eq!(low.self_reported_software_tag(), 0);

    let high = HeaderVersionInfo::new(u32::MAX, u32::MAX);
    assert_eq!(high.highest_supported_major_version(), u32::MAX);
    assert_eq!(high.self_reported_software_tag(), u32::MAX);
}

#[test]
fn header_version_info_clone_eq_and_ord() {
    let info = HeaderVersionInfo::new(12, 7);
    assert_eq!(info.clone(), info);
    assert_eq!(info, HeaderVersionInfo::new(12, 7));
    assert_ne!(info, HeaderVersionInfo::new(7, 12));
    assert!(info < HeaderVersionInfo::new(12, 8));
    assert!(info < HeaderVersionInfo::new(13, 0));
}

#[test]
fn header_version_info_json_round_trip() {
    let info = HeaderVersionInfo::new(12, 7);
    let json = info.to_json().unwrap();
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value["highest_supported_major_version"], 12);
    assert_eq!(value["self_reported_software_tag"], 7);
    assert_eq!(HeaderVersionInfo::from_json(&json).unwrap(), info);
}
