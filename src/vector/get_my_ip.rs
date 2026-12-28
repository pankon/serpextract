use crate::engine::userbrowser::UserBrowser;
use log::info;
use serde_json::Value;
use std::error::Error;

pub async fn get_my_ip<T: Default + Clone>(
    user_browser: &mut UserBrowser<T>,
) -> Result<String, Box<dyn Error>> {
    let resp = user_browser
        .get("https://ipv4.wtfismyip.com/json".to_string())
        .await?;

    let value: Value = resp.json().await?;
    info!("{:?}", value);

    Ok(String::new())
}
