1. **Most cost:** the engine work for items 2 and 3 (finding who raises a cut, several rounds on `recover` and on error ranking), then waits for the cold `lower-std` cycle and the engine suite. I detached the cycle with `&` and needed extra waiters; one hung until its time limit.
2. **Looked up:** the entry check's place (`check_core_grammar_call` in `check_core_pilot.nika`), ADR-023 D9 (`recover` must not catch an action's failure past a cut), the engine's `rt.rs`, `codegen/expr.rs` and `stream.rs`, and its open pull requests.
3. **Checks:** new tests (item 1's fails on the old binary; the left-recursion one passes there), filters `grammar`, `ntry`, `stream`, `dsl`, clippy, pre-push, the engine suite, edges, callgrind. Wasted: filters `recover` and `ParseError` (`ParseError` matched no test), a refusal test run before its `.stderr` existed (red in two filters), an engine suite run while I edited its tests, and a second callgrind try without gain. After regenerating `EXPECTED.txt` I reran only its test, not pre-push.
4. **One change:** the brief should split engine items into their own issue, with the engine's files, test commands and pull request steps.
5. **Issue lacked:**
   - `wrong I7`: item 3's repetition does stop; the defect is the lost reason for the failed `dec`.
   - `broke I6`: the form in which `recover`'s report reaches the program is undecided.
   - `rules-gap`: item 4 needs a new NK code, and none was reserved.
   - `knowledge: Core | ADR-023 D9 forbids recover to skip an action's own failure past a commit point.`
6. **Traps:**
   - `Fact: Core | nikaia test --bless writes a refusal only when an empty NAME.stderr already exists; without it the test just fails.`
   - `Fact: Core | A new nika block in guide/ needs tests/page-examples/EXPECTED.txt regenerated (nikaia run > EXPECTED.txt there), or pre-push's page-examples is red.`
   - `Fact: Probes | In a lowercase grammar rule digit+ takes the blanks between digits, so dec[i64](digit+) on "1 2" is one run that is no number.`
7. **Next builder:**
   - `Fact: Grammar engine | A cut made by => is rt::cut and sets ParseContext::cut_failed, which recover_recording reads; packages/parser-generator must be ported when the pin moves (winnow-grammar pull request 97, open on 2026-12-24).`
   - `Fact: Grammar engine | sh scripts/profile-cut.sh in winnow-grammar counts instructions a statement: stmts_cut 562 before, 571 after, grouped_cut 648 to 646, stream_cut 695 to 694 (2026-12-24, f148143 against pull request 97).`
