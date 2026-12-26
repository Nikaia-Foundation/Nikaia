//! What `src/diagnostics/mod.rs` does, asked from outside it.

use nikaia::ast::Span;
use nikaia::diagnostics::*;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};

fn an_error(message: &str, span: std::ops::Range<usize>) -> Diagnostic {
    let span = Span::from(span);
    Diagnostic {
        level: "error".to_text(),
        message: message.to_text(),
        location: Some(Location {
            line: 1,
            column: 1,
            span,
            unit: 0,
        }),
        generated_line: None,
        notes: Vec::new(),
        internal: None,
        label: None,
        about_the_program: false,
    }
}

fn boundary(word: &str, described: bool) -> Boundary {
    Boundary {
        word: word.to_text(),
        described,
        moved: Vec::new(),
    }
}

/// **The boundary the line calls is the one named**, as a package's ledger
/// or a crate's description, and the backend's words are kept.
#[test]
fn the_line_names_its_boundary() {
    let source = "let n = util::count()\nlet m = fremd::drei()\n";
    let boundaries = [boundary("util", false), boundary("fremd", true)];

    let mut on_util = an_error("`i64` is not a future", 8..21);
    assert!(a_stale_boundary(&mut on_util, source, &boundaries));
    assert_eq!(
        on_util.message,
        "The ledger of `util` doesn't match its sources."
    );
    assert!(on_util.notes[0].contains("is not a future"), "{on_util:#?}");

    let mut on_fremd = an_error(
        "the `?` operator can only be applied to values that implement `Try`",
        30..43,
    );
    assert!(a_stale_boundary(&mut on_fremd, source, &boundaries));
    assert_eq!(
        on_fremd.message,
        "The description of `fremd` doesn't match the crate."
    );
}

/// **Off the line, a boundary whose sources moved is named first**, and
/// what moved is said; else the only one the file calls. Written in
/// Nikaia since 0.0.358 (`tools/boundaries.nika`).
#[test]
fn off_the_line_the_moved_or_the_only_boundary() {
    let source = "let n = util::count()\nlet m = fremd::drei()\nlet k = n + m\n";
    let mut moved = boundary("fremd", true);
    moved.moved = vec!["src/lib.rs".to_text()];
    let boundaries = [boundary("util", false), moved];
    let mut off = an_error("cannot add `{integer}` to `Result<i64, String>`", 44..49);
    assert!(a_stale_boundary(&mut off, source, &boundaries));
    assert_eq!(
        off.message,
        "The description of `fremd` doesn't match the crate."
    );
    assert!(
        off.notes
            .iter()
            .any(|note| note == "`fremd`'s src/lib.rs changed since it was described."),
        "{off:#?}"
    );

    let only = [boundary("util", false)];
    let mut alone = an_error("`i64` is not a future", 44..49);
    assert!(a_stale_boundary(
        &mut alone,
        "let n = util::count()\nlet k = n\n",
        &only
    ));
    assert_eq!(
        alone.message,
        "The ledger of `util` doesn't match its sources."
    );
}

/// **Silence where the shape is not a boundary's, or no boundary is
/// called**: that is this compiler's own defect, said as the backend said
/// it.
#[test]
fn nothing_else_is_renamed() {
    let boundaries = [boundary("fremd", true)];
    let mut other = an_error("mismatched types", 0..5);
    assert!(!a_stale_boundary(&mut other, "fremd::x()", &boundaries));
    let mut unnamed = an_error("`i64` is not a future", 0..5);
    assert!(!a_stale_boundary(&mut unnamed, "let n = 1", &boundaries));
    assert_eq!(unnamed.message, "`i64` is not a future");
}
