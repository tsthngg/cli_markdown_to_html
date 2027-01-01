#[derive(Debug, PartialEq)]
pub enum Block {
    Heading { level: u8, inlines: Vec<Inline> },
    Paragraph(Vec<Inline>),
    CodeBlock { lang: Option<String>, code: String },
    List { ordered: bool, items: Vec<ListItem> },
    Blockquote(Vec<Block>),
    HorizontalRule,
}

#[derive(Debug, PartialEq)]
pub struct ListItem {
    pub inlines: Vec<Inline>,
    pub children: Vec<Block>,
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
    let mut code_fence_len: Option<usize> = None;
    let mut code_lang: Option<String> = None;
    let mut code_lines: Vec<String> = Vec::new();
    let mut paragraph_lines: Vec<String> = Vec::new();
    let mut quote_lines: Vec<String> = Vec::new();

    let lines: Vec<&str> = markdown.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if let Some(open_len) = code_fence_len {
            let indent = line.len() - line.trim_start_matches(' ').len();
            let rest = &line[indent..];
            let close_len = rest.bytes().take_while(|&b| b == b'`').count();
            if indent <= 3 && close_len >= open_len && rest[close_len..].trim().is_empty() {
                blocks.push(Block::CodeBlock {
                    lang: code_lang.take(),
                    code: code_lines.join("\n"),
                });
                code_lines.clear();
                code_fence_len = None;
            } else {
                code_lines.push(line.to_string());
            }
            i += 1;
            continue;
        }

        let indent = line.len() - line.trim_start_matches(' ').len();
        let rest = &line[indent..];
        let fence_len = rest.bytes().take_while(|&b| b == b'`').count();
        if indent <= 3 && fence_len >= 3 && !rest[fence_len..].contains('`') {
            flush_paragraph(&mut blocks, &mut paragraph_lines);
            flush_quote(&mut blocks, &mut quote_lines);

            let lang = rest[fence_len..].trim();
            code_lang = if lang.is_empty() {
                None
            } else {
                Some(lang.to_string())
            };
            code_lines.clear();
            code_fence_len = Some(fence_len);
            i += 1;
            continue;
        }

        if line.trim().is_empty() {
            flush_paragraph(&mut blocks, &mut paragraph_lines);
            flush_quote(&mut blocks, &mut quote_lines);
            i += 1;
            continue;
        }

        if let Some(heading) = parse_heading(line) {
            flush_paragraph(&mut blocks, &mut paragraph_lines);
            flush_quote(&mut blocks, &mut quote_lines);
            blocks.push(heading);
            i += 1;
            continue;
        }

        if is_horizontal_rule(line) {
            flush_paragraph(&mut blocks, &mut paragraph_lines);
            flush_quote(&mut blocks, &mut quote_lines);
            blocks.push(Block::HorizontalRule);
            i += 1;
            continue;
        }

        if parse_list_marker(line).is_some_and(|m| m.indent <= 3) {
            flush_paragraph(&mut blocks, &mut paragraph_lines);
            flush_quote(&mut blocks, &mut quote_lines);
            blocks.push(consume_list(&lines, &mut i));
            i += 1;
            continue;
        }

        if let Some(text) = blockquote_line(line) {
            flush_paragraph(&mut blocks, &mut paragraph_lines);
            quote_lines.push(text.to_string());
            i += 1;
            continue;
        }
        flush_quote(&mut blocks, &mut quote_lines);
        paragraph_lines.push(line.to_string());
        i += 1;
    }

    if code_fence_len.is_some() {
        blocks.push(Block::CodeBlock {
            lang: code_lang,
            code: code_lines.join("\n"),
        });
    } else {
        flush_paragraph(&mut blocks, &mut paragraph_lines);
        flush_quote(&mut blocks, &mut quote_lines);
    }

    blocks
}

