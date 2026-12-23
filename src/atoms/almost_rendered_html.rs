pub struct InjectedHtml {
    pub html: String,
    pub id: String,
}

pub struct AlmostRenderedHtml {
    pub html: String,
    pub injected_snippets: Vec<InjectedHtml>
}