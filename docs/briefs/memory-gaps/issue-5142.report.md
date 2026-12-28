Result: done
Tests: `nikaia test --known --filter a_text_a_with_moved_is_not_read_again` passed and moved it into `tests/compiler/tests/`; both new tests and the moved one fail on the old compiler (3e5bbd87f1) with NK1343; 59 related tests at `--both-settings` 59 passed, 0 failed; the 73 tests expecting NK2105/NK2106, at one setting, 73 passed, 0 failed; `text_tiers::` 56 passed, 0 failed
Gate: green
Deviation: beyond the listed cases, a `with` over a list element now gives NK1131, and one over an `immutable` operand whose text would move gives NK1331 (accepted before), both as the literal does; handle and function-value fields of an operand read again are duplicated in the lowering, as the written-out field is (ADR-312 D1); `a_read_at` in `check_reads.nika` now finds the binding by the path's first segment, because `v with { text: v.b }` was not refused without it
Found: a block as the operand of `with` moves the name unnoticed: `let w = { a } with { n: 2 }`, then reading `a.text`, ends in "error[NK1343]: Internal compiler error." with "Rustc output: borrow of moved value: `a`."
Found: a choice as the operand of `with` does the same: `let w = (if a.n == 1 { a } else { b }) with { n: 2 }`, then reading `a.text`, ends in NK1343 with "Rustc output: borrow of moved value: `a`."
Found: `fn f(mut b: Row) { b = b with { n: 7 } }` ends in NK1343 with "Rustc output: mismatched types."; `b = Row { text: b.text, n: 7 }` works
Found: `println(f"{b.text} {eat(b)}")` with `fn eat(keep r: Row) -> i64` ends in NK1343 with "Rustc output: cannot move out of `b` because it is borrowed."; no `with` is involved
Found: a refusal that is too strict: `all.push(b.text)`, then `let w = b with { text: f"q{1}" }`, gives "error[NK2105]: You're using `b`, but `b.text` was passed to `push`, which keeps it.", though `text` is the field being replaced
Found: `nikaia fmt` would reformat committed lines I did not write: `check_facts.nika` about 2570, `check_takes.nika` about 749 and 4541, `emit_core_places.nika` about 592
Needs: none
Changelog: Using a value again after `with` moved one of its fields is now refused with NK2105 and the copy to write, instead of ending in an internal compiler error.
Issue: complete
Owner: none
Comment: none
Friction: the `v with { text: v.b }` case needed a second full build, because the first one registered the read under `v.b` without a binding and I had not noticed; the pre-push check then repeated the warnings run I had already done by hand
Pushed: local 6502ed5a495bf05eb35c6e07b30e5f4d18bea326
Commit: A `with` hands over the fields it takes from its operand (Fixes #5142)
Files: crates/nikaia-compiler/src/ast.nika crates/nikaia-compiler/src/check_core_places.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/check_reads.nika crates/nikaia-compiler/src/check_takes.nika crates/nikaia-compiler/src/emit_core_places.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/ast.rs crates/nikaia-compiler/src/lowered/check_core_places.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/check_reads.rs crates/nikaia-compiler/src/lowered/check_takes.rs crates/nikaia-compiler/src/lowered/emit_core_places.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_field_a_with_does_not_name_is_taken_from_its_operand.nika tests/compiler/tests/a_field_a_with_does_not_name_is_taken_from_its_operand.stderr tests/compiler/tests/a_text_a_with_moved_is_not_read_again.nika tests/compiler/tests/a_text_a_with_moved_is_not_read_again.stderr tests/compiler/tests/a_with_leaves_its_operand_what_it_did_not_take.nika tests/compiler/tests/a_with_leaves_its_operand_what_it_did_not_take.stdout

> **Reading a text that `with` moved out of its operand (#5142) is fixed**, in one local commit, `6502ed5a49` (`Fixes #5142`). Nothing on the *To build* list is left, and nothing stopped me.
> 
> **What works now**
> - A `with` now hands over every field it doesn't name and that doesn't copy, just as `field: operand.field` would.
> - The issue's probe is refused with NK2105 at the second use, and the help says to write `b.text.clone()`.
> - **Also refused with NK2105:**
>   - `v with { text: v.b }`
>   - `eat(b)` afterwards
>   - a field of a struct type
>   - a part as the operand (`o.row with …`)
>   - a `with` in a loop over a value declared outside it
> - **Still accepted:**
>   - an operand whose unnamed fields all copy
>   - reading the operand's named field afterwards
>   - `b = b with { n: 1 }` in a loop
> 
> **How I checked it**
> - `nikaia test --known` moved `a_text_a_with_moved_is_not_read_again` into `tests/compiler/tests/`.
> - I added two tests: `a_field_a_with_does_not_name_is_taken_from_its_operand` (refused cases) and `a_with_leaves_its_operand_what_it_did_not_take` (accepted cases).
> - All three fail with NK1343 on the old compiler.
> - 59 related tests, mostly ones using `with`, pass at both settings. So do the 73 tests that expect NK2105 or NK2106, at one setting.
> - `text_tiers::` (56), clippy and the pre-push check are green.
> 
> **What goes beyond the issue**
> - **List elements:** `rows[0] with { n: 9 }` now gives NK1131, as the literal does.
> - **Immutable operands:** an `immutable` operand whose text would be moved out now gives NK1331, as the literal does. The old compiler accepted this, so existing code may need a `.clone()`.
> - **Shared handles and function values:** if the operand is read again, these fields are now duplicated, as in the written-out form. They ended in NK1343 before.
> - **Reads of a field path:** `a_read_at` looked up the binding by the whole path (`v.b`) and never found it. It now uses the first segment. `v with { text: v.b }` needed this.
> 
> **Found, not touched**
> 
> In the first four, the checker accepts the code and it then ends in NK1343:
> - Found: a block as the operand moves the name unnoticed: `let w = { a } with { n: 2 }`, then reading `a.text`.
> - Found: the same with a choice: `let w = (if a.n == 1 { a } else { b }) with { n: 2 }`, then reading `a.text`.
> - Found: `fn f(mut b: Row) { b = b with { n: 7 } }` gives "mismatched types". `b = Row { text: b.text, n: 7 }` works.
> - Found: `println(f"{b.text} {eat(b)}")` with `fn eat(keep r: Row)` gives "cannot move out of `b` because it is borrowed". It happens without any `with`.
> - Found: one refusal is too strict. After `all.push(b.text)`, `let w = b with { text: f"q{1}" }` gives NK2105 for `b`, although the missing field is the one being replaced.
> - Found: `nikaia fmt` would reformat lines I didn't write in `check_facts.nika` (about 2570), `check_takes.nika` (about 749 and 4541) and `emit_core_places.nika` (about 592). I left them as they are.
