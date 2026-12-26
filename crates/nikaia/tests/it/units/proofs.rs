//! What `src/proofs.rs` does, asked from outside it.

use nikaia::proofs::*;
use nikaia_compiler::logic::prover_arena::TermArena;
use nikaia_compiler::proofs_answers as answers;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
use std::path::Path;

/// Two questions only the search answers (ADR-prover-graph-v1 D6,
/// #4428): Fourier-Motzkin and the fast paths decide neither, so both are
/// searched and recorded. Twelve numbers, each 1 or -1, never sum to 1:
/// proved. A number that leaves 3 by 7 and 5 by 11 can stay at most 1000
/// (38 does): refuted, by a model only an integer search finds.
fn ask_two() {
    let mut a = TermArena::empty();
    let (one, minus, zero) = (a.int(1), a.int(-1), a.int(0));
    let mut facts = vec![];
    let mut sum = zero;
    for k in 0..PARITY {
        let x = a.var(&format!("x{k}"));
        let (up, down) = (a.equal(x, one), a.equal(x, minus));
        facts.push(a.or(vec![up, down]));
        sum = a.add(sum, x);
    }
    let goal = a.unequal(sum, one);
    assert_eq!(ask(&a, &facts, goal), Asked::Proved);
    let x = a.var("x");
    let mut rests = vec![];
    for (m, r) in REMAINDERS {
        let (q, mk, rk) = (a.quot(x, m), a.int(m), a.int(r));
        let back = a.mul(mk, q);
        let left = a.sub(x, rk);
        rests.push(a.equal(back, left));
    }
    let limit = a.int(1000);
    let beyond = a.gt(x, limit);
    let Asked::Refuted(model) = ask(&a, &rests, beyond) else {
        panic!("38 leaves 3 by 7 and 5 by 11");
    };
    let x = *model.values.get("x").expect("the model names x");
    assert!(
        x <= 1000 && REMAINDERS.iter().all(|&(m, r)| x.rem_euclid(m) == r),
        "a model that holds: {model:?}"
    );
}

const REMAINDERS: [(i64, i64); 2] = [(7, 3), (11, 5)];
const PARITY: i64 = 12;

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("nikaia-proofs-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a scratch directory");
    dir
}

/// **D21**: what is missing is searched and recorded; **D4**: a second
/// build with the file searches nothing.
#[test]
fn a_recorded_answer_is_read_and_not_searched_again() {
    let ((), first) = with_book(Book::default(), ask_two);
    assert_eq!((first.searched, first.len()), (2, 2));
    let dir = scratch("read");
    first.write(&dir).expect("written");
    let ((), second) = with_book(Book::read(&dir), ask_two);
    assert_eq!(second.searched, 0);
    assert_eq!(
        answers::proofs_book_render(&second),
        answers::proofs_book_render(&first)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// **D20**: an entry that does not check counts as missing - searched
/// again and written right - and an entry nothing asked is gone.
#[test]
fn a_wrong_entry_is_searched_again_and_an_unasked_one_dropped() {
    let ((), first) = with_book(Book::default(), ask_two);
    let dir = scratch("wrong");
    first.write(&dir).expect("written");
    let text = std::fs::read_to_string(dir.join(FILE)).expect("the file");
    assert!(
        text.contains(" refuted ") && text.contains(" proved "),
        "a refuted and a proved entry: {text}"
    );
    let broken = text
        .lines()
        .map(|line| match line.split_once(' ') {
            Some((key, answer)) if answer.starts_with("refuted ") => {
                format!("{key} refuted v0=39\n")
            }
            Some((key, answer)) if answer.starts_with("proved ") => {
                format!("{key} proved R(h9)\n")
            }
            _ => format!("{line}\n"),
        })
        .collect::<String>()
        + &format!("{} proved R(h0)\n", "0".repeat(40));
    std::fs::write(dir.join(FILE), broken).expect("rewritten");
    let ((), again) = with_book(Book::read(&dir), ask_two);
    assert_eq!(again.searched, 2);
    assert_eq!(
        answers::proofs_book_render(&again),
        answers::proofs_book_render(&first)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// **ADR-prover-loops-v1 D4**: a loop's place is its line and column, read back to
/// the same byte; one past its line's end is nothing.
#[test]
fn a_loop_place_reads_back_to_its_byte() {
    let source = "fn f() {\n    while x {\n    }\n}\n";
    let at = source.find("while").expect("the loop");
    assert_eq!(answers::proofs_place_of(at as i64, source), "2:5");
    assert_eq!(answers::proofs_byte_of("2:5", source), Some(at as i64));
    assert_eq!(answers::proofs_byte_of("2:40", source), None);
    assert_eq!(answers::proofs_byte_of("9:1", source), None);
}

/// Outside a build nothing is recorded, and the answer is the same.
#[test]
fn without_a_book_a_question_is_searched() {
    ask_two();
}

/// **D22**: a searched question keeps where it was asked - the file, and
/// the function with its line where the asker said it.
#[test]
fn a_searched_question_keeps_its_place() {
    let root = Path::new("/p");
    let source = "// one\nfn f() {}\n";
    let ((), book) = with_book(Book::default(), || {
        in_file(&root.join("src/a.nika"), source, || {
            in_function("f", source.find("fn").expect("the fn") as i64, ask_two)
        })
    });
    let shown: Vec<String> = book
        .searched_at
        .iter()
        .map(|p| nikaia::proofs::shown(p, root))
        .collect();
    assert_eq!(shown, ["src/a.nika:2, in `f`"]);
    let ((), book) = with_book(Book::default(), ask_two);
    let shown: Vec<String> = book
        .searched_at
        .iter()
        .map(|p| nikaia::proofs::shown(p, root))
        .collect();
    assert_eq!(shown, ["a place the compiler did not name"]);
}
