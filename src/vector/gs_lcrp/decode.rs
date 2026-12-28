use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use prost::Message;
use super::ChromeSearchboxStats;

/// Decode an existing capture for offline analysis. Unknown fields are not retained.
pub fn decode(value: &str) -> Result<ChromeSearchboxStats, Box<dyn std::error::Error + Send + Sync>> {
    let bytes = URL_SAFE_NO_PAD.decode(value)?;
    Ok(ChromeSearchboxStats::decode(bytes.as_slice())?)
}
