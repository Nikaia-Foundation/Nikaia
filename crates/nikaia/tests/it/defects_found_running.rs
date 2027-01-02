//! **Programs that reached `rustc` as a file nobody wrote, or were refused
//! though correct**, each found by running something and kept as the program
//! that found it. What those programs compute is
//! `tests/language/src/compiler/defects_found_running.nika`; here is what the checker
//! refuses beside them, what the lowering writes, and the programs that read
//! files, run at both settings of `user-pool`.
use crate::common;
use nikaia::testing::check::CodeOps;
#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};

use std::process::Command;

use nikaia::testing::contracts::STD;
use nikaia::testing::emit::{Build, emit_program};
use nikaia::testing::parser::parse_to_ast;

fn findings(source: &str) -> Vec<nikaia::testing::check::Finding> {
    let parsed = parse_to_ast(source).expect("the source parses");
    let own = nikaia::contracts::infer(&parsed);
    let library = nikaia_compiler::ledger::read(STD).expect("std's ledger");
    nikaia::testing::check::check(&parsed, &own, &library)
        .findings
        .into_iter()
        .filter(|f| f.severity == nikaia::testing::check::Severity::Error)
        .collect()
}

/// Checks a program has no error, compiles and runs it in a scratch directory once `prepare` has put there what
/// the program reads, and compares what it prints.
fn runs_in(purpose: &str, source: &str, expected: &str, prepare: fn(&std::path::Path)) {
    let found = findings(source);
    assert!(found.is_empty(), "{purpose}: {found:#?}");
    {
        let how = Build::default();
        let parsed = parse_to_ast(source).expect("the source parses");
        let rust = emit_program(&parsed, how).expect("it lowers").rust;
        let dir = common::scratch_dir(&format!("found-running-{purpose}"));
        let path = dir.join("program.rs");
        std::fs::write(&path, &rust).expect("write the Rust");
        let binary = dir.join("program");
        let compiled = common::compile(
            &path,
            &["--crate-type", "bin", "-o", &binary.to_string_lossy()],
        );
        assert!(
            compiled.status.success(),
            "{purpose} did not compile at {how:?}:\n{}\n--- emitted ---\n{rust}",
            String::from_utf8_lossy(&compiled.stderr)
        );
        prepare(&dir);
        let out = Command::new(&binary)
            .current_dir(&dir)
            .output()
            .expect("run it");
        assert!(out.status.success(), "{purpose} failed at {how:?}");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            expected,
            "{purpose} at {how:?}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }
}

/// **issue #166: a `sync` function calls a parameter whose type says `sync`.** The
/// caller is held to the word (`NK2206`), so the call keeps the promise (run in
/// `tests/language/src/compiler/defects_found_running.nika`). A parameter *without* the
/// word is still refused.
#[test]
fn a_sync_function_calls_a_sync_parameter() {
    let parsed = parse_to_ast(
        "pub fn apply(f: fn(i64) -> i64, x: i64) -> i64 sync {\n\
         \x20   return f(x)\n\
         }\n\
         \n\
         fn main() throws {\n\
         \x20   println(f\"{apply(fn(n) { n * 2 }, 21)}\")\n\
         }\n",
    )
    .expect("the source parses");
    let unsure = nikaia::testing::contracts::sync::check(
        &parsed,
        &nikaia::contracts::infer(&parsed),
        &nikaia_compiler::ledger::read(STD).expect("std's ledger"),
    );
    assert!(
        unsure.iter().any(|v| v.callee.contains('f')),
        "a parameter without `sync` is not taken at its word: {unsure:?}"
    );
}

/// **A function nothing declares, called by its bare name, is `NK1117`**, with
/// the near miss where there is one. It lowered as written and `rustc` said
/// *cannot find function*. A bare name has nowhere else to come from: a `use`
/// brings none in.
#[test]
fn a_bare_call_nothing_declares_is_refused() {
    let found = findings(
        "fn doubled(n: i64) -> i64 {\n\
         \x20   return n * 2\n\
         }\n\
         \n\
         fn main() throws {\n\
         \x20   frobnicate(1)\n\
         \x20   println(f\"{dobled(2)}\")\n\
         }\n",
    );
    let messages: Vec<(&str, &str, Option<&str>)> = found
        .iter()
        .map(|f| (f.code_str(), f.message.as_str(), f.help.as_deref()))
        .collect();
    assert!(
        messages.contains(&(
            "NK1117",
            "There's no function called `frobnicate`.",
            Some("Declare it with `fn frobnicate(…)`, or call it through the package that has it.")
        )),
        "{messages:#?}"
    );
    assert!(
        messages.contains(&(
            "NK1117",
            "There's no function called `dobled`.",
            Some("Did you mean `doubled`?")
        )),
        "{messages:#?}"
    );
}

/// **A `for` binding is a binding of its own** (0.0.245): `for (k, v) in seen`
/// after an outer `k` was written into the map as a key read the loop's `k` as
/// the one handed over, and refused a correct program with `NK2105`. Pushing
/// the outer one again after the loop is still refused.
#[test]
fn a_loop_binding_is_not_the_name_it_shadows() {
    let source = "fn main() throws {\n\
         \x20   let mut kept: Vec[String] = []\n\
         \x20   let k = f\"b\"\n\
         \x20   kept.push(k)\n\
         \x20   for (k, v) in [(f\"x\", 1)] {\n\
         \x20       println(f\"{k} {v}\")\n\
         \x20   }\n\
         \x20   kept.push(k)\n\
         }\n";
    let outer = source
        .rfind("kept.push(k)")
        .expect("the push after the loop");
    let handed: Vec<usize> = findings(source)
        .iter()
        .filter(|f| f.code == "NK2105")
        .map(|f| f.span.at())
        .collect();
    assert_eq!(
        handed,
        vec![outer],
        "the outer `k`, pushed again after the loop, was handed over, and the loop's is another"
    );
}

/// **A binding lent text is a view of it** (0.0.245): one put where text of
/// its own is kept (`rustc` said *expected `String`, found `&String`*) is
/// no longer refused with NK1106: the program checks and runs (#2478).
#[test]
fn text_a_loop_lends_is_kept_only_as_a_copy() {
    let found = findings(
        "struct Word { text: String }\n\
         \n\
         fn main() {\n\
         \x20   let names: Vec[String] = [f\"a\"]\n\
         \x20   let mut out: Vec[Word] = []\n\
         \x20   for s in names {\n\
         \x20       out.push(Word { text: s })\n\
         \x20   }\n\
         }\n",
    );
    assert!(found.is_empty(), "{found:#?}");
}

/// **A graph over a map of lists** (0.0.246), which found four at once: a set
/// asked about an untyped number took the language below's default integer
/// (`i32`); a list had no `contains`; `m[k]?.clone()` lent the map's view a
/// second time and copied the reference rather than the list; and `m[k] ?? []`
/// reached `rustc`, where it is `NK1185` with the copy to write.
#[test]
fn a_graph_over_a_map_of_lists() {
    let found = findings(
        "use std::collections\n\
         \n\
         fn main() throws {\n\
         \x20   let edges: collections::HashMap[i64, Vec[i64]] = collections::HashMap()\n\
         \x20   for m in edges[1] ?? [] {\n\
         \x20       println(f\"{m}\")\n\
         \x20   }\n\
         }\n",
    );
    assert!(
        found.iter().any(|f| f.code == "NK1185"
            && f.help
                .as_deref()
                .is_some_and(|h| h.contains("`edges[1]?.clone() ?? …`"))),
        "{found:#?}"
    );
    // A fallback that leaves is not one of its own: nothing to refuse.
    let leaves = findings(
        "use std::collections\n\
         \n\
         fn main() throws {\n\
         \x20   let edges: collections::HashMap[i64, Vec[i64]] = collections::HashMap()\n\
         \x20   let first = edges[1] ?? panic(\"no edges from 1\")\n\
         \x20   println(f\"{first.len()}\")\n\
         }\n",
    );
    assert!(leaves.iter().all(|f| f.code != "NK1185"), "{leaves:#?}");
}

/// **What the lowering repeats, it says once** (0.0.249): a `match` that only
/// answers `true` or `false` is a `matches!`, and `name: name` in a struct
/// literal is `name`. Both long forms are what `clippy` refuses in `std`, so a
/// `.nika` file there had to write around them - `tools/dsl.nika` asked a text
/// of the set instead of a range, and the HTTP/1.1 head wrote the shorthand.
#[test]
fn a_yes_or_no_match_and_a_field_named_as_its_value() {
    let source = "struct P { x: i64, y: i64 }\n\
                  \n\
                  fn letter(c: scalar) -> bool {\n\
                  \x20   return match c {\n\
                  \x20       'a'..='z' | 'A'..='Z' => true,\n\
                  \x20       else => false,\n\
                  \x20   }\n\
                  }\n\
                  \n\
                  fn not_small(n: i64) -> bool {\n\
                  \x20   return match n {\n\
                  \x20       0 | 1 | 2 => false,\n\
                  \x20       else => true,\n\
                  \x20   }\n\
                  }\n\
                  \n\
                  fn main() throws {\n\
                  \x20   let x = 3\n\
                  \x20   let y = 4\n\
                  \x20   let p = P { x: x, y }\n\
                  \x20   println(f\"{letter('q')} {letter('1')} {not_small(1)} {not_small(9)} {p.x + p.y}\")\n\
                  }\n";
    let rust = emit_program(&parse_to_ast(source).expect("it parses"), Build::default())
        .expect("it lowers")
        .rust;
    for written in [
        "matches!(c, 'a'..='z' | 'A'..='Z')",
        "!matches!(n, 0 | 1 | 2)",
        "P { x, y }",
    ] {
        assert!(rust.contains(written), "missing `{written}`:\n{rust}");
    }
}

/// **A `std` variant built from a literal**: `fs::Root::Dir("site")` passed the
/// check and reached `rustc` as `Dir("site")`, a `&str` where `fs.rs` declares
/// `Dir(String)`. The ledger named `fs::Root` without its cases, so the checker
/// had no payload for the literal to meet; it carries `variants` now, and a
/// positional one is built by its constructor as a declared enum's is. The
/// signatures say `ref fs::Root`, the name a caller writes, so a parameter of
/// that type is a root too - it was `NK1102` against `ref Root`.
#[test]
fn a_root_under_a_directory_built_from_a_literal() {
    runs_in(
        "root-dir-literal",
        "use std::fs\n\
         \n\
         fn load(root: ref fs::Root) -> String throws {\n\
         \x20   return fs::read_to_string(\"index.html\", root)\n\
         }\n\
         \n\
         fn main() throws {\n\
         \x20   let page = fs::map(\"index.html\", fs::Root::Dir(\"site\"))\n\
         \x20   let root = fs::Root::Dir(\"site\")\n\
         \x20   let again = load(root)\n\
         \x20   println(f\"{again.bytes.len()}\")\n\
         }\n",
        "6\n",
        |dir| {
            std::fs::create_dir_all(dir.join("site")).expect("the site directory");
            std::fs::write(dir.join("site/index.html"), "<p>hi\n").expect("the page");
        },
    );
}

/// **A `mut` parameter is typed like any other** (#125): the `&mut` is the
/// compiler's to write, and the check of the argument stopped there - a
/// `Box2` handed to a `mut xs: Vec[i64]` was accepted and `rustc` refused the
/// file. It is `NK1102`, as at any other position.
#[test]
fn an_argument_for_a_mut_parameter_is_its_type() {
    let found = findings(
        "struct Box2 { items: Vec[i64] }\n\
         fn add(mut xs: Vec[i64]) { xs.push(1) }\n\
         fn main() {\n\
         \x20   let mut b = Box2 { items: [] }\n\
         \x20   add(b)\n\
         }\n",
    );
    assert!(
        found
            .iter()
            .any(|f| f.code == "NK1102" && f.message.contains("`add` expects `xs`")),
        "{found:#?}"
    );
}

/// **A branch that ends in `continue` takes its takings with it** (#125), as
/// one that ends in `return` does (ADR-collections-v4 D40): `kept.push(name)` then
/// `continue` was refused with `NK2105` for the `println(name)` after the
/// `if`, which no path that pushed reaches. A name from outside the loop is
/// still refused, by the loop's own rule.
#[test]
fn a_branch_that_continues_takes_its_takings_with_it() {
    let outer = findings(
        "fn outer(names: ref Vec[String]) -> i64 {\n\
         \x20   let mut kept: Vec[String] = []\n\
         \x20   let first: String = f\"x\"\n\
         \x20   for one in names {\n\
         \x20       if one.bytes.len() > 3 {\n\
         \x20           kept.push(first)\n\
         \x20           continue\n\
         \x20       }\n\
         \x20   }\n\
         \x20   return kept.len()\n\
         }\n\
         fn main() { }\n",
    );
    assert!(outer.iter().any(|f| f.code == "NK2105"), "{outer:#?}");
}

/// **A view of what does not copy, kept where a value is wanted, is refused
/// here** rather than by `rustc` (found moving the compiler's `views` into
/// Nikaia, #125): `for p in found { out.push(p) }` lends each element, and
/// a `Vec[P]` keeps a `P` of its own. Text had this sentence already
/// (ADR-text-representation-v2 D19); every other type reached the language below.
#[test]
fn a_lent_element_kept_whole_is_refused() {
    let found = findings(
        "struct P {\n\
         \x20   n: i64,\n\
         \x20   s: String,\n\
         }\n\
         \n\
         fn pushed(found: ref Vec[P]) -> Vec[P] {\n\
         \x20   let mut out: Vec[P] = []\n\
         \x20   for p in found {\n\
         \x20       out.push(p)\n\
         \x20   }\n\
         \x20   return out\n\
         }\n\
         \n\
         fn main() { }\n",
    );
    assert!(
        found.iter().any(|f| f.code == "NK1102"
            && f.message
                .contains("`Vec::push` expects `value` to be a `P` of its own")
            && f.help
                .as_deref()
                .is_some_and(|help| help.contains(".clone()"))),
        "{found:#?}"
    );
}

/// **A fallback block that ends in a jump is a fallback that jumps** (#457,
/// found moving the prover's `Scope` into Nikaia, #436): `?? { s.insert(name)
/// return 0 }` hands `name` over only on the path that leaves. It was
/// `NK2105` for the read after it; a block that does not leave still is.
#[test]
fn a_fallback_block_that_returns_takes_its_takings_with_it() {
    let leaves = "use std::collections\n\
                  \n\
                  fn f(known: i64?, mut s: collections::BTreeSet[String]) -> i64 {\n\
                  \x20   let name: String = f\"xy\"\n\
                  \x20   let n = known ?? {\n\
                  \x20       s.insert(name)\n\
                  \x20       return 0\n\
                  \x20   }\n\
                  \x20   return n + name.bytes.len()\n\
                  }\n\
                  \n\
                  fn main() throws {\n\
                  \x20   let mut s: collections::BTreeSet[String] = collections::BTreeSet()\n\
                  \x20   println(f\"{f(3, s)} {f(null, s)} {s.len()}\")\n\
                  }\n";
    let stays = leaves.replace("        return 0\n", "        0\n");
    assert!(
        findings(&stays).iter().any(|f| f.code == "NK2105"),
        "a fallback that does not leave still hands `name` over"
    );
}

/// **A mapped file is text wherever its text is read** (#452, ADR-016 D5): a
/// cut's text, its `text()`, as a `ref String` a `let` declares, and handed to
/// a function that reads text - each the same as the file read whole. Before
/// the mapping was bytes, three of them passed the checker and failed in
/// `rustc`.
#[test]
fn a_mapped_file_is_read_as_text() {
    runs_in(
        "mapped-as-text",
        "use std::fs\n\
         \n\
         fn length(text: ref String) -> i64 {\n\
         \x20   return text.bytes.len()\n\
         }\n\
         \n\
         fn main() throws {\n\
         \x20   let data = fs::map(\"m.txt\", fs::Root::Anywhere)\n\
         \x20   let a = data[0..<\"Hamburg\".bytes.len()].text()\n\
         \x20   let b = data.text()\n\
         \x20   let c: ref String = data.text()\n\
         \x20   let whole = fs::read_to_string(\"m.txt\", fs::Root::Anywhere)\n\
         \x20   println(f\"{a}|{b == whole}|{c == whole}|{length(data.text())}\")\n\
         }\n",
        "Hamburg|true|true|13\n",
        |dir| std::fs::write(dir.join("m.txt"), "Hamburg;12.3\n").expect("write the input"),
    );
}

/// **A function takes the parameters the program wrote** (#459, found
/// moving the prover's `carry_back` into Nikaia, #436): eight parameters are
/// written with the `allow` for the language below's lint, seven without.
#[test]
fn a_long_parameter_list_is_allowed_below() {
    let source = "fn eight(a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64, h: i64) -> i64 {\n\
                  \x20   return a + b + c + d + e + f + g + h\n\
                  }\n\
                  \n\
                  fn seven(a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64) -> i64 {\n\
                  \x20   return a + b + c + d + e + f + g\n\
                  }\n\
                  \n\
                  fn main() throws {\n\
                  \x20   println(f\"{eight(1, 2, 3, 4, 5, 6, 7, 8)} {seven(1, 2, 3, 4, 5, 6, 7)}\")\n\
                  }\n";
    let parsed = parse_to_ast(source).expect("the source parses");
    let rust = emit_program(&parsed, Build::default())
        .expect("the source lowers")
        .rust;
    let allowed = rust.matches("#[allow(clippy::too_many_arguments)]").count();
    assert_eq!(allowed, 1, "{rust}");
    let at = rust.find("#[allow(clippy::too_many_arguments)]").unwrap();
    assert!(
        rust[at..]
            .trim_start_matches("#[allow(clippy::too_many_arguments)]")
            .trim_start()
            .starts_with("fn eight"),
        "{rust}"
    );
}

/// **A `T?` compared with a `T` is refused** (`NK1102`, 0.0.375): it reached
/// the language below as *expected `Option<i64>`, found `i64`*. Found moving
/// `sharing` into Nikaia (#125).
#[test]
fn a_maybe_compared_with_a_value_is_refused() {
    let found = findings(
        "fn same(at: i64?, now: i64) -> bool {\n\
         \x20   return at == now\n\
         }\n\
         fn after(at: ref String?, now: ref String) -> bool {\n\
         \x20   return at != now\n\
         }\n\
         fn main() throws {\n\
         \x20   println(f\"{same(3, 3)} {after(null, \"a\")}\")\n\
         }\n",
    );
    let codes: Vec<&str> = found.iter().map(|f| f.code_str()).collect();
    assert_eq!(codes, ["NK1102", "NK1102"], "{found:#?}");
    assert!(found[0].message.contains("`i64?` with `i64`"), "{found:#?}");
    // `null` and another `T?` are what a `T?` compares with.
    let found = findings(
        "fn absent(at: i64?) -> bool {\n\
         \x20   return at == null\n\
         }\n\
         fn same(a: i64?, b: i64?) -> bool {\n\
         \x20   return a == b\n\
         }\n\
         fn main() throws {\n\
         \x20   println(f\"{absent(null)} {same(1, 1)}\")\n\
         }\n",
    );
    assert!(found.is_empty(), "{found:#?}");
}

/// **A `T?` compared with a number whose type is not settled is refused as
/// well** (`NK1102`, #748): a literal, a negated one or a name its uses decide
/// slipped past the check and reached the language below as *expected
/// `Option<i32>`, found integer*. Part I 2.3: a `T?` is compared with nothing
/// but `null` or another `T?`.
#[test]
fn a_maybe_compared_with_a_number_literal_is_refused() {
    let found = findings(
        "fn main() throws {\n\
         \x20   let n: i64 = 5\n\
         \x20   println(f\"{n.checked_i32() == 5}\")\n\
         \x20   let m: i32? = 5\n\
         \x20   println(f\"{m == 5}\")\n\
         \x20   println(f\"{5 != m}\")\n\
         \x20   println(f\"{m == -5}\")\n\
         \x20   let k = 5\n\
         \x20   println(f\"{m == k}\")\n\
         \x20   let s: String? = null\n\
         \x20   println(f\"{s == 3}\")\n\
         }\n",
    );
    let codes: Vec<&str> = found.iter().map(|f| f.code_str()).collect();
    assert_eq!(codes, ["NK1102"; 6], "{found:#?}");
    assert!(found[0].message.contains("`i32?` with `i32`"), "{found:#?}");
    assert!(found[5].message.contains("`i64`"), "{found:#?}");
    // A literal still compares with what is inside, once `??` has opened it.
    let found = findings(
        "fn main() throws {\n\
         \x20   let m: i32? = 5\n\
         \x20   println(f\"{(m ?? 0) == 5} {m == null}\")\n\
         }\n",
    );
    assert!(found.is_empty(), "{found:#?}");
}

/// **A `ref String` loop variable as the fallback of a view of text** (#719):
/// `n.strip_suffix(..) ?? n` holds a `&str` on the left and a `&String` on the
/// right below, and `n.into()` has no `From<&String>` for `&str`; the name is
/// read as `str`.
#[test]
fn a_loop_variable_as_the_fallback_of_a_view_of_text_runs() {
    runs_in(
        "text-view-fallback",
        "fn f(names: ref Vec[String]) -> Vec[String] {\n\
         \x20   let mut out: Vec[String] = Vec()\n\
         \x20   for n in names {\n\
         \x20       out.push((n.strip_suffix(\".len()\") ?? n).clone())\n\
         \x20       let t = n.strip_prefix(\"a\") ?? n\n\
         \x20       out.push(t.clone())\n\
         \x20   }\n\
         \x20   out\n\
         }\n\
         fn g(n: String) -> String {\n\
         \x20   (n.strip_prefix(\"x\") ?? n).clone()\n\
         }\n\
         fn main() throws {\n\
         \x20   let mut v: Vec[String] = Vec()\n\
         \x20   v.push(\"a.len()\")\n\
         \x20   v.push(\"b\")\n\
         \x20   for s in f(v) {\n\
         \x20       println(s)\n\
         \x20   }\n\
         \x20   println(g(\"xy\"))\n\
         }\n",
        "a\n.len()\nb\nb\ny\n",
        |_| {},
    );
}

/// **A list's text read beside a name of text** (#752):
/// `names.first() ?? n` was `|| n.into()` with `Option<&String>` on the left,
/// and rustc could not settle the type. Both sides are made `String`. (A
/// name of text of its own beside a view of `str` is `NK1185`, nullable.rs.)
#[test]
fn a_name_as_the_fallback_of_a_list_read_of_text_runs() {
    runs_in(
        "text-owned-fallback",
        "fn f(names: ref Vec[String], n: String) -> String {\n\
         \x20   (names.first() ?? n).clone()\n\
         }\n\
         fn k(names: ref Vec[String], n: String) -> String {\n\
         \x20   let got = names.last() ?? n\n\
         \x20   got.clone()\n\
         }\n\
         fn h(opt: String?, n: String) -> String {\n\
         \x20   (opt ?? n).clone()\n\
         }\n\
         fn main() throws {\n\
         \x20   let mut v: Vec[String] = Vec()\n\
         \x20   println(f(v, \"z\"))\n\
         \x20   println(k(v, \"e\"))\n\
         \x20   v.push(\"a\")\n\
         \x20   v.push(\"b\")\n\
         \x20   println(f(v, \"z\"))\n\
         \x20   println(k(v, \"e\"))\n\
         \x20   println(h(null, \"q\"))\n\
         \x20   println(h(\"p\", \"q\"))\n\
         }\n",
        "z\ne\na\nb\nq\np\n",
        |_| {},
    );
}

/// **A tuple with text literals beside other parts, where `(String, ..)` is
/// wanted** (#750): each literal is text of its own, at a push, a parameter,
/// a typed `let`, an option and in a list beside a tuple that holds text.
#[test]
fn text_literals_beside_names_in_a_tuple_of_text_run() {
    runs_in(
        "tuple-mixed-text",
        "fn take(p: (String, String)) -> i64 {\n\
         \x20   p.0.bytes.len() as i64 + p.1.bytes.len() as i64\n\
         }\n\
         fn main() throws {\n\
         \x20   let name: String = \"A\"\n\
         \x20   let mut pairs: Vec[(String, String)] = Vec()\n\
         \x20   pairs.push((name, \"x\"))\n\
         \x20   let name2: String = \"B\"\n\
         \x20   pairs.push((\"y\", name2))\n\
         \x20   println(f\"{pairs.len()}\")\n\
         \x20   let n3: String = \"CC\"\n\
         \x20   println(f\"{take((n3, \"y\"))}\")\n\
         \x20   let n4: String = \"D\"\n\
         \x20   let t: (String, String) = (n4, \"w\")\n\
         \x20   println(t.1)\n\
         \x20   let n5: String = \"E\"\n\
         \x20   let l: Vec[(String, String)] = [(n5, \"x\"), (\"F\", \"z\")]\n\
         \x20   println(f\"{l.len()}\")\n\
         }\n",
        "2\n3\nw\n2\n",
        |_| {},
    );
}

/// **`p with { .. }` over a by-value parameter that is
/// only read.** `..p` moves the whole of `p`, so the parameter stays a value
/// rather than a `&T` that `..p` cannot take - for a `Copy` struct and for one
/// with text in it.
#[test]
fn a_with_over_a_by_value_parameter_runs() {
    runs_in(
        "with-param",
        "struct Flow { a: bool, b: bool }\n\
         struct Named { name: String, n: i64 }\n\
         fn flipped(f: Flow) -> Flow sync {\n\
         \x20   return f with { a: !f.a }\n\
         }\n\
         fn bumped(p: Named) -> Named sync {\n\
         \x20   return p with { n: p.n + 1 }\n\
         }\n\
         fn main() throws {\n\
         \x20   let g = flipped(Flow { a: true, b: false })\n\
         \x20   let q = bumped(Named { name: \"x\", n: 1 })\n\
         \x20   println(f\"{g.a} {g.b} {q.name} {q.n}\")\n\
         }\n",
        "false false x 2\n",
        |_| {},
    );
}

/// **A typed `throw` in a trait impl of a `throws`
/// method.** The trait declares the opaque channel, so what the impl throws
/// is raised into it, and the caller catches it.
#[test]
fn a_typed_throw_in_a_trait_impl_is_boxed() {
    runs_in(
        "trait-throw",
        "enum Bad { Negative(i64) }\n\
         impl Error for Bad {\n\
         \x20   fn message(ref self) -> String {\n\
         \x20       return match self { Bad::Negative(n) => f\"negative: {n}\" }\n\
         \x20   }\n\
         }\n\
         trait Step { fn go(ref self) -> i64 sync throws }\n\
         struct One { n: i64 }\n\
         impl Step for One {\n\
         \x20   fn go(ref self) -> i64 sync throws {\n\
         \x20       if self.n < 0 {\n\
         \x20           throw Bad::Negative(self.n)\n\
         \x20       }\n\
         \x20       return self.n\n\
         \x20   }\n\
         }\n\
         fn main() throws {\n\
         \x20   let neg = One { n: -2 }\n\
         \x20   let pos = One { n: 5 }\n\
         \x20   let a = neg.go() catch { 0 }\n\
         \x20   let b = pos.go() catch { 0 }\n\
         \x20   println(f\"{a} {b}\")\n\
         }\n",
        "0 5\n",
        |_| {},
    );
}

/// **`strip_prefix` / `strip_suffix` lend owned text to their pattern** (D28's
/// rule, which `starts_with` already had): an f-string reached `rustc` as a
/// `String` pattern (E0277).
#[test]
fn an_owned_pattern_to_strip_prefix_is_lent() {
    runs_in(
        "strip-owned",
        "fn rest(line: ref String, key: ref String) -> String {\n\
         \x20   let front = (line.strip_prefix(f\"{key}=\") ?? \"\").clone()\n\
         \x20   let tail: String = f\";{key}\"\n\
         \x20   let back = front.strip_suffix(tail) ?? \"\"\n\
         \x20   return back.clone()\n\
         }\n\
         fn main() throws {\n\
         \x20   println(rest(\"a=1;a\", \"a\"))\n\
         }\n",
        "1\n",
        |_| {},
    );
}

/// The codes of a program's errors, in order.
fn codes(source: &str) -> Vec<String> {
    findings(source)
        .into_iter()
        .map(|f| f.code.to_text())
        .collect()
}

/// **A struct literal at the head of a `catch`.** The
/// guarded call is a `match` scrutinee in Rust, where a bare struct literal is
/// refused, so it is written in brackets.
#[test]
fn a_struct_literal_before_a_catch_runs() {
    runs_in(
        "struct-catch",
        "struct One { n: i64 }\n\
         struct Neg { code: i64 }\n\
         impl Error for Neg {\n\
         \x20   fn message(ref self) -> String {\n\
         \x20       return f\"negative {self.code}\"\n\
         \x20   }\n\
         }\n\
         impl One {\n\
         \x20   fn go(self) -> i64 sync throws {\n\
         \x20       if self.n < 0 {\n\
         \x20           throw Neg { code: self.n }\n\
         \x20       }\n\
         \x20       return self.n\n\
         \x20   }\n\
         }\n\
         fn main() throws {\n\
         \x20   let a = One { n: -2 }.go() catch { 0 }\n\
         \x20   let b = One { n: 5 }.go() catch { 0 }\n\
         \x20   println(f\"{a} {b}\")\n\
         }\n",
        "0 5\n",
        |_| {},
    );
}

/// **A number as the fallback of a struct's `T?`** is
/// refused (`NK1103`); a value of the type is not.
#[test]
fn a_number_beside_a_struct_option_is_refused() {
    let source = |fallback: &str| {
        format!(
            "struct Money {{ cents: i64 }}\n\
             fn probe(v: Money?) -> Money sync {{\n\
             \x20   let n = v ?? {fallback}\n\
             \x20   return n\n\
             }}\n\
             fn main() throws {{\n\
             \x20   println(f\"{{probe(null).cents}}\")\n\
             }}\n"
        )
    };
    assert_eq!(codes(&source("0")), ["NK1103"]);
    assert!(codes(&source("Money { cents: 0 }")).is_empty());
}

/// **A lambda that names the parts of the tuple it is
/// handed** is refused (`NK1101`), and the help writes the one-argument form.
#[test]
fn a_lambda_split_over_a_tuple_is_refused() {
    let found = findings(
        "fn main() throws {\n\
         \x20   let pairs: Vec[(String, i64)] = [(\"a\", 1), (\"b\", 2)]\n\
         \x20   let n = pairs.iter().filter(fn(name, v) { v > 1 }).count()\n\
         \x20   println(f\"{n}\")\n\
         }\n",
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(found[0].code, "NK1101");
    assert!(format!("{found:?}").contains("fn((name, v))"), "{found:#?}");
}

/// **A `mut` view parameter handed back** is refused
/// (`NK1131`): since 0.0.1125 `mut e: ref E` is `mut e: E` (Part I 6.5), passed
/// `ref mut`, and handing it back would give away the caller's value. A local
/// walks instead.
#[test]
fn a_mut_view_parameter_handed_back_is_refused() {
    let found = codes(
        "enum E { Leaf(i64), Wrap(E) }\n\
         fn peeled(mut e: ref E) -> ref E sync {\n\
         \x20   while true {\n\
         \x20       match e {\n\
         \x20           E::Wrap(inner) => { e = inner },\n\
         \x20           else => { return e },\n\
         \x20       }\n\
         \x20   }\n\
         \x20   return e\n\
         }\n\
         fn main() {}\n",
    );
    // Each refused `return` once, and no NK1104 beside it (#747).
    assert!(found.iter().all(|c| c == "NK1131"), "{found:?}");
    assert!(!found.is_empty(), "{found:?}");
}

/// **A thrown type of the program's own with no
/// `impl Error`** is refused (`NK1161`) before `rustc` sees it.
#[test]
fn a_thrown_struct_without_impl_error_is_refused() {
    let source = |extra: &str| {
        format!(
            "struct Bad {{ code: i64 }}\n{extra}\
             fn go(n: i64) -> i64 sync throws {{\n\
             \x20   if n < 0 {{\n\
             \x20       throw Bad {{ code: 1 }}\n\
             \x20   }}\n\
             \x20   return n\n\
             }}\n\
             fn main() throws {{\n\
             \x20   let v = go(2) catch {{ 0 }}\n\
             \x20   println(f\"{{v}}\")\n\
             }}\n"
        )
    };
    assert_eq!(codes(&source("")), ["NK1161"]);
    assert!(
        codes(&source(
            "impl Error for Bad {\n    fn message(ref self) -> String {\n        return \"bad\"\n    }\n}\n"
        ))
        .is_empty()
    );
}

/// **A parameter bound by a `let mut` and changed** is
/// owned: lowered as a view, `push_str` on it did not compile.
#[test]
fn a_parameter_moved_into_a_let_mut_stays_owned() {
    runs_in(
        "let-mut-param",
        "fn take(s: String) -> String {\n\
         \x20   let mut t = s\n\
         \x20   t.push_str(\"!\")\n\
         \x20   return t\n\
         }\n\
         fn shout(s: String) throws {\n\
         \x20   let mut t = s\n\
         \x20   t.push_str(\"!\")\n\
         \x20   println(t)\n\
         }\n\
         fn main() throws {\n\
         \x20   println(take(\"hi\"))\n\
         \x20   shout(\"ho\")\n\
         }\n",
        "hi!\nho!\n",
        |_| {},
    );
}

/// **An argument that uses what an earlier one lends to a `mut` parameter is
/// bound before the call** (ADR-views-v5 D3): `f(w, g(w, 1), 2)` lowered to
/// `f(&mut w, g(&mut w, 1), 2)`, which `rustc` refused (`E0499`): the first
/// `&mut` is held for the whole call. Every argument up to that one that does
/// something is bound in order, so `trace` still runs first.
#[test]
fn a_mut_argument_used_again_in_a_later_argument() {
    runs_in(
        "mut-argument-used-again",
        "struct W { n: i64 }\n\
         fn g(mut w: W, x: i64) -> i64 {\n\
         \x20   w.n = w.n * 10 + x\n\
         \x20   return w.n\n\
         }\n\
         fn trace(x: i64) -> i64 throws {\n\
         \x20   println(f\"trace {x}\")\n\
         \x20   return x\n\
         }\n\
         fn f(a: i64, mut w: W, v: i64, s: i64) {\n\
         \x20   w.n = w.n * 100 + a + v + s\n\
         }\n\
         fn h(mut w: W) throws {\n\
         \x20   f(trace(1), w, g(w, 2), trace(3))\n\
         }\n\
         fn main() throws {\n\
         \x20   let mut w = W { n: 0 }\n\
         \x20   h(w)\n\
         \x20   f(0, w, g(w, 4), 5)\n\
         \x20   println(f\"{w.n}\")\n\
         }\n",
        "trace 1\ntrace 3\n208469\n",
        |_| {},
    );
}

/// **The same for a method call's receiver** (#785): `w.add(g(w, 1))` lowered
/// to `w.add(g(&mut w, 1))`, which `rustc` refused (`E0499`): the receiver's
/// `&mut` is taken before the arguments. The argument is bound first, and so
/// is every argument before it that does something, so `trace` still runs in
/// order; a field as the receiver too.
#[test]
fn a_method_receiver_lent_again_in_an_argument() {
    runs_in(
        "method-receiver-lent-again",
        "struct W { n: i64 }\n\
         struct S { w: W }\n\
         impl W {\n\
         \x20   fn add(ref mut self, k: i64) { self.n = self.n + k }\n\
         \x20   fn put(ref mut self, a: i64, v: i64, s: i64) {\n\
         \x20       self.n = self.n * 100 + a + v + s\n\
         \x20   }\n\
         }\n\
         fn g(mut w: W, x: i64) -> i64 {\n\
         \x20   w.n = w.n * 10 + x\n\
         \x20   return w.n\n\
         }\n\
         fn trace(x: i64) -> i64 throws {\n\
         \x20   println(f\"trace {x}\")\n\
         \x20   return x\n\
         }\n\
         fn main() throws {\n\
         \x20   let mut w = W { n: 0 }\n\
         \x20   w.add(g(w, 1))\n\
         \x20   w.put(trace(1), g(w, 2), trace(3))\n\
         \x20   println(f\"{w.n}\")\n\
         \x20   let mut s = S { w: W { n: 1 } }\n\
         \x20   s.w.put(0, g(s.w, 4), 0)\n\
         \x20   println(f\"{s.w.n}\")\n\
         }\n",
        "trace 1\ntrace 3\n2226\n1414\n",
        |_| {},
    );
}

/// **`self` handed to a `mut` parameter is lent again** (#787): `g(self, 7)`
/// inside a `ref mut self` method is `&mut *self`, not a copy `*self`.
#[test]
fn a_borrowed_self_handed_to_a_mut_parameter() {
    runs_in(
        "borrowed-self-to-mut",
        "struct W { n: i64 }\n\
         fn g(mut w: W, k: i64) -> i64 {\n\
         \x20   w.n = w.n * 10 + k\n\
         \x20   return w.n\n\
         }\n\
         impl W {\n\
         \x20   fn put(ref mut self, a: i64, b: i64, c: i64) { self.n = self.n * 100 + a + b + c }\n\
         \x20   fn again(ref mut self) { self.put(0, g(self, 7), 0) }\n\
         \x20   fn twice(ref mut self) -> i64 { return g(self, 2) }\n\
         }\n\
         fn main() throws {\n\
         \x20   let mut w = W { n: 1 }\n\
         \x20   w.again()\n\
         \x20   println(f\"{w.n}\")\n\
         \x20   println(f\"{w.twice()}\")\n\
         }\n",
        "1717\n17172\n",
        |_| {},
    );
}

/// **A `ref mut self` call in an argument of another on the same receiver**
/// (#787): `w.add(w.next())` binds the argument first.
#[test]
fn a_mut_receiver_called_in_an_argument_of_its_own_method() {
    runs_in(
        "mut-receiver-in-argument",
        "struct W { n: i64 }\n\
         impl W {\n\
         \x20   fn next(ref mut self) -> i64 {\n\
         \x20       self.n = self.n + 1\n\
         \x20       return self.n\n\
         \x20   }\n\
         \x20   fn add(ref mut self, k: i64) { self.n = self.n + k }\n\
         }\n\
         fn main() throws {\n\
         \x20   let mut w = W { n: 1 }\n\
         \x20   w.add(w.next())\n\
         \x20   println(f\"{w.n}\")\n\
         }\n",
        "4\n",
        |_| {},
    );
}

/// **`?? []` beside a list view is a view** (#812): `f.value?.parts ?? []` is
/// the list's slice or a static empty one, never a refused `Vec[?]` and never
/// a borrowed temporary; an owned `Vec[T]? ?? []` still builds a `Vec`.
#[test]
fn an_empty_list_beside_a_list_view_is_a_view() {
    runs_in(
        "empty-list-view",
        "struct Expr {\n    parts: Vec[i64],\n}\n\
         struct Field {\n    value: Expr?,\n}\n\
         fn total(f: ref Field) -> i64 {\n\
         \x20   let e = f.value?.parts ?? []\n\
         \x20   return e.len()\n\
         }\n\
         fn owned(v: Vec[i64]?) -> i64 {\n\
         \x20   let mut e = v ?? []\n\
         \x20   e.push(1)\n\
         \x20   return e.len()\n\
         }\n\
         fn main() throws {\n\
         \x20   let f = Field { value: Expr { parts: [1, 2] } }\n\
         \x20   let g = Field { value: null }\n\
         \x20   println(f\"{total(f)} {total(g)} {owned(null)}\")\n\
         }\n",
        "2 0 1\n",
        |_| {},
    );
}
