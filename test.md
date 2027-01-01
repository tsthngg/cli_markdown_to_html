# This is an H1

## This is an H2

### This is an H3

#### This is an H4

##### This is an H5

###### This is an H6

This is a Heading 1 (Setext)
============================

This is a Heading 2 (Setext)
----------------------------

# This is an H1 with **bold**, *italic*, and `inline code`

---

## Paragraphs and Line Breaks

This is a normal paragraph. It contains multiple sentences on the same line.

This is a paragraph
split across two lines (soft break).

This line ends with a backslash for a hard break\
and this text should start on a new line (`<br>`).

This line ends with two trailing spaces for a hard break  
and this text should start on a new line (`<br>`).

---

## Inline Formatting

This is **bold text** and this is also __bold text__.

This is *italic text* and this is also _italic text_.

This is ***bold and italic text*** and this is **bold with *nested italic* inside**.

This is ~~strikethrough text~~ (GFM extension).

This is `inline code` inside a sentence.

This is ``code with a single `backtick` inside``.

This is a [normal link](https://example.com) and a [link with title](https://example.com "Example Website").

This is an autolink: <https://example.com>.

This is an image: ![This is an image alt text](https://via.placeholder.com/150 "Sample Image").

This is a link wrapping an image: [![Badge alt](https://via.placeholder.com/80x20)](https://example.com).

---

## Escaping and HTML Entities

Escaped markdown characters: \*not italic\*, \*\*not bold\*\*, \`not code\`, \# not a heading, [not a link], \\ backslash.

Raw HTML / special characters to test escaping: 5 < 10 & 10 > 5, "double quotes", 'single quotes'.

<script>alert("This should be escaped, not executed")</script>

---

## Horizontal Rules

Below are three ways to write a horizontal rule:

---

***

___

---

## Blockquotes

> This is a single-line blockquote.

> This is a multi-line blockquote.
> It continues on the second line with **bold** and *italic*.

> This is an outer blockquote.
>
> > This is a nested blockquote (level 2).
> >
> > > This is a deeply nested blockquote (level 3).

> ### This is an H3 inside a blockquote
>
> - First list item inside blockquote
> - Second list item with `code`

---

## Lists

### Unordered List

- Unordered item 1 (using hyphen)
- Unordered item 2 with **bold** text
  - Nested item 2.1
  - Nested item 2.2
    - Nested item 2.2.1
- Unordered item 3

* Unordered item using asterisk
+ Unordered item using plus

### Ordered List

1. Ordered item 1
2. Ordered item 2
   1. Nested ordered item 2.1
   2. Nested ordered item 2.2
3. Ordered item 3

### Mixed Nested List

1. First ordered item
   - Bullet sub-item A
   - Bullet sub-item B with [a link](https://example.com)
2. Second ordered item

### Task List (GFM extension)

- [x] Completed task item
- [ ] Incomplete task item
- [x] Task item with `inline code`

---

## Code Blocks

Fenced code block without language:

```
plain text line 1
plain text line 2
```

Fenced code block with language (`rust`):

```rust
fn main() {
    let x = 5;
    if x < 10 && x > 0 {
        println!("Hello, Rust! <div>escaped?</div>");
    }
}
```

Indented code block (4 spaces):

    let a = 1;
    let b = 2;
    println!("{}", a + b);

---

## Tables (GFM extension)

| Left Aligned | Center Aligned | Right Aligned |
| :--- | :---: | ---: |
| Row 1, Col 1 | **Bold** | 100 |
| Row 2, Col 1 | `code` | 2,000 |
| Row 3, Col 1 | [Link](https://example.com) | 30 |

---

## Mixed Edge Case

This final paragraph mixes **bold**, *italic*, `code`, ~~strikethrough~~, a [link with *italic* label](https://example.com), and symbols like `a < b & c > d` in one block.