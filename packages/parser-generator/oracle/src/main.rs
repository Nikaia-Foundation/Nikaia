//! `oracle check FILE.rs` - for each `grammar! { }` of FILE, `=== N`, then
//! `error: message` where reading or checking it fails.
//!
//! `oracle show FILE.rs` - for each `grammar! { }` of FILE, the grammar as the
//! reader read it, written back.

#![allow(clippy::all)]

use proc_macro2::TokenStream;
use winnow_grammar_model::Backend;
use winnow_grammar_model::BuiltIn;
use winnow_grammar_model::parse_grammar;

include!(concat!(env!("OUT_DIR"), "/backend.rs"));

/// The text of each `grammar! { ... }` of a Rust file: the tokens inside the
/// macro's braces.
fn blocks(text: &str) -> Vec<TokenStream> {
    let ts: TokenStream = text.parse().expect("the file is Rust");
    let mut out = Vec::new();
    collect(ts, &mut out);
    out
}

fn collect(ts: TokenStream, out: &mut Vec<TokenStream>) {
    use proc_macro2::TokenTree;
    let tokens: Vec<TokenTree> = ts.into_iter().collect();
    let mut i = 0;
    while i < tokens.len() {
        if let TokenTree::Ident(id) = &tokens[i] {
            if id == "grammar" && i + 2 < tokens.len() {
                if let (TokenTree::Punct(p), TokenTree::Group(g)) = (&tokens[i + 1], &tokens[i + 2]) {
                    if p.as_char() == '!' {
                        out.push(g.stream());
                        i += 3;
                        continue;
                    }
                }
            }
        }
        if let TokenTree::Group(g) = &tokens[i] {
            collect(g.stream(), out);
        }
        i += 1;
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: oracle check|show FILE.rs");
        std::process::exit(2);
    }
    let text = std::fs::read_to_string(&args[2]).unwrap();
    for (i, block) in blocks(&text).into_iter().enumerate() {
        println!("=== {i}");
        match args[1].as_str() {
            "check" => {
                if let Err(e) = parse_grammar::<WinnowBackend>(block) {
                    println!("error: {e}");
                }
            }
            _ => match syn::parse2::<winnow_grammar_model::parser::GrammarDefinition>(block) {
                Ok(g) => {
                    use quote::ToTokens;
                    println!("{}", g.to_token_stream());
                }
                Err(e) => println!("error: {e}"),
            },
        }
    }
}
