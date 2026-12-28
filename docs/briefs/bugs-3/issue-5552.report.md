Result: done
Tests: `nikaia test --known` moved the three new known defects into `tests/`, and all three programs gave wrong results on the old compiler; 645 related `tests/compiler` tests passed at `--both-settings`, 0 failed; `nikaia check` on all eleven packages showed no error; `lower-std` reached its fixpoint after a second build; `unproved --check` current; clippy with `-D warnings` showed no error
Gate: green
Deviation: went beyond the probe, because the neighbouring shapes read or left the same stand-in silently: whole-list and by-name reads, the assignment that gives back, `+=`, loops, a changed index name, and plain fields; also bounded a text beside `+` and a shared handle in a branch that leaves, since the fix would otherwise have added copies in `packages/logic`; wrote no report file at the path the brief names, the closing message is the report
Found: a part given back in a loop only under a condition counts as given back every turn, so the stand-in is stored silently: `fn g(mut p: P, mut all: Vec[String]) { for k in 0..<3 { if k == 5 { p.s = "n" }  store(p.s, all) }  p.s = "z" }` with `store(keep s: String, mut all: Vec[String])` pushing `s` gives `all` as `k1,,`, expected a refusal (ADR-views-v5 D23); suspected `CheckRepeats::revives` in check_state.nika
Found: an index name changed through a `mut` parameter between the taking and the give-back is not seen: `fn bump(mut q: i64) { q = q + 1 }` and `let mut q = 0  store(w[q], all)  bump(q)  w[q] = "x"` print `k1 ,x`, so `w[0]` is left empty, expected NK2108; suspected `gives_it_back` in check_takes.nika, which reads only direct assignments (`written_at`)
Found: a correct program is now refused with NK2105: `for k in 0..<w.len() { store(w[k], all) }  w = []` on `mut w: Vec[String]`, which ran correctly before; it follows D23 as fields already did, in `taken_inside_a_repeat` in check_takes.nika
Found: a correct program is now refused with NK2105: `store(w[i], all)  n = w[i + 1].bytes.len()  w[i] = f"x{n}"`, since a computed index is not shown to differ from `i`; in `CheckRead::touches` in check_state.nika
Needs: none
Changelog: An element of a list in a `mut` place that was handed to something that keeps it and may be read before it is given back is refused with NK2105, instead of silently reading an empty value.
Issue: complete
Owner: none
Comment: none
Friction: I passed `-1` as "not found" to `.get()`, which stops the program; that cost one full build and test cycle
Pushed: local 6bcc43f1e3327d7557ab4afdacea71d6c1f6739b
Commit: An element taken out of a `mut` list is NK2105 where it may be read before it is given back
Files: tests/compiler/tests/known/an_element_given_back_under_another_index_is_left_out.nika tests/compiler/tests/known/an_element_given_back_under_another_index_is_left_out.stderr tests/compiler/tests/known/an_element_taken_out_is_given_back_with_its_list.nika tests/compiler/tests/known/an_element_taken_out_is_given_back_with_its_list.stdout tests/compiler/tests/known/an_element_taken_out_is_read_before_it_is_given_back.nika tests/compiler/tests/known/an_element_taken_out_is_read_before_it_is_given_back.stderr crates/nikaia-compiler/src/check_arm_leaves.nika crates/nikaia-compiler/src/check_core_expr.nika crates/nikaia-compiler/src/check_core_flow.nika crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_reads.nika crates/nikaia-compiler/src/check_state.nika crates/nikaia-compiler/src/check_takes.nika crates/nikaia-compiler/src/landed.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arm_leaves.rs crates/nikaia-compiler/src/lowered/check_core_expr.rs crates/nikaia-compiler/src/lowered/check_core_flow.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_reads.rs crates/nikaia-compiler/src/lowered/check_state.rs crates/nikaia-compiler/src/lowered/check_takes.rs crates/nikaia-compiler/src/lowered/landed.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_rod_line.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/an_element_given_back_under_another_index_is_left_out.nika tests/compiler/tests/an_element_given_back_under_another_index_is_left_out.stderr tests/compiler/tests/an_element_taken_out_is_given_back_with_its_list.nika tests/compiler/tests/an_element_taken_out_is_given_back_with_its_list.stdout tests/compiler/tests/an_element_taken_out_is_read_before_it_is_given_back.nika tests/compiler/tests/an_element_taken_out_is_read_before_it_is_given_back.stderr
Fixes: #5552

> An element taken out of a list in a `mut` place and read before it is given back is now refused with NK2105, so #5552 is done. The issue's probe reports `You're using w[0] again` at `w[0].bytes`. Nothing is pushed. The two commits are `4212ba8a` (the known defects) and `6bcc43f1` (the fix, `Fixes #5552`).
> 
> **Cause:** the issue suspected the right place. A read of `w[0]` was stored as a read of `w`, and the overlap check did not count that as touching `w[0]`. Each read now records which element it reads.
> 
> **Also closed.** These neighbouring shapes read or left the empty stand-in silently too:
> - Reading the whole list, `w[j]`, `w[i + 1]` or `w.get(0)`; reading the element again in the same call; taking it twice.
> - Reading the old value in the assignment that gives it back, as in `w[0] = f"x{w[0]}"`, or using `+=`. Plain fields (`p.s`) had this hole as well.
> - Taking an element inside a loop without giving it back in that loop.
> - Giving back `w[q]` after `q` changed or was shadowed (now NK2108).
> 
> In the other direction, `p.w = […]` now gives back `p.w[0]`; that was wrongly refused before. Reading a different literal index or `w.len()` while the element is out still works.
> 
> **Checks:**
> - Three new tests failed on the old compiler and pass now.
> - 645 related tests pass at both settings, and all packages check without errors.
> - Pre-push and the unproved-site check are green, clippy reports no errors, and `lower-std` is stable.
> 
> **Correct programs now refused:**
> - `for k in 0..<w.len() { store(w[k], all) }` followed by `w = []`. ADR-views-v5 D23 asks for the part back before the turn ends, and fields already worked this way.
> - Reading `w[i + 1]` while `w[i]` is out, because the compiler does not show that the two differ.
> 
> **Beyond the issue:** a text beside a `+` in a branch that leaves, such as `f() ?? return out + "x"`, is now judged only within that branch. Without this, my change would have added copies in `packages/logic`. One line there (`sv_rod_line`) now moves a text it used to copy.
> 
> **Still broken, not fixed.** Both leave a stand-in silently; here `store` keeps its text and `all` is the list it goes into:
> - **Give-back in a loop only under a condition:** the loop counts as giving the part back even if that branch never runs. This stores `k1,,`; I expected a refusal:
>   ```
>   for k in 0..<3 {
>       if k == 5 { p.s = "n" }
>       store(p.s, all)
>   }
>   p.s = "z"
>   ```
>   The likely place is `CheckRepeats::revives` in `check_state.nika`.
> - **Index changed through a `mut` parameter:** with `fn bump(mut q: i64) { q = q + 1 }`, this leaves `w[0]` empty where I expected NK2108:
>   ```
>   let mut q = 0
>   store(w[q], all)
>   bump(q)
>   w[q] = "x"
>   ```
>   `gives_it_back` in `check_takes.nika` only sees direct assignments to `q`.
