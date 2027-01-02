//! Which parameters a body **keeps**
//! (ADR-views-v5 D2), the first of
//! that record's five steps.
//!
//! The column alone: inferred, recorded, and read by nothing. Every call site
//! in the repository still writes its own `&`, and the point of landing this
//! half on its own is that the answer can be diffed against the corpus before
//! one of them changes.
//!
//! **Half of these tests are about the claim being withheld**, because the
//! polarity is the whole design. `keeps` is a restriction, so doubt adds it —
//! the opposite of `sync`, which is a promise and is taken away on doubt. An
//! analysis that answered *keeps* everywhere would be safe and useless, and
//! nothing in the column itself says which of the two it is; only a test that a
//! read stays a read does.

use crate::common;
use nikaia::testing::parser::parse_to_ast;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
use std::process::Command;

/// What the ledger says one function keeps, after the inference.
fn keeps(source: &str, name: &str) -> Vec<String> {
    let parsed = parse_to_ast(source).expect("the source parses");
    let ledger = nikaia::contracts::infer(&parsed);
    ledger.functions[name].keeps.clone()
}

/// **A parameter that is only looked at is lent**, which is the answer the
/// whole record exists for: `page(entries)` rather than `page(&entries)`.
#[test]
fn a_parameter_that_is_only_read_is_not_kept() {
    assert!(
        keeps(
            "fn width(text: String) -> i64 { return text.len() as i64 }",
            "width"
        )
        .is_empty()
    );

    // A field read is a read of the field and not of the parameter — **where
    // the field copies**. An `i64` handed back takes nothing away, and owning
    // the parameter for it would take the value from a caller that still wants
    // it. A field that *moves* is the test at the bottom of this file.
    assert!(
        keeps(
            "struct Row { total: i64 }\n\
         fn of(row: Row) -> i64 { return row.total }",
            "of"
        )
        .is_empty()
    );
}

/// **Handed back by value, it is lent**, whatever its type: the result is a
/// view of the argument (ADR-views-v5 D12, #1498; for text ADR-text-representation-v2 D5, D12;
/// #678).
#[test]
fn a_parameter_returned_by_value_is_lent() {
    assert!(
        keeps(
            "fn label(text: Vec[i64]) -> Vec[i64] { return text }",
            "label"
        )
        .is_empty()
    );
    assert!(keeps("fn label(text: String) -> String { return text }", "label").is_empty());
}

/// **And handed back as a view, it is not.** `-> &str` points into the
/// argument rather than moving it, which is what `returns = "borrows(…)"`
/// already records; `-> String` is the one that takes it away.
#[test]
fn a_parameter_returned_as_a_view_is_not_kept() {
    let source = "fn same(text: ref String) -> ref String { return text }";
    assert!(keeps(source, "same").is_empty());

    let parsed = parse_to_ast(source).expect("the source parses");
    let ledger = nikaia::contracts::infer(&parsed);
    assert_eq!(
        ledger.functions["same"].borrows,
        ["text"],
        "the view is recorded where views are recorded"
    );
}

/// **Put into a struct, it is kept.** Where that struct then goes is not this
/// expression's question — it outlives the call either way.
#[test]
fn a_parameter_put_into_a_struct_is_kept() {
    assert_eq!(
        keeps(
            "struct Row { ids: Vec[i64] }\n\
             fn wrap(ids: Vec[i64]) -> Row { return Row { ids: ids } }",
            "wrap"
        ),
        ["ids"]
    );

    // `Row { ids }` is the field and the name in one, and the name may be a
    // parameter — the shorthand must not be a hole in the walk.
    assert_eq!(
        keeps(
            "struct Row { ids: Vec[i64] }\n\
             fn wrap(ids: Vec[i64]) -> Row { return Row { ids } }",
            "wrap"
        ),
        ["ids"]
    );

    // **A text parameter only moved into a field is not kept**
    // ([ADR-views-v5](../../../../docs/specification/adr/adr-views-v5.md) D9, #945): the
    // tiers lend it, the field views the caller's argument, and `returns`
    // records where the result points.
    assert!(
        keeps(
            "struct Row { name: String }\n\
             fn wrap(name: String) -> Row { return Row { name } }",
            "wrap"
        )
        .is_empty()
    );
}

