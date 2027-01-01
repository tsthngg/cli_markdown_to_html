use std::path::PathBuf;
use std::path::Path;
use std::fs;
use std::io::{self, Read};
use clap::Parser;
use std::error::Error;
use std::process::ExitCode;

//Define a CLI command
#[derive(Parser)]
struct Cli {
    input: Option<PathBuf>,
    
    #[arg(short, long)]
    output: Option<PathBuf>,

    #[arg(long)]
    full_page: bool,

    #[arg(long, default_value = "Document")] 
    title: String,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let markdown = read_input(cli.input.as_deref())?;
    let options = cli_markdown_to_html::Options {
        full_page: cli.full_page,
        title: cli.title,
    };
    let html = cli_markdown_to_html::convert(&markdown, &options);

    write_output(cli.output.as_deref(), &html)?;
    Ok(())
}

fn read_input(path: Option<&Path>) -> io::Result<String> {
    match path {
        Some(p) => fs::read_to_string(p),
        None => {
            let mut buffer = String::new();
            io::stdin().read_to_string(&mut buffer)?;
            Ok(buffer)
        }
    }
}

fn write_output(path: Option<&Path>, content: &str) -> io::Result<()> {
    match path {
        Some(p) => fs::write(p, content),
        None => {
            print!("{content}");
            Ok(())
        }
    }
}