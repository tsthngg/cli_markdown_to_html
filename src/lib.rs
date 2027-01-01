pub mod parser;
pub mod renderer;

pub struct Options {
    pub full_page: bool,
    pub title: String,
}

pub fn convert(markdown: &str, _options: &Options) -> String {
    let blocks = parser::parse(markdown);
    let body = renderer::render_blocks(&blocks);
    if _options.full_page {
        renderer::wrap_document(&body, &_options.title)
    } else {
        body
    }
}