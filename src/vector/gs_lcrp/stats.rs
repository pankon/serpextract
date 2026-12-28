use super::SuggestionInfo;

/// Partial schema for inspecting captured Chrome searchbox statistics.
#[derive(Clone, PartialEq, prost::Message)]
pub struct ChromeSearchboxStats {
    #[prost(string, optional, tag = "2")]
    pub client_name: Option<String>,
    #[prost(message, repeated, tag = "6")]
    pub available_suggestions: Vec<SuggestionInfo>,
    #[prost(uint32, optional, tag = "37")]
    pub num_zero_prefix_suggestions_shown: Option<u32>,
    #[prost(bool, optional, tag = "38")]
    pub zero_prefix_enabled: Option<bool>,
    #[prost(fixed64, repeated, packed = "false", tag = "94")]
    pub gws_event_id_hash: Vec<u64>,
}
