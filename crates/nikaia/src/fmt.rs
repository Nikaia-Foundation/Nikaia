//! `nikaia fmt` ([ADR-337](../../../docs/specification/adr/adr-337.md),
//! Part III 13.2). The printer is Nikaia (`tools/fmt.nika`); this is the
//! adapter: it scans the file for its comments (D2), hands the printer their
//! places in characters, and guards what comes back (D3).

#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow, bail};
use orchestrator::cache::Layout;

use crate::parser::parse_unrefined;
use nikaia_compiler::parser_grammar::pg_comments;

/// The places of a source's comments, in order.
fn scanned(source: &str) -> Result<Vec<crate::ast::Span>> {
    pg_comments(source).map_err(|thrown| anyhow!("{thrown}"))
}

/// The file in the one style, or why it cannot be formatted.
///
/// **The guard** (D2, D3): the result is parsed again, and it has to be the
/// same tree, with its places set aside, and the same comments, in the same
/// order. The same tree lowers to the same Rust, so a formatter error is
/// refused here rather than written. It is the tree as it is written: what
/// the package and the library add to it follows from it.
pub fn format(source: &str) -> Result<String> {
    let parsed = parse_unrefined(source)?;
    let comments = scanned(source)?;
    let mut starts = Vec::with_capacity(comments.len());
    let mut ends = Vec::with_capacity(comments.len());
    for span in &comments {
        starts.push(characters_before(source, span.start as usize));
        ends.push(characters_before(source, span.end as usize));
    }
    let formatted = nikaia_compiler::fmt::fmt_source(source, starts, ends)
        .map_err(|refusal| anyhow::anyhow!("{refusal}"))?;
    let again = match parse_unrefined(&formatted) {
        Ok(again) => again,
        Err(error) => bail!("the formatted file does not parse: {error}"),
    };
    if comments_of(source, &comments) != comments_of(&formatted, &scanned(&formatted)?) {
        bail!("formatting would move or lose a comment");
    }
    let before = placeless(&format!("{:?}", parsed.program));
    if before != placeless(&format!("{:?}", again.program)) {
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

/// A tree's printed form (`{:?}`, on one line: the indented `{:#?}` cost
/// three quarters of formatting a file), with every place in the text taken
/// out: a span's two ends, a node's offset, and a node's id, which counts the
/// parser's attempts rather than anything written, and a name's number,
/// renumbered by first appearance ([`renumbered_symbols`]). A place is a
/// field `start`, `end` or `at` whose value is a bare number; its digits are
/// dropped and the field's name stays.
fn placeless(tree: &str) -> String {
    let mut idless = String::with_capacity(tree.len());
    let mut rest = tree;
    while let Some(at) = rest.find(|c: char| c.is_ascii_digit()) {
        let before = &rest[..at];
        let digits = rest[at..]
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len() - at);
        let after = &rest[at + digits..];
        let place = before.ends_with("NodeId(")
            || ([
                "{ start: ",
                ", start: ",
                "{ end: ",
                ", end: ",
                "{ at: ",
                ", at: ",
            ]
            .iter()
            .any(|field| before.ends_with(field))
                && (after.starts_with(',') || after.starts_with(" }")));
        idless.push_str(before);
        if !place {
            idless.push_str(&rest[at..at + digits]);
        }
        rest = after;
    }
    idless.push_str(rest);
    renumbered_symbols(&idless)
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

/// The compiler's side of `nikaia fmt` (`fmt_run` in `fmt.nika`, which
/// finds, checks and writes the files): the parse and the guard of
/// [`format`], and the package a directory is in.
pub struct Host;

impl nikaia_compiler::fmt::FmtHost for Host {
    fn formatted(&self, source: &str) -> Result<String, Box<dyn std::error::Error>> {
        format(source).map_err(|refusal| std::format!("{refusal:#}").into())
    }

    fn package_root(&self, start: &Path) -> Option<PathBuf> {
        let layout = Layout::resolve(&start.join("nikaia.toml"));
        layout.in_project.then_some(layout.root)
    }

    fn left_out(&self, dir: &Path) -> Vec<String> {
        let rows = crate::manifest::directories_of(dir);
        nikaia_compiler::directories::directories_without_code(&rows, dir)
    }
}

/// What `fmt_run` threw, as the error it was before the move; a failed
/// print is the `io::IoError` it threw (ADR-392).
pub fn thrown(thrown: nikaia_compiler::__NikaiaThrows_FmtRefusal__io_IoError) -> anyhow::Error {
    use nikaia_compiler::__NikaiaThrows_FmtRefusal__io_IoError as Thrown;
    match thrown {
        Thrown::FmtRefusal(thrown) => refusal(thrown),
        Thrown::io_IoError(thrown) => anyhow::anyhow!("{}", thrown.split().0),
    }
}

/// What `fmt_run` or `fmt_sources_under` refused: a refusal stays a refusal,
/// a file that could not be read or written the failure with its cause.
pub fn refusal(
    thrown: nikaia_std::error::Thrown<nikaia_compiler::fmt::FmtRefusal>,
) -> anyhow::Error {
    use nikaia_compiler::fmt::FmtRefusal;
    match thrown.split().0 {
        FmtRefusal::Refused(why) => crate::refused!("{why}"),
        FmtRefusal::Failed(doing, why) => anyhow::anyhow!(why).context(doing),
    }
}
