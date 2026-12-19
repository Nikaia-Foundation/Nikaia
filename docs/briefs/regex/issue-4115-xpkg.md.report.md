Result: blocked
Files: none
Commit: none
Body: Item 2 (copies across packages, ADR-specialization-1 D9) needs the calling package to parse the library's ledger-carried body, walk it as a unit of its own (a CheckWorld whose `here` is that body and whose `own` is the library's declarations) and emit its copies beside the consumer's code; all three steps are Rust today: the parser (`crates/nikaia/src/parser/mod.rs` grammar block; `parser_grammar.nika` says "nothing here calls it"), the unit walk (`crates/nikaia/src/check/mod.rs` `walked` builds CheckWorld per parsed file), the unit emitter (`crates/nikaia/src/emit/mod.rs` `emit_program*`) and the package driver (`crates/nikaia/src/project.rs` `check_unit_of`, `lower`). The Nikaia half (ledger_items.nika/ledger_text.nika writing a body text, check_core_call.nika recording a `lib::f` copy, check_program_value_copies walking it, emit_item.nika emitting it) has nothing to run on without that plumbing, so nothing was committed (a ledger field with no reader is half-made).
Fixes: none
Tests: probe of #4135 on HEAD's binary ($NIKAIA_OLD, 16272647c): lib `pub fn thrice(comptime n: i64) -> i64 { return n * 3 }` / `pub fn twice(comptime? n: i64) -> i64 { return n * 2 }`, app `[dependencies] lib = { path = "../lib" }`, `use lib` / `fn main() throws { println(f"{lib::twice(3)} {lib::thrice(4)}") }`, `nikaia run` in app: NK1343 "Rustc output: cannot find function `thrice` in crate `lib`", exit 101; should print `6 12` (ADR-specialization-1 D9)
Gate: green
Deviation: none
Found: copies across packages (ADR-specialization-1 D9) cannot be built without new Rust, no decision yet: the consumer must parse the body a library's ledger carries and check and emit it as an extra unit, and parsing (`crates/nikaia/src/parser/mod.rs`), the per-unit check world (`crates/nikaia/src/check/mod.rs` `walked`), the unit emitter (`crates/nikaia/src/emit/mod.rs`) and the package driver (`crates/nikaia/src/project.rs`) are Rust (traced); probe: lib `pub fn thrice(comptime n: i64) -> i64 { return n * 3 }`, app `use lib` / `fn main() throws { println(f"{lib::thrice(4)}") }` with `lib = { path = "../lib" }`, `nikaia run`: NK1343 `cannot find function thrice in crate lib`; should print 12 (D9). Open: allow the Rust plumbing under the specification-first exception (CLAUDE.md, as for views-3/async-v6), or move the unit pipeline (parse a text, walk a unit, emit a unit) into Nikaia first
Needs: supervisor decision
Changelog: none
Issue: rules-gap: item 2 is filed `ready` though D9's consumer-side copy needs new Rust in the parse/check/emit unit pipeline (CLAUDE.md "no new Rust"), which neither the issue nor D9 names; broke I5: Done when names `regex::Dfa`, which does not exist (#2543 open)
Owner: none
Comment: #2543 cross-package copies of `comptime?` functions (#4115 item 2, ADR-specialization-1 D9) wait for a decision on the Rust unit-pipeline plumbing they need; `regex::Dfa`'s copies from another package wait with them
Friction: none
Disk freed: none (42G free, above 3 GB); target/nikaia-project-tests 3.9G; scratch probe removed; no lower-std or build run
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhh5STUvMhR6eYrPtmJ
