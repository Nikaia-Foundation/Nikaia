Result: done
Tests: 4 new and 2 re-recorded `tests/compiler` programs fail on `$NIKAIA_OLD` and pass on the new binary with `--both-settings` (10 of 10 in that filter); 954 neighbouring programs passed; `it` filters `mut_parameter_parts::`, `specification::`, `ledger_determinism::` 19 passed; clippy finished without an error; `unproved --check` current
Gate: green
Deviation: one commit for #5891, #5892 and #5893 instead of one per cause, because the index and loop fixes share one record of index changes and one lowered set; #5890 was already fixed at HEAD by "A value taken in a loop is NK2105 unless every turn gives it back before the next", so it got no new test, its probe being the first case of that commit's test, whose refusal is now NK2108; the existing expectations for a part left out by a turn were re-recorded from NK2105 to NK2108, following the comment on #5892
Found: a part read at the start of the next turn gives the empty stand-in silently: `for k in 0..<2 { all.push(f"[{p.s}]")  p.s = make(k)  store(p.s, all) }  p.s = "z"` with `mut p: P` pushes `[]` on the second turn (one statement per line in the real program)
Found: a list element read on a later turn than the one that took it gives the stand-in silently: `for i in 0..<2 { if i == 1 { all.push(f"<{w[0]}>") }  w[i] = "x"  store(w[i], all) }  w = ["a", "b"]` pushes `<>`
Found: a `match` arm that takes a part of a `mut` parameter on every turn is not refused: `for k in 0..<3 { match p { P { s } => { store(s, all) }, } }  p = P { s: "z" }` prints `k1,,`
Found: a give-back in a loop that may not run counts as given back: `store(p.s, all)  for j in 0..<n { p.s = "g" }` with `n = 0` leaves `p.s` empty, printed as `[]`
Found: a refusal of a part taken by a `let` does not name the line that keeps the name, as ADR-views-v5 D23 asks: for `let s = p.s  store(s, all)` the note says only "`p.s` was bound to `s` by a `let`, and nothing has put it back."
Needs: supervisor decision: must a part taken in a loop be back before the turn ends, also at a `break`, as ADR-views-v5 D23 says, or may the next turn give it back before the next taking, as Part I 6.5 and the test `a_name_given_back_on_some_turns_only_is_read_or_shared_again` allow; the first two Found lines depend on it
Changelog: A part taken out of a `mut` place in a loop and not given back before the next turn is now refused once with `NK2108`, `w[q] = …` no longer counts as giving `w[q]` back after a call changed `q`, and `w[i + 1]` may be read while `w[i]` is out.
Issue: rules-gap, #5890 was listed as open although its `Fixes` commit was already on HEAD
Owner: none
Comment: #5890, fixed by the earlier commit "A value taken in a loop is NK2105 unless every turn gives it back before the next"; its probe is now refused with NK2108 instead of NK2105
Friction: the first `lower-std` ran in the foreground past the 120 s limit and ended in three type refusals, so it had to be run again
Pushed: local 3f5343bc10a5cc0adb3a748bf97e7fa3ae0dc559
Commit: A part a loop's turn leaves out is NK2108, and an element taken out by a name follows that name
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_reads.nika crates/nikaia-compiler/src/check_state.nika crates/nikaia-compiler/src/check_takes.nika crates/nikaia-compiler/src/landed.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_reads.rs crates/nikaia-compiler/src/lowered/check_state.rs crates/nikaia-compiler/src/lowered/check_takes.rs crates/nikaia-compiler/src/lowered/landed.rs crates/nikaia-compiler/src/nikaia.proofs docs/specification/10-nikaia-light.md docs/specification/30-nikaia-tooling.md tests/compiler/tests/a_part_a_turn_leaves_out_is_refused_there.nika tests/compiler/tests/a_part_a_turn_leaves_out_is_refused_there.stderr tests/compiler/tests/a_part_given_back_on_some_turns_only_is_taken_again.nika tests/compiler/tests/a_part_given_back_on_some_turns_only_is_taken_again.stderr tests/compiler/tests/an_element_beside_the_one_taken_out_is_read.nika tests/compiler/tests/an_element_beside_the_one_taken_out_is_read.stderr tests/compiler/tests/an_element_beside_the_one_taken_out_is_read.stdout tests/compiler/tests/an_element_maybe_the_one_taken_out_is_not_read.nika tests/compiler/tests/an_element_maybe_the_one_taken_out_is_not_read.stderr tests/compiler/tests/an_element_taken_out_is_read_before_it_is_given_back.stderr tests/compiler/tests/an_index_changed_by_a_call_gives_another_element_back.nika tests/compiler/tests/an_index_changed_by_a_call_gives_another_element_back.stderr
Fixes: #5891, #5892, #5893, #5924

