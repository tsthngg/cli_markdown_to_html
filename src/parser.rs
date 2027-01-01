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
    Bold(Vec<Inline>),
    Italic(Vec<Inline>),
    Code(String),
    Link {
        text: Vec<Inline>,
        url: String,
        title: Option<String>,
    },
    Image {
        alt: String,
        url: String,
        title: Option<String>,
    },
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

        if chars[index] == '*' || chars[index] == '_' {
            let delim = chars[index];
            let open_run = count_run(&chars, index, delim);
            let prev_is_alnum = index > 0 && chars[index - 1].is_alphanumeric();
            let next_is_ws = chars
                .get(index + open_run)
                .is_none_or(|c| c.is_whitespace());
            let can_open = (1..=3).contains(&open_run)
                && !next_is_ws
                && (delim != '_' || !prev_is_alnum);

            if can_open {
                if let Some(end) = find_closing_delim(&chars, index + open_run, delim, open_run) {
                    push_inline_text(&mut inlines, plain.drain(..).collect());
                    let inner_str: String = chars[index + open_run..end].iter().collect();
                    let inner = parse_inlines(&inner_str);
                    let node = match open_run {
                        1 => Inline::Italic(inner), 
                        2 => Inline::Bold(inner),
                        _ => Inline::Bold(vec![Inline::Italic(inner)]),
                    };
                    inlines.push(node);
                    index = end + open_run;
                    continue;
                }
            }

            for _ in 0..open_run {
                plain.push(delim);
            }
            index += open_run;
            continue;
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

        if chars[index..].starts_with(&['!', '[']) {
            if let Some((text_end, url_end)) = find_link(&chars, index + 1) {
                push_inline_text(&mut inlines, plain.drain(..).collect());
                let alt: String = chars[index + 2..text_end].iter().collect();
                let raw_dest: String = chars[text_end + 2..url_end].iter().collect();
                let (url, title) = split_url_and_title(&raw_dest);
                inlines.push(Inline::Image { alt, url, title });
                index = url_end + 1;
                continue;
            }
        }

        if chars[index] == '[' {
            if let Some((text_end, url_end)) = find_link(&chars, index) {
                push_inline_text(&mut inlines, plain.drain(..).collect());
                let link_text_raw: String = chars[index + 1..text_end].iter().collect();
                let raw_dest: String = chars[text_end + 2..url_end].iter().collect();
                let (url, title) = split_url_and_title(&raw_dest);
                inlines.push(Inline::Link {
                    text: parse_inlines(&link_text_raw),
                    url,
                    title,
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

fn find_closing_delim(
    chars: &[char],
    start: usize,
    delim: char,
    marker_len: usize,
) -> Option<usize> {
    let mut i = start;
    while i < chars.len() {
        if chars[i] == '\\' {
            i += 2;
            continue;
        }
        if chars[i] == '`' {
            let tick_len = count_run(chars, i, '`');
            if let Some(end) = find_closing_backticks(chars, i + tick_len, tick_len) {
                i = end + tick_len;
                continue;
            }
            i += tick_len;
            continue;
        }
        if chars[i] == delim {
            let run = count_run(chars, i, delim);
            let prev_is_ws = i == 0 || chars[i - 1].is_whitespace();
            let next_is_alnum = chars.get(i + run).is_some_and(|c| c.is_alphanumeric());
            let can_close = !prev_is_ws && i > start && (delim != '_' || !next_is_alnum);

            if can_close && run == marker_len {
                return Some(i);
            }
            let next_is_ws_or_punct = chars
                .get(i + run)
                .is_none_or(|c| c.is_whitespace() || c.is_ascii_punctuation());
            if can_close && run > marker_len && next_is_ws_or_punct {
                return Some(i + run - marker_len);
            }
            i += run;
            continue;
        }
        i += 1;
    }
    None
}

fn find_link(chars: &[char], start: usize) -> Option<(usize, usize)> {
    let mut depth = 1usize;
    let mut i = start + 1;
    let mut text_end = None;

    while i < chars.len() {
        if chars[i] == '\\' {
            i += 2;
            continue;
        }
        if chars[i] == '`' {
            let tick_len = count_run(chars, i, '`');
            if let Some(end) = find_closing_backticks(chars, i + tick_len, tick_len) {
                i = end + tick_len;
                continue;
            }
            i += tick_len;
            continue;
        }
        if chars[i] == '[' {
            depth += 1;
        } else if chars[i] == ']' {
            depth -= 1;
            if depth == 0 {
                text_end = Some(i);
                break;
            }
        }
        i += 1;
    }

    let text_end = text_end?;
    if chars.get(text_end + 1) != Some(&'(') {
        return None;
    }

    let mut in_quotes = false;
    let mut paren_depth = 1usize;
    let mut j = text_end + 2;
    let mut url_end = None;

    while j < chars.len() {
        if chars[j] == '\\' {
            j += 2;
            continue;
        }
        if chars[j] == '"' {
            in_quotes = !in_quotes;
        } else if !in_quotes {
            if chars[j] == '(' {
                paren_depth += 1;
            } else if chars[j] == ')' {
                paren_depth -= 1;
                if paren_depth == 0 {
                    url_end = Some(j);
                    break;
                }
            }
        }
        j += 1;
    }

    Some((text_end, url_end?))
}

fn split_url_and_title(raw: &str) -> (String, Option<String>) {
    let trimmed = raw.trim();
    if let Some((url_part, rest)) = trimmed.split_once(char::is_whitespace) {
        let rest = rest.trim();
        if let Some(title) = rest.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
            return (url_part.to_string(), Some(title.to_string()));
        }
    }
    (trimmed.to_string(), None)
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
                    vec![Inline::Bold(vec![Inline::Text("two".to_string())])],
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
                Inline::Bold(vec![Inline::Text("bold".to_string())]),
                Inline::Text(" ".to_string()),
                Inline::Italic(vec![Inline::Text("italic".to_string())]),
                Inline::Text(" ".to_string()),
                Inline::Code("code".to_string()),
                Inline::Text(" ".to_string()),
                Inline::Link {
                    text: vec![Inline::Text("link".to_string())],
                    url: "https://example.com".to_string(),
                    title: None,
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
