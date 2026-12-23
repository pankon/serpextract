/*
something like:

[{ id: '_7IUra-Q-t6vDxw_ej5kx_52' }, function () {
    jsl.dh(this.id, "\x3csvg focusable=\"false\" aria-hidden=\"true\" viewBox=\"0 -960 960 960\">\x3cpath d=\"M480-344 240-584l56-56 184,184 184-184 56,56Z\">\x3c/path>\x3c/svg>");
}],
 */
use crate::atoms::almost_rendered_html::{AlmostRenderedHtml, InjectedHtml};
use crate::utils::str_utils::{
    find_substr_quoted_simple_all_with_locs, find_substr_quoted_simple_from_idx,
};
use std::error::Error;

pub fn extract_injected_html(source_html: String) -> Result<AlmostRenderedHtml, Box<dyn Error>> {
    let mut out = Vec::new();

    let found_ids = find_substr_quoted_simple_all_with_locs(&source_html, "[{id:");
    if found_ids.is_none() {
        return Ok(AlmostRenderedHtml {
            html: source_html,
            injected_snippets: vec![],
        });
    }
    let found_ids = found_ids.unwrap();

    for current_id_found in found_ids {
        if let Some(injected_html) =
            find_substr_quoted_simple_from_idx(&source_html, current_id_found.end + 1, "this.id,")
        {
            let scrubbed = injected_html.string.replace("\\x3c", "<");

            out.push(InjectedHtml {
                html: scrubbed,
                id: current_id_found.string,
            })
        }
    }

    // scrub str

    Ok(AlmostRenderedHtml {
        html: source_html,
        injected_snippets: out,
    })
}