/// **Assigned into a place, it is kept**, whatever the place is.
#[test]
fn a_parameter_assigned_into_a_place_is_kept() {
    assert_eq!(
        keeps(
            "struct Stats { min: String }\n\
             impl Stats {\n\
             \x20   fn add(ref mut self, temp: String) { self.min = temp }\n\
             }",
            "Stats::add"
        ),
        ["temp"]
    );
}

/// **And it travels up the call graph**, which is what makes the column an
/// answer about a *program* rather than about one body: `shout` keeps `text`
/// only because `label` does. A parameter handed back is lent (ADR-views-v5
/// D12), so it is `store` that keeps here.
#[test]
fn keeping_travels_up_the_call_graph() {
    let source = "struct Row { ids: Vec[i64] }\n\
                  fn label(text: Vec[i64]) -> Row { return Row { ids: text } }\n\
                  fn shout(text: Vec[i64]) -> Row { return label(text) }\n\
                  fn width(text: String) -> i64 { return text.len() as i64 }\n\
                  fn measure(text: String) -> i64 { return width(text) }";

    assert_eq!(keeps(source, "shout"), ["text"]);
    // And a callee that only reads leaves its caller lending, which is the half
    // that says the walk is not simply answering yes.
    assert!(keeps(source, "measure").is_empty());
}

/// **Two functions that pass a parameter neither stores keep neither.**
///
/// The least fixpoint, in the one shape that tells it from a greatest one.
/// `sync` starts from *everything is sync* and takes the claim away, so mutual
/// recursion keeps it; this starts from *nothing is kept* and adds, so mutual
/// recursion keeps nothing. Both are right, and they are right for opposite
/// reasons.
#[test]
fn mutual_recursion_that_only_reads_keeps_nothing() {
    let source = "fn ping(text: String) -> i64 {\n\
                  \x20   if text.len() == 0 { return 0 }\n\
                  \x20   return pong(text)\n\
                  }\n\
                  fn pong(text: String) -> i64 { return ping(text) }";

    assert!(
        keeps(source, "ping").is_empty(),
        "{:?}",
        keeps(source, "ping")
    );
    assert!(keeps(source, "pong").is_empty());
}

/// **A task keeps what it names** ([ADR-312](../../../docs/specification/adr/adr-312.md)
/// D1): its body may outlive the statement, so it takes what it names by value.
#[test]
fn a_parameter_a_task_names_is_kept() {
    assert_eq!(
        keeps(
            "fn start(text: String, n: i64) -> i64 throws {\n\
             \x20   let h = async(detached) fn { println(f\"{text}\") }\n\
             \x20   return n + 1\n\
             }",
            "start"
        ),
        ["text"],
        "the one the task names, and not the one beside it"
    );

    // **And `return n` does not keep `n`**: a number is copied wherever it
    // goes, so the column never asks `keep` for one (v11, #1213).
    assert_eq!(
        keeps(
            "fn start(text: String, n: i64) -> i64 throws {\n\
             \x20   let h = async(detached) fn { println(f\"{text}\") }\n\
             \x20   return n\n\
             }",
            "start"
        ),
        ["text"]
    );
}

/// **A callee nothing describes keeps.** D2's fail-closed case, and the reason
/// the polarity is written down: the wrong answer this way costs a caller an
/// owned argument, which is where every caller already is, and the wrong answer
/// the other way is a `&T` parameter whose body moves the value — `rustc`'s
/// error about a file nobody wrote.
#[test]
fn a_call_nothing_describes_keeps_what_it_is_given() {
    assert_eq!(
        keeps(
            "struct Sink { n: i64 }\n\
             fn hand(text: String, sink: Sink) { sink.swallow(text) }",
            "hand"
        ),
        ["sink", "text"],
        "a method no ledger has an entry for is not one to assume about — and \
         that goes for the receiver as much as for the argument"
    );
}

/// **A receiver a method takes by value is moved out of**, so a parameter
/// standing there is kept.
///
/// And which entry the call goes to is the type checker's answer
/// ([ADR-288](../../../docs/specification/adr/adr-288.md)), so where **any**
/// method call in a body went to an entry no ledger has, the candidate list is
/// not the whole list and may not be believed. `crates/nikaia/tests/it/lambdas.rs`
/// is where that was met: its `Account::access` is a Rust stand-in taking
/// `self`, and the two `::access` entries `std` carries both take `&self`.
#[test]
fn a_receiver_is_kept_where_the_method_might_consume_it() {
    // Every method here resolves, and every one of them reads its receiver.
    assert!(
        keeps(
            "fn width(text: String) -> i64 { return text.len() as i64 }",
            "width"
        )
        .is_empty()
    );

    // One unresolvable call in the body, and every receiver in it is kept —
    // including the one whose own method resolves perfectly well.
    assert_eq!(
        keeps(
            "struct Sink { n: i64 }\n\
             fn hand(text: String, sink: Sink) -> i64 {\n\
             \x20   sink.swallow()\n\
             \x20   return text.len() as i64\n\
             }",
            "hand"
        ),
        ["sink", "text"]
    );
}