> All four members of the bundle "An element taken out and given back is judged wrongly where the index or the turn is not known" (#5924) are done. It is one local commit, "A part a loop's turn leaves out is NK2108, and an element taken out by a name follows that name". While checking neighbouring shapes I found three other programs that still print wrong results silently; they are listed below and not fixed.
> 
> ## What works now
> - **Give-back only under a condition in a loop (#5890):** this was already fixed at HEAD by "A value taken in a loop is NK2105 unless every turn gives it back before the next". Its probe is the first case of that commit's test. It is still refused, now with `NK2108`.
> - **Index changed through a `mut` parameter (#5891):** the probe is now `NK2108`. The same holds when a `mut self` method or the assigned value itself (`w[q] = make(q)`) changes the index, in a loop or not.
> - **`for k … { store(w[k], all) }  w = []` (#5892):** the refusal stays, as decided. It came out as `NK2105`, where D23 says `NK2108`, so I changed the code. The message names the keeping line and, where a `continue` leaves the part out, that `continue`. A part that was also missing at the function's end used to be reported twice and is now reported once.
> - **Reading `w[i + 1]` while `w[i]` is out (#5893):** the probe runs and prints `k1 x2,k2`. `w[1 + i]` and `w[i - 1]` work too. `i + 0`, `i * 2`, another name, or an `i` that has changed (also by a loop around the read) stay refused.
> 
> I also updated Part I 6.5 and the `NK2108` row of the code table.
> 
> ## How I checked it
> - There are four new tests, and two existing expectations now carry the new code. All six fail on the old compiler and pass on the new one under both settings.
> - 954 neighbouring `tests/compiler` programs pass, as do the 1422 expectation tests in pre-push, the related Rust tests and clippy. The prover census is unchanged.
> 
> ## Different from the issue
> - It is one commit instead of one per cause: the index and loop fixes share the same new record of index changes and one lowered set.
> 
> ## Still broken, not fixed
> The first three silently hand out the empty stand-in. `store` keeps its argument and `p` is a `mut` parameter.
> 
> 1. **Read at the start of the next turn.** This pushes `[]` on the second turn:
>    ```nika
>    for k in 0..<2 { all.push(f"[{p.s}]")
>        p.s = make(k)
>        store(p.s, all) }
>    p.s = "z"
>    ```
>    D23 read strictly ("given back before the turn ends", also at a `break`) would refuse it. But yesterday's paragraph in Part I and the test `a_name_given_back_on_some_turns_only_is_read_or_shared_again` allow giving back in the next turn. **This needs a supervisor decision.**
> 2. **A `match` arm that takes a part every turn.** This gives `k1,,`:
>    ```nika
>    for k in 0..<3 { match p { P { s } => { store(s, all) }, } }
>    p = P { s: "z" }
>    ```
> 3. **A give-back in a loop that may not run.** With `n = 0`, `p.s` comes back empty:
>    ```nika
>    store(p.s, all)
>    for j in 0..<n { p.s = "g" }
>    ```
> 4. **The message for a part taken by a `let`.** For `let s = p.s` followed by `store(s, all)`, the refusal names the `let` but not the line that keeps `s`, which D23 asks for. This was already so for `NK2105` and `NK2108`.
