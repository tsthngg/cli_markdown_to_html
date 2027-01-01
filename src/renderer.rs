use crate::parser::{Block, Inline, ListItem};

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
    let mut parts = Vec::with_capacity(blocks.len());
    for block in blocks {
        let html = match block {
            Block::Paragraph(inlines) => {
                format!("<p>{}</p>", render_inlines(inlines))
            }
            Block::Heading { level, inlines } => {
                format!("<h{level}>{}</h{level}>", render_inlines(inlines))
            }
            Block::CodeBlock { lang, code } => {
                let class_attr = lang
                    .as_deref()
                    .map(|l| format!(" class=\"language-{}\"", escape_html(l)))
                    .unwrap_or_default();
                format!("<pre><code{class_attr}>{}</code></pre>", escape_html(code))
            }
            Block::List { ordered, items } => render_list(*ordered, items),
            Block::Blockquote(inner_blocks) => {
                let inner = render_blocks(inner_blocks);
                if inner.is_empty() {
                    "<blockquote></blockquote>".to_string()
                } else {
                    format!("<blockquote>\n{inner}\n</blockquote>")
                }
            }
            Block::HorizontalRule => "<hr />".to_string(),
        };
        parts.push(html);
    }
    parts.join("\n")
}

fn render_list(ordered: bool, items: &[ListItem]) -> String {
    let tag = if ordered { "ol" } else { "ul" };
    let mut rendered = format!("<{tag}>\n");
    for item in items {
        rendered.push_str("<li>");
        rendered.push_str(&render_inlines(&item.inlines));
        if !item.children.is_empty() {
            rendered.push('\n');
            rendered.push_str(&render_blocks(&item.children));
            rendered.push('\n');
        }
        rendered.push_str("</li>\n");
    }
    rendered.push_str(&format!("</{tag}>"));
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