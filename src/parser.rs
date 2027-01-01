#[derive(Debug, PartialEq)]
pub enum Block {
    Heading { level: u8, inlines: Vec<Inline> },
    Paragraph(Vec<Inline>),
    CodeBlock { lang: Option<String>, code: String },
    UnorderedList(Vec<Vec<Inline>>),
    Blockquote(Vec<Inline>),
    HorizontalRule,
}

#[derive(Debug, PartialEq)]
pub enum Inline {
    Text(String),
    Bold(String),
    Italic(String),
    Code(String),
    Link { text: String, url: String },
}

pub fn parse(markdown: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut in_code_block = false;
    let mut code_lang: Option<String> = None;
    let mut code_lines: Vec<String> = Vec::new();
    let mut paragraph_lines: Vec<String> = Vec::new();
    let mut list_items: Vec<Vec<Inline>> = Vec::new();
    let mut quote_lines: Vec<String> = Vec::new();

    for line in markdown.lines() {
        if in_code_block {
            if line.trim_start().starts_with("```") {
                blocks.push(Block::CodeBlock {
                    lang: code_lang.take(),
                    code: code_lines.join("\n"),
                });
                code_lines.clear();
                in_code_block = false;
            } else {
                code_lines.push(line.to_string());
            }
            continue;
        }

        let trimmed_start = line.trim_start();
        if trimmed_start.starts_with("```") {
            flush_paragraph(&mut blocks, &mut paragraph_lines);
            flush_list(&mut blocks, &mut list_items);
            flush_quote(&mut blocks, &mut quote_lines);

            let lang = trimmed_start[3..].trim();
            code_lang = if lang.is_empty() {
                None
            } else {
                Some(lang.to_string())
            };
            code_lines.clear();
            in_code_block = true;
            continue;
        }

        if line.trim().is_empty() {
            flush_paragraph(&mut blocks, &mut paragraph_lines);
            flush_list(&mut blocks, &mut list_items);
            flush_quote(&mut blocks, &mut quote_lines);
            continue;
        }

        if let Some(heading) = parse_heading(line) {
            flush_paragraph(&mut blocks, &mut paragraph_lines);
            flush_list(&mut blocks, &mut list_items);
            flush_quote(&mut blocks, &mut quote_lines);
            blocks.push(heading);
            continue;
        }

        if is_horizontal_rule(line) {
            flush_paragraph(&mut blocks, &mut paragraph_lines);
            flush_list(&mut blocks, &mut list_items);
            flush_quote(&mut blocks, &mut quote_lines);
            blocks.push(Block::HorizontalRule);
            continue;
        }

        if let Some(item) = unordered_list_item(line) {
            flush_paragraph(&mut blocks, &mut paragraph_lines);
            flush_quote(&mut blocks, &mut quote_lines);
            list_items.push(parse_inlines(item));
            continue;
        }

        if let Some(text) = blockquote_line(line) {
            flush_paragraph(&mut blocks, &mut paragraph_lines);
            flush_list(&mut blocks, &mut list_items);
            quote_lines.push(text.to_string());
            continue;
        }

        flush_list(&mut blocks, &mut list_items);
        flush_quote(&mut blocks, &mut quote_lines);
        paragraph_lines.push(line.to_string());
    }

    if in_code_block {
        blocks.push(Block::CodeBlock {
            lang: code_lang,
            code: code_lines.join("\n"),
        });
    } else {
        flush_paragraph(&mut blocks, &mut paragraph_lines);
        flush_list(&mut blocks, &mut list_items);
        flush_quote(&mut blocks, &mut quote_lines);
    }

    blocks
}

fn parse_heading(line: &str) -> Option<Block> {
    let trimmed = line.trim();
    let level = trimmed.chars().take_while(|&c| c == '#').count();
    if !(1..=6).contains(&level) {
        return None;
    }

    let bytes = trimmed.as_bytes();
    let has_heading_space = bytes.get(level).is_none_or(|&c| c == b' ' || c == b'\t');
    if !has_heading_space {
        return None;
    }

    let text = trimmed[level..].trim();
    Some(Block::Heading {
        level: level as u8,
        inlines: parse_inlines(text),
    })
}

fn is_horizontal_rule(line: &str) -> bool {
    matches!(line.trim(), "---" | "***" | "___")
}

fn unordered_list_item(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    for prefix in ["- ", "* ", "+ "] {
        if let Some(item) = trimmed.strip_prefix(prefix) {
            return Some(item.trim());
        }
    }
    None
}

fn blockquote_line(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    if let Some(text) = trimmed.strip_prefix("> ") {
        Some(text)
    } else if trimmed == ">" {
        Some("")
    } else {
        None
    }
}

fn flush_paragraph(blocks: &mut Vec<Block>, lines: &mut Vec<String>) {
    if !lines.is_empty() {
        let text = lines.join("\n");
        blocks.push(Block::Paragraph(parse_inlines(&text)));
        lines.clear();
    }
}

fn flush_list(blocks: &mut Vec<Block>, items: &mut Vec<Vec<Inline>>) {
    if !items.is_empty() {
        blocks.push(Block::UnorderedList(std::mem::take(items)));
    }
}

fn flush_quote(blocks: &mut Vec<Block>, lines: &mut Vec<String>) {
    if !lines.is_empty() {
        blocks.push(Block::Blockquote(parse_inlines(&lines.join("\n"))));
        lines.clear();
    }
}

