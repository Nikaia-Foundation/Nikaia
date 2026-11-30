//! `nikaia fmt` ([ADR-337](../../../docs/specification/adr/adr-337.md),
//! Part III 13.2). The printer is Nikaia (`tools/fmt.nika`); this is the
//! adapter: it parses the file for its comments (D2), hands the printer their
//! places in characters, and guards what comes back (D3).

#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use orchestrator::cache::Layout;
use winnow_grammar::{InternerContext, Symbol};

use crate::parser::parse_to_ast;
use crate::project::EXTENSION;
use crate::refuse;

/// The file in the one style, or why it cannot be formatted.
///
/// **The guard** (D2, D3): the result is parsed again, and it has to be the
/// same tree, with its places set aside, and the same comments, in the same
/// order. The same tree lowers to the same Rust, so a formatter error is
/// refused here rather than written.
pub fn format(source: &str) -> Result<String> {
    let parsed = parse_to_ast(source)?;
    let mut starts = Vec::with_capacity(parsed.comments.len());
    let mut ends = Vec::with_capacity(parsed.comments.len());
    for span in &parsed.comments {
        starts.push(characters_before(source, span.start as usize));
        ends.push(characters_before(source, span.end as usize));
    }
    let formatted = nikaia_std::compiler::fmt::fmt_source(source, starts, ends)
        .map_err(|refusal| anyhow::anyhow!("{refusal}"))?;
    let again = match parse_to_ast(&formatted) {
        Ok(again) => again,
        Err(error) => bail!("the formatted file does not parse: {error}"),
    };
    if comments_of(source, &parsed.comments) != comments_of(&formatted, &again.comments) {
        bail!("formatting would move or lose a comment");
    }
    let before = placeless(&format!("{:#?}", parsed.program), &parsed.interner);
    if before != placeless(&format!("{:#?}", again.program), &again.interner) {
        bail!("formatting would change what the file means");
    }
    Ok(formatted)
}

/// How many characters stand before this byte.
fn characters_before(source: &str, byte: usize) -> i64 {
    source[..byte].chars().count() as i64
}

fn comments_of<'a>(source: &'a str, spans: &[crate::ast::Span]) -> Vec<&'a str> {
    spans
        .iter()
        .map(|span| &source[span.start as usize..span.end as usize])
        .collect()
}

/// A tree's printed form, one field a line (`{:#?}`), with every place in
/// the text taken out: a span's two ends, a node's offset, and a node's id,
/// which counts the parser's attempts rather than anything written. A name
/// is written as its text, not its number: the number counts the order the
/// parser first met each name, attempts it gave up included, so two
/// `async f()` on one line and on two lines number `println` apart.
fn placeless(tree: &str, names: &InternerContext) -> String {
    let mut idless = String::with_capacity(tree.len());
    let mut rest = tree;
    while let Some(at) = rest.find("NodeId(") {
        idless.push_str(&rest[..at + "NodeId(".len()]);
        rest = rest[at + "NodeId(".len()..].trim_start_matches(|c: char| c.is_ascii_digit());
    }
    idless.push_str(rest);
    let mut named = String::with_capacity(idless.len());
    let mut rest = idless.as_str();
    while let Some(at) = rest.find("Symbol(") {
        named.push_str(&rest[..at + "Symbol(".len()]);
        rest = &rest[at + "Symbol(".len()..];
        let inner = rest.trim_start();
        let digits = inner.len() - inner.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let close = inner[digits..].trim_start_matches(',').trim_start();
        match (inner[..digits].parse::<u32>(), close.strip_prefix(')')) {
            (Ok(raw), Some(after)) if raw > 0 => {
                named.push_str(&format!(
                    "{:?})",
                    names.resolve(Symbol::from_index(raw - 1))
                ));
                rest = after;
            }
            _ => {}
        }
    }
    named.push_str(rest);
    let idless = named;
    let idless = renumbered_symbols(&idless);
    idless
        .lines()
        .filter(|line| {
            let field = line.trim_start();
            let place = ["start: ", "end: ", "at: "]
                .iter()
                .find_map(|name| field.strip_prefix(name));
            !place.is_some_and(|rest| {
                let digits = rest.trim_end_matches(',');
                !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
            })
        })
        .collect::<Vec<_>>()
        .join("\n")
        .into()
}

