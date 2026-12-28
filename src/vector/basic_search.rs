use crate::engine::userbrowser::UserBrowser;
use log::info;
use serde_json::Value;
use std::error::Error;

pub struct BasicSearchInput {
    query: String,
}

pub async fn basic_search<T: Default + Clone>(
    user_browser: &mut UserBrowser<T>,
    basic_search_input: &BasicSearchInput,
) -> Result<String, Box<dyn Error>> {
    let resp = user_browser
        .get(format!(
            "https://www.google.com/search?{}",
            basic_search_input.query
        ))
        .await?;

    // result is a html, block, etc.

    Ok(String::new())
}
