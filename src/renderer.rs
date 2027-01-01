use crate::parser::{Block, Inline};

pub fn escape_html(input: &str) -> String {
    let mut escaped = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(ch),
        }
    }
    escaped
}

pub fn render_inlines(inlines: &[Inline]) -> String {
    let mut rendered = String::new();
    for inline in inlines {
        match inline {
            Inline::Text(text) => rendered.push_str(&escape_html(text)),
            Inline::Bold(children) => {
                rendered.push_str("<strong>");
                rendered.push_str(&render_inlines(children));
                rendered.push_str("</strong>");
            }
            Inline::Italic(children) => {
                rendered.push_str("<em>");
                rendered.push_str(&render_inlines(children));
                rendered.push_str("</em>");
            }
            Inline::Code(text) => {
                rendered.push_str("<code>");
                rendered.push_str(&escape_html(text));
                rendered.push_str("</code>");
            }
            Inline::Link { text, url, title } => {
                rendered.push_str("<a href=\"");
                rendered.push_str(&escape_html(url));
                rendered.push('"');
                if let Some(title) = title {
                    rendered.push_str(" title=\"");
                    rendered.push_str(&escape_html(title));
                    rendered.push('"');
                }
                rendered.push('>');
                rendered.push_str(&render_inlines(text));
                rendered.push_str("</a>");
            }
            Inline::Image { alt, url, title } => {
                rendered.push_str("<img src=\"");
                rendered.push_str(&escape_html(url));
                rendered.push_str("\" alt=\"");
                rendered.push_str(&escape_html(alt));
                rendered.push('"');
                if let Some(title) = title {
                    rendered.push_str(" title=\"");
                    rendered.push_str(&escape_html(title));
                    rendered.push('"');
                }
                rendered.push_str(" />");
            }
        }
    }
    rendered
}

pub fn render_blocks(blocks: &[Block]) -> String {
    let mut rendered = String::new();
    for block in blocks {
        match block {
            Block::Paragraph(inlines) => {
                rendered.push_str("<p>");
                rendered.push_str(&render_inlines(inlines));
                rendered.push_str("</p>");
            }
            Block::Heading { level, inlines } => {
                let tag = format!("h{}", level);
                rendered.push_str(&format!("<{}>", tag));
                rendered.push_str(&render_inlines(inlines));
                rendered.push_str(&format!("</{}>", tag));
            }
            Block::CodeBlock{lang, code} => {
                rendered.push_str("<pre><code");
                if let Some(lang) = lang {
                    rendered.push_str(&format!(" class=\"language-{}\"", escape_html(lang)));
                }
                rendered.push_str(">");
                rendered.push_str(&escape_html(code));
                rendered.push_str("</code></pre>");
            }
            Block::UnorderedList(items) => {
                rendered.push_str("<ul>");
                for item in items {
                    rendered.push_str("<li>");
                    rendered.push_str(&render_inlines(item));
                    rendered.push_str("</li>");
                }
                rendered.push_str("</ul>");
            }
            Block::Blockquote(inlines) => {
                rendered.push_str("<blockquote>");
                rendered.push_str(&render_inlines(inlines));
                rendered.push_str("</blockquote>");
            }
            Block::HorizontalRule => {
                rendered.push_str("<hr />");
            }
        }
    }
    rendered
}

pub fn wrap_document(body: &str, title: &str) -> String {
    format!(
        "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"UTF-8\">\n<title>{}</title>\n</head>\n<body>\n{}\n</body>\n</html>",
        escape_html(title),
        body
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_html() {
        assert_eq!(escape_html("<div>"), "&lt;div&gt;");
        assert_eq!(escape_html("&"), "&amp;");
        assert_eq!(escape_html("\""), "&quot;");
        assert_eq!(escape_html("'"), "&#39;");
    }

    #[test]
    fn test_render_inlines() {
        let inlines = vec![
            Inline::Text("Hello".to_string()),
            Inline::Bold(vec![Inline::Text("World".to_string())]),
            Inline::Italic(vec![Inline::Text("!".to_string())]),
            Inline::Code("code".to_string()),
            Inline::Link {
                text: vec![Inline::Text("Rust".to_string())],
                url: "https://www.rust-lang.org/".to_string(),
                title: Some("Rust Lang".to_string()),
            },
            Inline::Image {
                alt: "Logo".to_string(),
                url: "logo.png".to_string(),
                title: None,
            },
        ];
        let rendered = render_inlines(&inlines);
        assert_eq!(
            rendered,
            "Hello<strong>World</strong><em>!</em><code>code</code><a href=\"https://www.rust-lang.org/\" title=\"Rust Lang\">Rust</a><img src=\"logo.png\" alt=\"Logo\" />"
        );
    }
}