/// **`std` says which of its own keep**, and the answer is six entries out of
/// ninety-four.
///
/// That ratio is the column's whole value. An absent `keeps` on a *present*
/// entry means *keeps nothing* — `std.contracts`' own convention for `sync`,
/// said once more — so a caller that hands a name to `str::len` may lend it. A
/// file that recorded nothing and made every caller assume the worst would be
/// safe and would leave the language exactly where it is.
#[test]
fn std_says_which_of_its_own_functions_keep() {
    let source = "struct Row { n: i64 }\n\
                  fn collect(rows: Vec[Row], row: Row) -> Vec[Row] {\n\
                  \x20   let mut all = rows\n\
                  \x20   all.push(row)\n\
                  \x20   return all\n\
                  }\n\
                  fn sized(rows: Vec[Row]) -> i64 { return rows.len() as i64 }";

    assert_eq!(keeps(source, "collect"), ["row", "rows"]);
    assert!(
        keeps(source, "sized").is_empty(),
        "reading a length is reading"
    );
}

// ---------------------------------------------------------------------------
// A grammar's entry ([ADR-186](../../../docs/specification/adr/adr-186.md))
// ---------------------------------------------------------------------------

/// The parse [ADR-186](../../../docs/specification/adr/adr-186.md) was written
/// about, and the caller whose columns it took away.
const STOCK: &str = "grammar Stock {\n\
                     \x20   rule FIELD -> ref String = s:until(\";\" | frame_end) -> { s }\n\
                     \x20   rule COUNT -> i64 = n:dec[i64](digit+) -> { n }\n\
                     \x20   @frame(boundary: \"\\n\")\n\
                     \x20   rule ENTRY -> Entry =\n\
                     \x20       category:FIELD \";\" => count:COUNT frame_end\n\
                     \x20       -> { Entry { category, count } }\n\
                     \x20   entry rule file -> Vec[Entry] = entries:ENTRY* -> { entries }\n\
                     }\n\
                     \n\
                     pub struct Entry { pub category: ref String, pub count: i64 }\n\
                     \n\
                     pub fn read(data: ref String) -> Vec[Entry] throws {\n\
                     \x20   return Stock::file(data)\n\
                     }\n";

/// **A parse keeps the text it hands back views into**, which is the answer
/// `keeps` never had for an entry
/// ([ADR-186](../../../docs/specification/adr/adr-186.md) D1).
#[test]
fn a_parse_keeps_the_text_its_record_views() {
    assert_eq!(keeps(STOCK, "Stock::file"), ["input"]);
}

/// **And the caller gets its column back.** This is
/// [ADR-186](../../../docs/specification/adr/adr-186.md) §1's own reproduction
/// read forwards: `read`'s body is one `Stock::file(data)`,
/// and before the entry answered, an absent `keeps` on a present entry read as
/// *keeps nothing* — so the one caller of the parse was told it could lend text
/// the parse holds views into.
#[test]
fn a_caller_of_a_parse_keeps_what_it_hands_over() {
    assert_eq!(keeps(STOCK, "read"), ["data"]);
}

/// **A parse that hands back a number keeps nothing.** The empty column means
/// *asked and no* now, where before it meant *nobody derived it*, and the two
/// were written the same way.
#[test]
fn a_parse_that_views_nothing_keeps_nothing() {
    let source = "grammar Calc {\n\
                  \x20   rule NUM -> i64 = n:dec[i64](digit+) -> { n }\n\
                  \x20   entry rule expr -> i64 = n:NUM -> { n }\n\
                  }\n";
    assert!(keeps(source, "Calc::expr").is_empty());
}

