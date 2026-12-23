use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Debug)]
pub struct GotoInfo {
    pub goto_link_original: String,
    pub data_chal: Option<Vec<Vec<Value>>>,
}
