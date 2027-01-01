# Markdown to HTML CLI
A lightweight command-line tool that converts Markdown into clean, HTML-escaped output, written in Rust using `clap`.

## 📖 Overview
This is a minimal Markdown-to-HTML converter built from scratch with no external Markdown parsing libraries. It parses Markdown into an AST and renders safe HTML either as a snippet or a full HTML5 document. It was created to get acquainted with Rust, CLI argument parsing with `clap`, recursive parsing, and unit testing.

## ✨ Features
- **Block elements:** Headings (`#`–`######`), paragraphs, fenced code blocks (with optional language class), horizontal rules, nested blockquotes, and nested ordered/unordered lists
- **Inline elements:** Bold, italic, nested emphasis (`*`, `**`, `***`, `_`, `__`, `___`), inline code (single and multi-backtick), links with optional titles, images, and backslash escaping
- **Safe HTML output:** Escapes `&`, `<`, `>`, `"`, and `'` across text, code blocks, and attributes
- **Flexible I/O:** Reads from a file or `stdin`, writes to a file or `stdout`
- **Full-page mode:** Wraps the converted HTML body in a complete HTML5 document with a custom `<title>`

## 🚀 Getting Started
### Prerequisites
- [Rust & Cargo](https://www.rust-lang.org/tools/install)

### Installation

```bash
git clone https://github.com/tsthngg/cli_markdown_to_html
cd cli_markdown_to_html
```

### Usage
- Build
```bash
cargo build --release
```

- Run (basic file to file)
```bash
cargo run -- input.md -o output.html
```

- Run (full HTML page with custom title)
```bash
cargo run -- input.md -o output.html --full-page --title "My Document"
```

- Run (pipe from `stdin` to `stdout` in PowerShell)
```powershell
Get-Content input.md -Raw | cargo run --quiet -- --full-page --title "Piped Note"
```

- Run (compiled binary)
```bash
./target/release/cli_markdown_to_html input.md -o output.html --full-page
```

- Test
```bash
cargo test
```

|Option / Argument|Description|Default|
| :---:|:---:|:---:|
|`[INPUT]`|Path to input Markdown file (reads from `stdin` if omitted)|`stdin`|
|`-o`, `--output <OUTPUT>`|Path to output HTML file (prints to `stdout` if omitted)|`stdout`|
|`--full-page`|Wrap output in a full `<!DOCTYPE html>` document|`false`|
|`--title <TITLE>`|HTML `<title>` used when `--full-page` is enabled|`Document`|
|`-h`, `--help`|Show help information|—|

### How It Works
- **CLI (`src/main.rs`)** — uses `clap` (`#[derive(Parser)]`) to parse command-line arguments, reads input from a file or `stdin`, passes `Options` to the library crate, and handles errors cleanly via `stderr` and `ExitCode`.
- **Library (`src/lib.rs`)** — exposes `Options` and `convert()`, connecting the parser and renderer while optionally wrapping the output in a full HTML page.
- **Parser (`src/parser.rs`)** — converts raw Markdown text into `Block` and `Inline` AST enums, supporting recursive nesting for emphasis, links, blockquotes, and lists.
- **Renderer (`src/renderer.rs`)** — walks the AST to generate HTML strings and escapes special characters with `escape_html()` to prevent broken markup or XSS.

## 🤝 Contributing
Contributions are welcome! Feel free to open an issue or submit a pull request.

## 📄 License
Distributed under the MIT License. See [LICENSE](https://github.com/tsthngg/cli_markdown_to_html/blob/main/LICENSE) for more information.
