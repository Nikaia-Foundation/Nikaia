Result: done
Tests: the two new tests, `a_place_a_search_returns_or_null_indexes_the_list` and `an_enumerated_position_lies_below_its_lists_length`, pass at both settings; on the old binary `check --bounds` left the sites they expect proved as checked. The filters `nullable_result` (2), `prove_a_` (30), `prove_for` (1), `prove_element` (9) and `enumerate` (4) passed at both settings, run before the `WALK_VERSION` raise; after it I re-ran the two new tests and pre-push (1448 expectation tests and the area tests), all green
Gate: green
Deviation: the fix is in the `for` head (`bounding_for`, plus the checker recording the list's length), not in `bounding_return_relations` or `bounding_relations_of`, because the trace showed the position had no bound even inside the loop; one commit instead of one per step; I also raised `WALK_VERSION` to 99.2, as pre-push requires, and refreshed `packages/logic/nikaia.proofs` and the unproved census; `nikaia fmt` also wanted to re-indent an unrelated `if` in `check_core_stmt.nika`, which I left out
Found: none
Needs: none
Changelog: The position in `for (at, x) in xs.iter().enumerate()` is now known to lie in `xs`, so `xs[at]` needs no bounds check, also in a caller that gets the position back as `i64?`.
Issue: complete
Owner: none
Comment: #4012, the position of `xs.iter().enumerate()` now has the bound `0..<xs.len()`; the compiler's own unproved indexes stand at 781 after this (2026-12-28, 2c61b908); walks with a step between, such as `.iter().skip(1).enumerate()` or `.iter().rev().enumerate()`, still get no bound
Friction: a second full cycle of lowering, build, ledgers and pre-push, because I learned only from pre-push that a change to `bounds_*.nika` must raise `WALK_VERSION`
Pushed: local 2c61b90820fbcc26a4e2f9dc5d0873fa4cf6637b
Commit: A place found by `enumerate` lies in its list, also past a call that returns it (Fixes #5222)
Files: crates/nikaia-compiler/src/bounds_basic.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_basic.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_reasons.rs crates/nikaia-compiler/src/lowered/bounds_rules.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered/check_arm_leaves.rs crates/nikaia-compiler/src/lowered/check_calls.rs crates/nikaia-compiler/src/lowered/check_core_method.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_decls.rs crates/nikaia-compiler/src/lowered/check_flow.rs crates/nikaia-compiler/src/lowered/check_function.rs crates/nikaia-compiler/src/lowered/check_takes.rs crates/nikaia-compiler/src/lowered/emit_below.rs crates/nikaia-compiler/src/lowered/foreign.rs crates/nikaia-compiler/src/lowered/keeps.rs crates/nikaia-compiler/src/lowered/ledger_items.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/logic_smtlib.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_array.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_check_euf.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_smtlib.rs crates/nikaia-compiler/src/lowered/project_batch.rs crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/lowered/traits.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/nikaia.unproved crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/env.rs crates/nikaia-std/src/runtime/nikaia.proofs crates/nikaia-std/src/runtime/nikaia.unproved crates/nikaia/src/lowered.rs crates/nikaia/src/lowered/ledger_columns.rs packages/logic/nikaia.proofs tests/compiler/tests/a_place_a_search_returns_or_null_indexes_the_list.bounds tests/compiler/tests/a_place_a_search_returns_or_null_indexes_the_list.nika tests/compiler/tests/a_place_a_search_returns_or_null_indexes_the_list.stdout tests/compiler/tests/an_enumerated_position_lies_below_its_lists_length.bounds tests/compiler/tests/an_enumerated_position_lies_below_its_lists_length.nika tests/compiler/tests/an_enumerated_position_lies_below_its_lists_length.stdout

> The place a search returns as `i64?` now indexes its list without a check, and `nikaia check --bounds` lists `names[at]` of the issue's probe as proved. It is committed locally as 2c61b908 with `Fixes #5222`; nothing is left open from the issue.
> 
> **Cause:** the issue suspected the relation was lost when the `enumerate` position is returned. It was missing earlier than that. The bounds walk knew nothing about the position in `for (at, x) in xs.iter().enumerate()`, so `xs[at]` was checked even inside the loop. The calling side was fine: the same search over `0..<names.len()` was already proved after `?? return`.
> 
> **What works now:** the position is known to lie in `0..<xs.len()`. This holds for a parameter, a field, an inner list or an array, and for a nested head such as `(at, (a, b))`. A caller keeps that bound after `?? return`, after `?? continue` and under `if at != null`.
> 
> **What stays checked, as it should:**
> - a search that may also return `names.len()`
> - indexing a different list
> - `xs[at + 1]`
> - an element or a `let` that takes the list's name
> 
> **Tests:** I added two, each with a `.bounds` file:
> - `a_place_a_search_returns_or_null_indexes_the_list` covers the cases the issue asks for.
> - `an_enumerated_position_lies_below_its_lists_length` covers the loop itself.
> 
> On the old compiler the sites they expect to be proved were still checked. Both pass at both settings now, as do pre-push (including the 1448 expectation tests) and clippy. A second `lower-std` changed nothing.
> 
> **Also in the commit:**
> - `WALK_VERSION` went from 99.1 to 99.2, which pre-push requires; the walk only proves more.
> - The compiler's own count of unproved checks fell, so I refreshed its census.
> - I refreshed the proof ledger of `packages/logic`, because the new walk asks questions there that it had no answers for.
> 
> **Limits:** only the plain form `xs.iter().enumerate()` is covered. With another step in between, such as `.skip(1)` or `.rev()`, the position still has no bound. I built nothing for that, since the issue does not ask for it.
> 
> I saw nothing else broken.