/// **A result this walk did not read a declaration for keeps the text**, which
/// is this file's polarity and not the tether's: a type it cannot see into is
/// one it cannot rule a view out of, and the cost of being wrong that way is a
/// caller that hands the text over where it could have lent it.
#[test]
fn a_parse_whose_record_this_walk_cannot_see_keeps_the_text() {
    let source = "grammar Wire {\n\
                  \x20   rule NUM -> i64 = n:dec[i64](digit+) -> { n }\n\
                  \x20   entry rule frame -> Vec[Packet] = n:NUM -> { [] }\n\
                  }\n";
    assert_eq!(keeps(source, "Wire::frame"), ["input"]);
}

/// The column survives the round trip, which `--locked` needs: it compares
/// bytes, so a column that rendered differently than it parsed would fail a
/// build that changed nothing.
#[test]
fn the_column_renders_and_parses_back() {
    let parsed = parse_to_ast(
        "struct Row { ids: Vec[i64] }\n\
         fn wrap(ids: Vec[i64]) -> Row { return Row { ids: ids } }",
    )
    .expect("the source parses");
    let ledger = nikaia::contracts::infer(&parsed);
    let rendered = nikaia_compiler::ledger_text::ledger_text(&ledger);
    assert!(rendered.contains("keeps = [\"ids\"]"), "{rendered}");

    let read = nikaia_compiler::ledger::read(&rendered).expect("its own output parses");
    assert_eq!(read.functions["wrap"].keeps, ["ids"]);
    assert_eq!(nikaia_compiler::ledger_text::ledger_text(&read), rendered);

    // And a function that keeps nothing writes no line, so no existing ledger
    // grows a column of falses.
    let plain = parse_to_ast("fn width(text: String) -> i64 { return text.len() as i64 }")
        .expect("the source parses");
    assert!(
        !nikaia_compiler::ledger_text::ledger_text(&nikaia::contracts::infer(&plain))
            .contains("keeps")
    );
}

// --- A field handed out of a lent parameter ---

/// **`return answer.text` keeps `answer`**
/// (ADR-views-v5 D1,
/// issue #156).
///
/// It did not, and four lines were enough to see it: the parameter stayed
/// **lent**, the declaration was written `&Answer`, and the body took a piece
/// out of a loan — *cannot move out of `answer.text` which is behind a shared
/// reference*, about a file nobody wrote ([Part III
/// C.1](../../../docs/specification/30-nikaia-tooling.md)).
///
/// `hand_over` read a bare name, so `return answer` kept and `return
/// answer.text` did not.
#[test]
fn a_field_that_moves_keeps_the_parameter_it_came_out_of() {
    // A field handed back as the one way out is a view of a lent struct
    // (#1239, #1341); beside another way out it moves, and keeps the struct.
    let source = "struct Answer { words: Vec[String] }\n\
                  fn say(answer: Answer, none: bool) -> Vec[String] {\n\
                  if none { return [] }\n\
                  return answer.words }";
    assert_eq!(keeps(source, "say"), ["answer"]);
}

/// **And `self` is not this rule's**, deliberately: a `ref self` is a word the
/// author wrote, so what a method does with its subject may not silently turn it
/// into `fn(self)`. That shape is `NK1131`, which names `.clone()` and
/// `fn …(self)` as the two ways out — and this test is what would notice the
/// widening reaching it.
#[test]
fn a_field_of_a_borrowed_subject_does_not_keep_it() {
    let source = "struct Answer { text: String }\n\
                  impl Answer {\n\
                  \x20   fn say(ref self) -> String { return self.text }\n\
                  }";
    assert!(
        keeps(source, "Answer::say").is_empty(),
        "{:?}",
        keeps(source, "Answer::say")
    );
}

/// **A field of a parameter whose type this file does not declare keeps**, which
/// is the polarity the whole column has: `keeps_its` reads an unknown callee as
/// one that keeps, and an unknown field is the same question one level in. The
/// cost of guessing the other way is `rustc` about a file nobody wrote; the cost
/// of guessing this way is one value the caller has to `.clone()`.
#[test]
fn a_field_of_a_type_this_file_does_not_declare_keeps() {
    let source = "fn first(m: Mapped) -> String { return m.text }";
    assert_eq!(keeps(source, "first"), ["m"]);
}

