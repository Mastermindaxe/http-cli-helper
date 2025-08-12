use std::{fs::File, io::Read, path::PathBuf};

use clap::{Parser, command};
use reqwest::blocking::Client;
use type_sitter::{Node, Tree};

use crate::http_nodes::Section;

mod http_nodes {
    use type_sitter::generate_nodes;

    generate_nodes!("../tree-sitter-http/src/node-types.json");
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// The file path (relative, absolute)
    #[arg(short, long)]
    file: PathBuf,

    /// The line in the file of the http request you wish to execute
    #[arg(short, long)]
    line: usize,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let file = File::open(args.file)?;

    let request = parse_http_request(file, args.line)?;
    let client = Client::new();

    let response = client.execute(request)?;

    dbg!(response);

    Ok(())
}

fn parse_http_request(
    mut file: File,
    line: usize,
) -> Result<reqwest::blocking::Request, Box<dyn std::error::Error>> {
    let mut parser = type_sitter::Parser::new(&tree_sitter_http::LANGUAGE_HTTP.into())?;

    let mut source_code = String::new();
    file.read_to_string(&mut source_code)?;

    let tree: Tree<http_nodes::Document<'static>> = parser.parse(source_code, None).unwrap();

    let root_node = tree.root_node().unwrap();

    let sections: Vec<Section> = root_node
        .sections(&mut tree.walk())
        .map(|n| n.unwrap())
        .filter(|n| n.start_position().row < line && n.end_position().row > line)
        .collect();
    let section = sections[0];

    dbg!(&section);

    Ok(reqwest::blocking::Request::new(
        reqwest::Method::GET,
        "https://www.example.com".try_into()?,
    ))
}