/// A tree with its `Symbol(n)` numbered by first appearance. A symbol's
/// number is the order the parser interned its name in, and a parse that
/// tries a form and backs out interns names the text never reaches, so the
/// same names in the same places can carry other numbers (`async f(); async
/// f(); 1` on one line against the same on three). Two symbols stay equal
/// exactly where their names are.
fn renumbered_symbols(tree: &str) -> String {
    const OPEN: &str = "Symbol(";
    let mut seen: Vec<&str> = Vec::new();
    let mut out = String::with_capacity(tree.len());
    let mut rest = tree;
    while let Some(at) = rest.find(OPEN) {
        let after = &rest[at + OPEN.len()..];
        let trimmed = after.trim_start();
        let digits = trimmed.len()
            - trimmed
                .trim_start_matches(|c: char| c.is_ascii_digit())
                .len();
        out.push_str(&rest[..at + OPEN.len()]);
        if digits == 0 {
            rest = after;
            continue;
        }
        let number = &trimmed[..digits];
        let index = seen.iter().position(|n| *n == number).unwrap_or_else(|| {
            seen.push(number);
            seen.len() - 1
        });
        out.push_str(&after[..after.len() - trimmed.len()]);
        out.push_str(&index.to_string());
        rest = &trimmed[digits..];
    }
    out.push_str(rest);
    out
}

/// `nikaia fmt [FILE...] [--check]` (D5): the exit code.
///
/// No file named means every `.nika` file of the package `start` stands in:
/// the one whose `nikaia.toml` is found walking up, its directories read
/// down to the next package's own `nikaia.toml`, without `target/` and the
/// hidden ones. A directory named is read the same way. Without `--check` a
/// file that changes is rewritten and named; with it nothing is written and
/// each file that would change is named. Either way a file the guard refuses
/// is named with its reason and left as it is, and the code is 1 when a file
/// was refused or, under `--check`, would change.
pub fn run(start: &Path, named: &[PathBuf], check: bool) -> Result<i32> {
    let mut files = Vec::new();
    if named.is_empty() {
        let layout = Layout::resolve(&start.join("nikaia.toml"));
        if !layout.in_project {
            refuse!(
                "There's no `nikaia.toml` in {} or any folder above it.\n\
                 `nikaia fmt` alone formats a package. To format single files, \
                 name them: `nikaia fmt main.nika`.",
                start.display()
            );
        }
        sources_under(&layout.root, &mut files)?;
    } else {
        for path in named {
            match path.is_dir() {
                true => sources_under(path, &mut files)?,
                false => files.push(path.clone()),
            }
        }
    }

    let mut code = 0;
    for file in &files {
        let source = std::fs::read_to_string(file)
            .with_context(|| format!("cannot read {}", file.display()))?;
        let formatted = match format(&source) {
            Ok(formatted) => formatted,
            Err(refusal) => {
                eprintln!("{}: not formatted: {refusal:#}", file.display());
                code = 1;
                continue;
            }
        };
        if formatted == source {
            continue;
        }
        if check {
            println!("{}", file.display());
            code = 1;
        } else {
            std::fs::write(file, &formatted)
                .with_context(|| format!("cannot write {}", file.display()))?;
            println!("formatted {}", file.display());
        }
    }
    Ok(code)
}

/// Every `.nika` file under `dir`, in name order: not in `target/`, a hidden
/// directory, or a directory with a `nikaia.toml` of its own (another package).
pub(crate) fn sources_under(dir: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .with_context(|| format!("cannot read {}", dir.display()))?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .collect();
    entries.sort();
    for path in entries {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_dir() {
            if name == "target" || name.starts_with('.') || path.join("nikaia.toml").is_file() {
                continue;
            }
            sources_under(&path, files)?;
        } else if path.extension().is_some_and(|e| e == EXTENSION) {
            files.push(path);
        }
    }
    Ok(())
}