/// **Every way a value leaves is a return** ([ADR-text-representation-v2](../../../docs/specification/adr/adr-text-representation-v2.md)
/// D4): the body's last expression, an `if`'s or a `match`'s arm, and a name
/// a `let` bound to the parameter. Each of these was read as lent, and each
/// came out as `rustc`'s *mismatched types* about a file nobody wrote.
#[test]
fn a_parameter_that_leaves_by_any_way_out_is_kept() {
    assert_eq!(
        keeps(
            "struct Row { ids: Vec[i64] }\n\
             fn same(name: Vec[i64]) -> Row { Row { ids: name } }",
            "same"
        ),
        ["name"]
    );
    assert_eq!(
        keeps(
            "fn or(c: bool, name: String) -> String { if c { name } else { f\"x\" } }",
            "or"
        ),
        ["name"]
    );
    // `n` is the scrutinee, and what the column says of a number does not
    // matter: a copy is never lent (`keeps::lends` asks `moves` first).
    assert!(
        keeps(
            "fn pick(n: i64, name: String) -> String {\n\
             let s = match n { 0 => f\"zero\" else => name }\n\
             return s\n\
         }",
            "pick"
        )
        .contains(&"name".to_text())
    );
}

/// **And a `let` that only reads still keeps nothing**: the second name has to
/// leave for the first to be kept.
#[test]
fn a_parameter_bound_again_and_only_read_is_not_kept() {
    assert!(
        keeps(
            "fn width(name: String) -> i64 { let s = name\n return s.len() as i64 }",
            "width"
        )
        .is_empty()
    );
}

/// **A receiver the author lent is not kept** (issue #173, found in
/// the ledger `tools/template.nika` lowers to). A `match` on it, a method that
/// changes it and a call of itself are what a `ref mut self` is written for;
/// each was recorded `keeps = ["self"]`, and a reader of the contract saw the
/// subject of a borrowing method taken.
#[test]
fn a_receiver_written_ref_is_not_kept() {
    let source = "enum Position { Text, Url }\n\
                  struct Scan { tail: Vec[scalar], at: i64 }\n\
                  impl Position {\n\
                  \x20   fn escapable(ref self) -> bool {\n\
                  \x20       return match self { Position::Text => true\n Position::Url => false }\n\
                  \x20   }\n\
                  }\n\
                  impl Scan {\n\
                  \x20   fn step(ref mut self) { self.at += 1 }\n\
                  \x20   fn walk(ref mut self, n: i64) {\n\
                  \x20       if n > 0 {\n self.step()\n self.walk(n - 1)\n }\n\
                  \x20   }\n\
                  }";
    for name in ["Position::escapable", "Scan::step", "Scan::walk"] {
        assert!(
            keeps(source, name).is_empty(),
            "{name}: {:?}",
            keeps(source, name)
        );
    }
}

/// **An argument the author lent is not kept by a `match` over it**: it is a
/// reference in the Rust whatever the column says, so the over-approximation
/// the `match` arm makes for an owned parameter buys nothing here.
#[test]
fn a_lent_argument_a_match_takes_apart_is_not_kept() {
    let source = "enum Position { Text, Url }\n\
                  fn escapable(p: ref Position) -> bool {\n\
                  \x20   return match p { Position::Text => true\n Position::Url => false }\n\
                  }";
    assert!(
        keeps(source, "escapable").is_empty(),
        "{:?}",
        keeps(source, "escapable")
    );
}

/// **A receiver taken by value that copies is not moved out of**:
/// `c.to_ascii_lowercase()` leaves the caller its `char`. Recorded as kept, it
/// said `Scan::feed(ref mut self, c: scalar)` took the character.
#[test]
fn a_copied_receiver_a_method_takes_by_value_is_not_kept() {
    let source = "fn lower(c: scalar) -> bool { return c.to_ascii_lowercase() == 'a' }";
    assert!(
        keeps(source, "lower").is_empty(),
        "{:?}",
        keeps(source, "lower")
    );
}

/// **A method call reaches methods only**: `text.lines()` is `str::lines`,
/// never `io::lines()`, which takes no `self`. Counted as a candidate, the free
/// function read as a method taking its receiver whole, and every
/// `text.lines()` over a lent parameter kept it (found at 0.0.258, moving the
/// ledger's reader to Nikaia).
#[test]
fn a_method_name_a_free_function_shares_does_not_keep_the_receiver() {
    let source = "pub fn count(text: ref String) -> i64 {\n\
                  \x20   let mut n = 0\n\
                  \x20   for line in text.lines() {\n n += line.len()\n }\n\
                  \x20   return n\n\
                  }";
    assert!(
        keeps(source, "count").is_empty(),
        "{:?}",
        keeps(source, "count")
    );
}