fn parse_inlines(text: &str) -> Vec<Inline> {
    let mut inlines = Vec::new();
    let mut plain = String::new();
    let mut index = 0;
    let chars: Vec<char> = text.chars().collect();

    while index < chars.len() {
        if chars[index] == '\\' {
            if let Some(&next) = chars.get(index + 1) {
                if next.is_ascii_punctuation() {
                    plain.push(next);
                    index += 2;
                    continue;
                }
            }
            plain.push('\\');
            index += 1;
            continue;
        }

        if chars[index..].starts_with(&['*', '*']) {
            if let Some(end) = find_closing(&chars, index + 2, "**") {
                push_inline_text(&mut inlines, plain.drain(..).collect());
                let inner: String = chars[index + 2..end].iter().collect();
                inlines.push(Inline::Bold(inner));
                index = end + 2;
                continue;
            }
        }

        if chars[index] == '*' {
            if let Some(end) = find_closing_char(&chars, index + 1, '*') {
                push_inline_text(&mut inlines, plain.drain(..).collect());
                let inner: String = chars[index + 1..end].iter().collect();
                inlines.push(Inline::Italic(inner));
                index = end + 1;
                continue;
            }
        }

        if chars[index] == '`' {
            let tick_len = count_run(&chars, index, '`');
            if let Some(end) = find_closing_backticks(&chars, index + tick_len, tick_len) {
                push_inline_text(&mut inlines, plain.drain(..).collect());
                let mut code: String = chars[index + tick_len..end].iter().collect();
                if code.len() >= 2
                    && code.starts_with(' ')
                    && code.ends_with(' ')
                    && code.chars().any(|c| c != ' ')
                {
                    code = code[1..code.len() - 1].to_string();
                }
                inlines.push(Inline::Code(code));
                index = end + tick_len;
                continue;
            }
            for _ in 0..tick_len {
                plain.push('`');
            }
            index += tick_len;
            continue;
        }

        if chars[index] == '[' {
            if let Some((text_end, url_end)) = find_link(&chars, index) {
                push_inline_text(&mut inlines, plain.drain(..).collect());
                let link_text: String = chars[index + 1..text_end].iter().collect();
                let url: String = chars[text_end + 2..url_end].iter().collect();
                inlines.push(Inline::Link {
                    text: link_text,
                    url,
                });
                index = url_end + 1;
                continue;
            }
        }

        plain.push(chars[index]);
        index += 1;
    }

    push_inline_text(&mut inlines, plain);
    inlines
}

fn push_inline_text(inlines: &mut Vec<Inline>, text: String) {
    if text.is_empty() {
        return;
    }
    if let Some(Inline::Text(previous)) = inlines.last_mut() {
        previous.push_str(&text);
    } else {
        inlines.push(Inline::Text(text));
    }
}

fn find_closing(chars: &[char], start: usize, closing: &str) -> Option<usize> {
    if start >= chars.len() {
        return None;
    }
    let closing: Vec<char> = closing.chars().collect();
    if closing.len() == 2 {
        chars[start..]
            .windows(2)
            .position(|window| window == closing)
            .map(|pos| start + pos)
    } else {
        None
    }
}

fn find_closing_char(chars: &[char], start: usize, closing: char) -> Option<usize> {
    if start >= chars.len() {
        return None;
    }
    chars[start..]
        .iter()
        .position(|&c| c == closing)
        .map(|pos| start + pos)
}

fn find_link(chars: &[char], start: usize) -> Option<(usize, usize)> {
    let text_end = chars[start + 1..].iter().position(|&c| c == ']')? + start + 1;
    if chars.get(text_end + 1) != Some(&'(') {
        return None;
    }
    let url_end = chars[text_end + 2..].iter().position(|&c| c == ')')? + text_end + 2;
    Some((text_end, url_end))
}

fn count_run(chars: &[char], start: usize, target: char) -> usize {
    chars[start..].iter().take_while(|&&c| c == target).count()
}

fn find_closing_backticks(chars: &[char], mut i: usize, tick_len: usize) -> Option<usize> {
    while i < chars.len() {
        if chars[i] == '`' {
            let run = count_run(chars, i, '`');
            if run == tick_len {
                return Some(i);
            }
            i += run;
        } else {
            i += 1;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_blocks_in_markdown_order() {
        let markdown =
            "# Heading\n\n- one\n- **two**\n\n> quote\n\n---\n\n```rust\nfn main() {}\n```";

        assert_eq!(
            parse(markdown),
            vec![
                Block::Heading {
                    level: 1,
                    inlines: vec![Inline::Text("Heading".to_string())],
                },
                Block::UnorderedList(vec![
                    vec![Inline::Text("one".to_string())],
                    vec![Inline::Bold("two".to_string())],
                ]),
                Block::Blockquote(vec![Inline::Text("quote".to_string())]),
                Block::HorizontalRule,
                Block::CodeBlock {
                    lang: Some("rust".to_string()),
                    code: "fn main() {}".to_string(),
                },
            ]
        );
    }

    #[test]
    fn parses_inline_formats() {
        assert_eq!(
            parse_inlines("hello **bold** *italic* `code` [link](https://example.com)"),
            vec![
                Inline::Text("hello ".to_string()),
                Inline::Bold("bold".to_string()),
                Inline::Text(" ".to_string()),
                Inline::Italic("italic".to_string()),
                Inline::Text(" ".to_string()),
                Inline::Code("code".to_string()),
                Inline::Text(" ".to_string()),
                Inline::Link {
                    text: "link".to_string(),
                    url: "https://example.com".to_string(),
                },
            ]
        );
    }

    #[test]
    fn only_treats_hashes_as_heading_when_followed_by_space() {
        assert_eq!(parse_heading("#heading"), None);
        assert_eq!(
            parse_heading("###### heading"),
            Some(Block::Heading {
                level: 6,
                inlines: vec![Inline::Text("heading".to_string())],
            })
        );
        assert_eq!(parse_heading("####### heading"), None);
    }
}
