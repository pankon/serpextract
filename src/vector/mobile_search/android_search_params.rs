// https://www.google.com/search?
//  q=closest+coffee&
//  oq=closest+coffee&
//  gs_lcrp=EgZjaHJvbWUyBggAEEUYOTIHCAEQABiABDIICAIQABgWGB4yCAgDEAAYFhgeMggIBBAAGBYYHjIICAUQABgWGB4yCAgGEAAYFhgeMggIBxAAGBYYHjIICAgQABgWGB4yCAgJEAAYFhgeMggIChAAGBYYHjIICAsQABgWGB4yCAgMEAAYFhgeMggIDRAAGBYYHjIICA4QABgWGB7SAQgzMzM4ajBqN6gCBrACAfEF_iTmBDNlkkg&
//  sourceid=chrome-mobile&
//  source=chrome.ob&
//  ie=UTF-8

use crate::atoms::to_query::ToQuery;

pub struct AndroidSearchParams {
    pub q: String,
    pub oq: String,
    pub gs_lcrp: String,
    pub source_id: String,
    pub source: String,
    pub ie: String,
}

impl ToQuery for AndroidSearchParams {
    fn to_query(&mut self) -> String {
        format!(
            "q={}&oq={}&gs_lcrp={}&sourceid={}&source={}&ie={}",
            self.q, self.oq, self.gs_lcrp, self.source_id, self.source, self.ie
        )
    }
}
