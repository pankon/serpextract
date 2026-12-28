use super::decode;

#[test]
fn decodes_minimal_fixture() {
    let stats = decode("EgZjaHJvbWUyCQgAEEUYORiABKgCBrACAQ").unwrap();
    assert_eq!(stats.client_name.as_deref(), Some("chrome"));
    assert_eq!(stats.available_suggestions.len(), 1);
    let suggestion = &stats.available_suggestions[0];
    assert_eq!(suggestion.index, Some(0));
    assert_eq!(suggestion.r#type, Some(69));
    assert_eq!(suggestion.subtypes, vec![57, 512]);
    assert_eq!(stats.num_zero_prefix_suggestions_shown, Some(6));
    assert_eq!(stats.zero_prefix_enabled, Some(true));
    assert!(stats.gws_event_id_hash.is_empty());
}

#[test]
fn invalid_base64_returns_error() {
    assert!(decode("!!!").is_err());
}
