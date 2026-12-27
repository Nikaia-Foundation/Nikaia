1. Most time: waiting on test and build runs. The wide filters (`grammar` 192, `comptime` 66, `sync_` 259 programs, both settings), clippy and the unit tests took about 40 minutes, and one cycle that re-proved took over 10. Most turns: following a build-time run that reaches a `dsl` block, whose old "can pause" refusal my change had turned into a worse message.
2. Looked up: how `comptime_computed` keeps and lowers its units, where NK1152 and NK1127 are decided, which value forms the compiler folds itself (`bt_expr`), and that #5014 and #5648 cover the same ground.
3. Ran: fmt, warnings, `lower-std` with fixpoint, clippy, unit tests, unproved, pre-push (twice), five test filters, and both new tests on the old compiler. Wasted: `cargo test -p nikaia-compiler --lib` (0 tests), the separate `--only expectations` call (skipped, nothing was staged), and the first bless of the refused program. The first full pre-push ran before I had formatted three files, so it had to be repeated.
4. Biggest saving: have the brief name the few test filters to run, and list open issues that share the issue's cause (#5014, #5648).
5. Issue:
   - `rules-gap`: it did not say what a build-time run that reaches a `dsl` block should answer once the block no longer counts as pausing.
   - `rules-gap`: it did not name #5014, whose probe has the same cause and now prints 4.
   - `knowledge: Core | A dsl block over a grammar is a build-time value, but the ledger's pause walk counted it as an opaque call, so NK2202, NK2209 and NK1152 could be false.`
6. Traps:
   - `Fact: Core | nikaia test --bless writes no .stderr for a new refused program until an empty NAME.stderr exists beside it, and says only FAILED.`
   - `Fact: Core | nikaia fmt on a file that isn't in fmt form at HEAD (panics.nika) also changes lines that aren't yours, so format a copy of the HEAD version first and compare.`
   - `Fact: Core | grammar is a reserved word in Nikaia, so it can't name a field or variable.`
7. Same work area:
   - `Fact: Grammar and build-time runs | grammar_inside.nika chooses what a grammar run's program leaves out, driver in crates/nikaia/src/grammar_run.rs calls it, and comptime_computed in comptime_tree.nika does the same job for a comptime run.`
   - `Fact: Grammar and build-time runs | comptime_piece counts an impl as one item, so a harmless method is refused with NK1127 when a sibling method holds a dsl block (2026-12-27, e82f9a3f).`
   - `Fact: Grammar and build-time runs | The filters dsl_, grammar and comptime run 10, 192 and 66 programs in tests/compiler (2026-12-27, working tree of e82f9a3f before its last formatting), so start with dsl_.`
