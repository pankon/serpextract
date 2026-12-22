use crate::atoms::goto_info::GotoInfo;
use log::info;
use std::error::Error;
use serde_json::Value;

pub fn extract_basic_gotos(html: String) -> Result<Vec<GotoInfo>, Box<dyn Error>> {
    let mut goto_info_vec = Vec::new();

    let fragment = scraper::Html::parse_document(&html);

    let price_selector = scraper::Selector::parse("a").unwrap();
    for element in fragment.select(&price_selector) {
        if let Some(data_chal) = element.attr("data-chal")
            && let Some(href) = element.attr("href")
        {
            info!("{:?}", element);

            let data_chal_struct = serde_json::from_str(data_chal);
            if let Err(e) = data_chal_struct {
                return Err(Box::new(e));
            }
            let data_chal_struct: Vec<Vec<Value>> = data_chal_struct.unwrap();

            goto_info_vec.push(GotoInfo {
                goto_link_original: href.to_string(),
                data_chal: data_chal_struct,
            })
        }
    }

    Ok(goto_info_vec)
}
