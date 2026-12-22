use crate::atoms::goto_info::GotoInfo;
use log::info;
use std::error::Error;

pub fn extract_basic_gotos(html: String) -> Result<Vec<GotoInfo>, Box<dyn Error>> {
    let mut goto_info_vec = Vec::new();

    let fragment = scraper::Html::parse_document(&html);

    let price_selector = scraper::Selector::parse("a").unwrap();
    for element in fragment.select(&price_selector) {
        if let Some(data_chal) = element.attr("data-chal")
            && let Some(href) = element.attr("href")
        {
            info!("{:?}", element);
            goto_info_vec.push(GotoInfo {
                goto_link_original: href.to_string(),
                data_chal: data_chal.to_string(),
            })
        }
    }

    Ok(goto_info_vec)
}
