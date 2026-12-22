use crate::atoms::goto_info::GotoInfo;
use log::info;
use std::error::Error;
use serde_json::Value;

pub fn extract_returned_redirect(html: String) -> Result<Option<String>, Box<dyn Error>> {
    let fragment = scraper::Html::parse_document(&html);

    let price_selector = scraper::Selector::parse("a")?;
    for element in fragment.select(&price_selector) {
        if let Some(href) = element.attr("href") {
            return Ok(Some(href.to_string()));
        }
    }

    Ok(None)
}
