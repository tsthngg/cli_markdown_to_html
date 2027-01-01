pub mod parser;
pub mod renderer;

pub struct Options {
    pub full_page: bool,
    pub title: String,
}

pub fn convert(markdown: &str, options: &Options) -> String {
    let blocks = parser::parse(markdown);
    let body = renderer::render_blocks(&blocks);
    if options.full_page {
        renderer::wrap_document(&body, &options.title)
    } else {
        body
    }
}