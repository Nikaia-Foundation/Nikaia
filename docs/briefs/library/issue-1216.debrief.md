1. The compiler cycle for the emitter fix took the most time (14 min 42 s for `lower-std`, build, `lower-std`). Next came pre-push `expectations` (over 9 minutes), and one `compare.sh` run I stopped after 10 minutes because a lambda parameter without `sync` made the whole generator pausable.
2. Looked up: how far the generator lagged the engine (6dfda8e against fd0ec50), where the `keep:` check really lives, how package tests are laid out (`.args`, `.in/`, `.stdout`), and how `emit_seeds.nika` picks map hashers.
3. Ran `compare.sh` (plain and edges mode), `transplant.sh`, package tests, the new tests in both settings, clippy, pre-push, and `grammar_`/`hash` filters. Wasted: the stopped `compare.sh`, a first `transplant.sh` that ended on `empty_ws_test.rs`, and a pre-push that went red on three redundant `ref`s because I skipped `warnings.nika` on that test first.
4. Brief: run `compare.sh` against the new pin before planning, since its result (118 of 330 grammars differ) is the real size of the work.
5. What the issue lacked:
   - `wrong I7`: the `keep:` check is in the engine's `stream.rs` (`keeps_are_cut`), not `frame.rs`.
   - `wrong I9`: item 1 named only the `recover` changes, but the generator had no `until(t; keep: n)` and lacked every engine step since 6dfda8e.
   - `broke I11`: it did not name `compare.sh` and `transplant.sh`, which measure its *Done when*.
   - `knowledge: Scripts | packages/parser-generator does not follow a move of the winnow-grammar pin, and no check reports the lag.`
6. Traps:
   - `Fact: Core | A method that takes a lambda and is called in a recursive cycle needs sync on the parameter's function type (fn(mut T) -> U sync), or every caller becomes pausable (NK2211).`
   - `Fact: Core | A package output test is found by its .stdout, so create an empty one before nikaia test --bless.`
   - `Fact: Probes | A map hasher defect (NK1343, __S0 against __S1) shows only with pub types and functions; the same program without pub builds.`
7. For the next builder on the generator:
   - `Fact: Parser generator | Key files: packages/parser-generator/src/codegen_expr.nika, codegen_edge.nika, recover.nika, keeps.nika, first_bytes.nika; the engine's source is under /root/.cargo/git/checkouts/winnow-grammar-*/<rev>/.`
   - `Fact: Parser generator | Measure with packages/parser-generator/compare.sh WG NIKAIA: 330 of 330 grammars and 130 of 130 check files the same, 2 min 15 s (2026-12-25, abcc3917, engine fd0ec50).`
   - `Fact: Parser generator | transplant.sh WG NIKAIA runs the engine's suite on our Rust: 624 passed, 0 failed, 38 ignored, 3 min 50 s (2026-12-25, abcc3917, engine fd0ec50).`
