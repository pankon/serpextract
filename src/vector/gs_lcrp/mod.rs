//! Offline inspection of captured gs_lcrp messages.
pub mod decode;
pub mod stats;
pub mod suggestion_info;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
pub use decode::decode;
use prost::Message;
pub use stats::ChromeSearchboxStats;
pub use suggestion_info::SuggestionInfo;

/// Decode an existing capture for offline analysis. Unknown fields are not retained.
pub fn encode(
    value: &ChromeSearchboxStats,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let mut buf = vec![];
    value.encode(&mut buf)?;
    Ok(URL_SAFE_NO_PAD.encode(buf))
}

#[cfg(test)]
mod tests;