fn parse_heading(line: &str) -> Option<Block> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent > 3 {
        return None;
    }
    let trimmed = line[indent..].trim_end();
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
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent > 3 {
        return false;
    }
    let rest = line[indent..].trim();
    let mut chars = rest.chars().filter(|c| !c.is_whitespace());
    let Some(marker) = chars.next() else {
        return false;
    };
    if !matches!(marker, '-' | '*' | '_') {
        return false;
    }
    let mut count = 1usize;
    for ch in chars {
        if ch != marker {
            return false;
        }
        count += 1;
    }
    count >= 3
}

struct ListMarker<'a> {
    indent: usize,
    ordered: bool,
    content: &'a str,
}

fn parse_list_marker(line: &str) -> Option<ListMarker<'_>> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    let rest = &line[indent..];

    for prefix in ["- ", "-\t", "* ", "*\t", "+ ", "+\t"] {
        if let Some(content) = rest.strip_prefix(prefix) {
            return Some(ListMarker {
                indent,
                ordered: false,
                content: content.trim(),
            });
        }
    }

    let digit_len = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digit_len > 0 {
        let after_digits = &rest[digit_len..];
        if let Some(content) = after_digits
            .strip_prefix(". ")
            .or_else(|| after_digits.strip_prefix(".\t"))
        {
            return Some(ListMarker {
                indent,
                ordered: true,
                content: content.trim(),
            });
        }
    }

    None
}

fn consume_list(lines: &[&str], i: &mut usize) -> Block {
    let first = parse_list_marker(lines[*i]).expect("list must start with a marker");
    let base_indent = first.indent;
    let ordered = first.ordered;
    let mut items = Vec::new();

    while *i < lines.len() {
        let line = lines[*i];
        if line.trim().is_empty() {
            break;
        }
        let Some(marker) = parse_list_marker(line) else {
            break;
        };
        if marker.indent != base_indent || marker.ordered != ordered {
            break;
        }

        let item_text = marker.content;
        *i += 1;

        let mut child_lines = Vec::new();
        while *i < lines.len() {
            let next = lines[*i];
            if next.trim().is_empty() {
                break;
            }
            let next_indent = next.len() - next.trim_start_matches(' ').len();
            if next_indent > base_indent {
                child_lines.push(next);
                *i += 1;
            } else {
                break;
            }
        }

        let children = if child_lines.is_empty() {
            Vec::new()
        } else {
            let min_indent = child_lines
                .iter()
                .map(|l| l.len() - l.trim_start_matches(' ').len())
                .min()
                .unwrap_or(0);
            let dedented: String = child_lines
                .iter()
                .map(|l| &l[min_indent..])
                .collect::<Vec<_>>()
                .join("\n");
            parse(&dedented)
        };

        items.push(ListItem {
            inlines: parse_inlines(item_text),
            children,
        });
    }

    Block::List { ordered, items }
}

fn blockquote_line(line: &str) -> Option<&str> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent > 3 {
        return None;
    }
    let rest = line[indent..].strip_prefix('>')?;
    Some(rest.strip_prefix(' ').unwrap_or(rest))
}

fn flush_paragraph(blocks: &mut Vec<Block>, lines: &mut Vec<String>) {
    if !lines.is_empty() {
        let text = lines.join("\n");
        blocks.push(Block::Paragraph(parse_inlines(&text)));
        lines.clear();
    }
}

fn flush_quote(blocks: &mut Vec<Block>, lines: &mut Vec<String>) {
    if !lines.is_empty() {
        blocks.push(Block::Blockquote(parse(&lines.join("\n"))));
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
                Block::List {
                    ordered: false,
                    items: vec![
                        ListItem {
                            inlines: vec![Inline::Text("one".to_string())],
                            children: vec![],
                        },
                        ListItem {
                            inlines: vec![Inline::Bold(vec![Inline::Text("two".to_string())])],
                            children: vec![],
                        },
                    ],
                },
                Block::Blockquote(vec![Block::Paragraph(vec![Inline::Text("quote".to_string())])]),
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
