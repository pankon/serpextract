#[derive(Clone, PartialEq, prost::Message)]
pub struct SuggestionInfo {
    #[prost(int32, optional, tag = "1")]
    pub index: Option<i32>,
    #[prost(uint32, optional, tag = "2")]
    pub r#type: Option<u32>,
    #[prost(uint32, repeated, packed = "false", tag = "3")]
    pub subtypes: Vec<u32>,
}