/// **A parameter written `mut` is changed in place and not kept**
/// (ADR-views-v5 D3): it is a `&mut`
/// by the author's word, and `entries.push(…)` is what it is written for.
#[test]
fn a_parameter_written_mut_is_not_kept_for_being_changed() {
    let source = "fn take(entry: ref String, mut entries: Vec[String]) {\n\
                  \x20   entries.push(entry.clone())\n\
                  }";
    assert!(
        keeps(source, "take").is_empty(),
        "{:?}",
        keeps(source, "take")
    );
}

/// **A method of the program that keeps an argument keeps it for its caller
/// too.** Its `keeps` column is what the fixpoint is still filling, so asked
/// directly it said *keeps nothing* - and a parameter handed to it was lent,
/// the declaration `&Option<Fallback>` handed where the method stores an
/// `Option<Fallback>` (found moving `sharing`'s walk into Nikaia, #125).
#[test]
fn a_parameter_handed_to_a_method_of_the_program_that_keeps_it_is_kept() {
    let source = "\
struct Log { lines: Vec[String] }
impl Log {
    fn add(ref mut self, line: String) {
        self.lines.push(line)
    }
}
fn note(mut log: Log, line: String) {
    log.add(line)
}
fn main() {
    let mut log = Log { lines: [] }
    note(log, \"a\")
}
";
    assert_eq!(keeps(source, "Log::add"), vec!["line".to_text()]);
    assert_eq!(keeps(source, "note"), vec!["line".to_text()]);
}

/// **A trait's method lends what it takes by value** (ADR-277 D17, #1498): a
/// plain data parameter is lowered as the impl lowers it, a `&`, so a caller's
/// by-value parameter handed on to it stays lent too.
#[test]
fn a_parameter_handed_to_a_trait_method_by_value_is_lent() {
    let source = "struct Flow { pub n: i64 }\n\
         trait Host { fn go(ref self, f: Flow, g: ref Flow) -> i64 sync }\n\
         fn pass[H: Host](host: ref H, f: Flow, g: Flow) -> i64 sync { return host.go(f, g) }";
    assert!(keeps(source, "Host::go").is_empty());
    assert!(keeps(source, "pass").is_empty());
}

/// What `nikaia lower` says about a program, and what it prints once lowered,
/// compiled and run: `Err` with the refusal where it is refused.
fn lowered_and_run(purpose: &str, source: &str) -> Result<String, String> {
    let dir = common::scratch_dir(&format!("keeps-{purpose}"));
    std::fs::write(dir.join("program.nika"), source).expect("write the source");
    let lowered = Command::new(env!("CARGO_BIN_EXE_nikaia"))
        .current_dir(&dir)
        .args(["lower", "program.nika", "--output", "program.rs"])
        .output()
        .expect("the nikaia binary runs");
    if !lowered.status.success() {
        std::fs::remove_dir_all(&dir).ok();
        return Err(String::from_utf8_lossy(&lowered.stderr).to_text());
    }
    let binary = dir.join("program");
    let compiled = common::compile(
        &dir.join("program.rs"),
        &["--crate-type", "bin", "-o", &binary.to_string_lossy()],
    );
    assert!(
        compiled.status.success(),
        "{purpose} did not compile in rustc:\n{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let out = Command::new(&binary).output().expect("run it");
    assert!(out.status.success(), "{purpose} failed");
    std::fs::remove_dir_all(&dir).ok();
    Ok(String::from_utf8_lossy(&out.stdout).to_text())
}

/// Issue #697's probe: `shout` hands `v` to `tag`, whose result points into it,
/// and only reads the result through a local.
const A_VIEW_ONLY_READ: &str = "struct Tag {\n    label: ref String,\n}\n\n\
fn tag(s: ref String) -> Tag {\n    return Tag { label: s }\n}\n\n\
fn shout(v: String) throws {\n    let a = tag(v)\n    println(a.label)\n}\n\n\
fn main() throws {\n    let x = f\"x{1}\"\n    shout(x)\n    println(x)\n}\n";

/// **A call whose result points into an argument keeps it only where the
/// result leaves** (#697, ADR-views-v5 D2): a `Tag` bound to a local that is only
/// read dies with the call, so `shout` lends `v` and `main` uses `x` again.
#[test]
fn a_result_that_views_a_parameter_and_is_only_read_does_not_keep_it() {
    assert!(keeps(A_VIEW_ONLY_READ, "shout").is_empty());
    assert_eq!(
        lowered_and_run("view-only-read", A_VIEW_ONLY_READ).expect("it lowers"),
        "x1\nx1\n"
    );
}

/// The same with `tag` taking `String`, which it lends (#678): the struct's
/// field is plain `String` too, and the tiers make the `Tag` a view.
#[test]
fn a_result_of_a_lent_string_parameter_only_read_does_not_keep_it() {
    let source = A_VIEW_ONLY_READ
        .replace("label: ref String", "label: String")
        .replace("tag(s: ref String)", "tag(s: String)");
    assert!(keeps(&source, "shout").is_empty());
    assert_eq!(
        lowered_and_run("lent-view-only-read", &source).expect("it lowers"),
        "x1\nx1\n"
    );
}

/// **A result that leaves lends a text parameter for as long as where it
/// goes** (#3681, ADR-text-representation-v2 D2): returned, put into a struct
/// or a list, renamed and returned, or pushed into a container the function
/// changes, the view of `v` points into the caller's text, so `v` is lent,
/// not kept. Read through a field and copied, nothing is kept either.
#[test]
fn a_result_that_views_a_parameter_keeps_it_where_it_leaves() {
    let source = "struct Tag { label: ref String }\n\
                  struct Box { items: Vec[Tag] }\n\
                  fn tag(s: ref String) -> Tag { return Tag { label: s } }\n\
                  fn returned(v: String) -> Tag { let a = tag(v)\n return a }\n\
                  fn returned_at_once(v: String) -> Tag { return tag(v) }\n\
                  fn renamed(v: String) -> Tag { let a = tag(v)\n let b = a\n return b }\n\
                  fn wrapped(v: String) -> Box { let a = tag(v)\n return Box { items: [a] } }\n\
                  fn pushed(v: String, mut b: Box) { let a = tag(v)\n b.items.push(a) }\n\
                  fn pushed_at_once(v: String, mut b: Box) { b.items.push(tag(v)) }\n\
                  fn copied(v: String) -> String { let a = tag(v)\n return a.label.clone() }";
    for name in [
        "returned",
        "returned_at_once",
        "renamed",
        "wrapped",
        "pushed",
        "pushed_at_once",
    ] {
        assert!(keeps(source, name).is_empty(), "{name}");
    }
    assert!(keeps(source, "copied").is_empty());
}

/// **Handed back, the view goes with the result**: `shout` lends `v` and its
/// `Tag` points into the caller's text, written `ref String` or `String` alike
/// (#3681, ADR-text-representation-v2 D2).
#[test]
fn a_result_that_views_a_parameter_handed_back() {
    let source = A_VIEW_ONLY_READ
        .replace(
            "fn shout(v: String) throws {",
            "fn shout(v: ref String) -> Tag {",
        )
        .replace("    println(a.label)\n}", "    return a\n}")
        .replace(
            "    shout(x)\n",
            "    let t = shout(x)\n    println(t.label)\n",
        );
    assert_eq!(
        lowered_and_run("view-handed-back", &source).expect("it lowers"),
        "x1\nx1\n"
    );
    let owned = source.replace("fn shout(v: ref String)", "fn shout(v: String)");
    assert!(keeps(&owned, "shout").is_empty());
    assert_eq!(
        lowered_and_run("view-handed-back-owned", &owned).expect("it lowers"),
        "x1\nx1\n"
    );
}

/// **A method is reached by its receiver's type and its name** (#791): another
/// type's method of the same name, with fewer parameters or one that stores
/// its argument, does not change what a call on this type keeps.
#[test]
fn a_method_of_another_type_with_the_same_name_is_not_asked() {
    let source = "
struct Reader { at: i64 }
impl Reader {
    fn quoted(ref mut self, step: fn(i64) -> i64 sync) -> i64 {
        self.at = step(self.at)
        return self.at
    }
}
struct Lexer { at: i64 }
impl Lexer {
    fn quoted(ref mut self) -> i64 { return self.at }
}
struct Holder { steps: Vec[fn(i64) -> i64 sync] }
impl Holder {
    fn quoted(ref mut self, step: fn(i64) -> i64 sync) { self.steps.push(step) }
}
fn read(reader: ref mut Reader, step: fn(i64) -> i64 sync) -> i64 {
    return reader.quoted(step)
}
";
    assert!(!keeps(source, "read").contains(&"step".to_text()));
}
