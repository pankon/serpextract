use crate::atoms::almost_rendered_html::AlmostRenderedHtml;
use crate::atoms::goto_info::GotoInfo;
use log::info;
use scraper::Html;
use serde_json::Value;
use std::error::Error;

pub fn extract_basic_gotos(rendered: &AlmostRenderedHtml) -> Result<Vec<GotoInfo>, Box<dyn Error>> {
    let mut goto_info_vec = Vec::new();

    let fragment = scraper::Html::parse_document(&rendered.html);
    if let Some(value) = extract_goto_info(&mut goto_info_vec, &fragment)
        && let Ok(value) = value
    {
        goto_info_vec.extend(value);
    }

    for injected_html in &rendered.injected_snippets {
        // there is a much faster way to do this by identifying the div whose role="presentation"
        if !injected_html.html.contains("goto?") {
            continue;
        }

        let fragment = scraper::Html::parse_fragment(&injected_html.html);
        if let Some(value) = extract_goto_info(&mut goto_info_vec, &fragment)
            && let Ok(value) = value
        {
            goto_info_vec.extend(value);
        }
        // else if let Some(value) = extract_goto_info_backup(&mut goto_info_vec, &fragment)
        //     && let Ok(value) = value
        // {
        //     goto_info_vec.extend(value);
        // }
    }

    Ok(goto_info_vec)
}

fn extract_goto_info(
    goto_info_vec: &mut Vec<GotoInfo>,
    fragment: &Html,
) -> Option<Result<Vec<GotoInfo>, Box<dyn Error>>> {
    let a_selector = scraper::Selector::parse("a").unwrap();
    for element in fragment.select(&a_selector) {
        if let Some(data_chal) = element.attr("data-chal")
            && let Some(href) = element.attr("href")
        {
            info!("{:?}", element);

            let data_chal_struct = serde_json::from_str(data_chal);
            if let Err(e) = data_chal_struct {
                return Some(Err(Box::new(e)));
            }
            let data_chal_struct: Vec<Vec<Value>> = data_chal_struct.unwrap();

            goto_info_vec.push(GotoInfo {
                goto_link_original: href.to_string(),
                data_chal: Some(data_chal_struct),
            })
        }
    }
    None
}

fn extract_goto_info_backup(
    goto_info_vec: &mut Vec<GotoInfo>,
    fragment: &Html,
) -> Option<Result<Vec<GotoInfo>, Box<dyn Error>>> {
    let a_selector = scraper::Selector::parse("a").unwrap();
    for element in fragment.select(&a_selector) {
        if let Some(href) = element.attr("href")
            && href.contains("goto?")
        {
            let href = href.replace("\\\"", "");
            info!("{:?}", element);

            goto_info_vec.push(GotoInfo {
                goto_link_original: href.to_string(),
                data_chal: None,
            })
        }
    }
    None
}
