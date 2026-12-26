Result: done
Files: crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/check_function.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/lowered/check_function.rs tests/compiler/tests/option_element_lent_from_ref_self.nika tests/compiler/tests/option_element_lent_from_ref_self.stdout
Commit: An element of a list of T? lent into a ref T? result is the option of a view
Body: check_core_returns and check_function_tail_checks took only a field (`self.o`) as a `T?` place lent into a `ref T?` result, written `.as_ref()` (#1486); a list element (`self.slots[i]`) is one too now, keeping its lend (the `&` that cancels the element's `*`) and adding `.as_ref()`. A map's read is left out (`map_indices`): it is the `Option<&V>` already. The predicate check_core_a_field is replaced by check_core_a_part_read / check_core_an_element_read.
Fixes: #3655
Tests: new tests/compiler/tests/option_element_lent_from_ref_self (generic K? by return and as last value, a struct Named? element) passes --both-settings and failed on HEAD's binary ($NIKAIA_OLD) with 3 NK1343; --filter lent 199/199 ok (incl. new), --filter option 114 ok, --filter element 140 ok; lower-std fixpoint clean
Gate: green
Deviation: none
Found: `struct N { slots: Vec[String?] }` `impl N { fn at(ref self, i: i64) -> String? { return self.slots[i] } }` (any main calling it, `nikaia run`, built from HEAD with this fix) gives NK1343 "cannot move out of a shared reference" (lowered `-> Option<String> { *(&self.slots[..]) }`); the field twin `struct N { slot: String? }` `fn at(ref self) -> String? { return self.slot }` is refused by the checker with NK1131 "You can't give away `self.slot` here: this method only borrows `self`", and the element should get the same NK1131 (or be lent as a view as `-> String` from `Vec[String]` is, which works); the free fn `fn at(v: ref Vec[String?], i: i64) -> String? { return v[i] }` gives the same NK1343; suspected: check_core_a_field_of_a_lent_place_handed_back in check_core_leaves.nika does not see an element read of a text option; no decision yet on refuse vs lend
Needs: none
Changelog: An element of a `Vec[T?]` handed back from a `ref self` method into a `T?` result now compiles as the option of a view of it, as a field does.
Issue: complete
Friction: the cycle-1 binary mis-lowered the compiler's own map reads (`functions[key]`), so the next lower-std wrote lowered files rustc refused; a bootstrap round with $NIKAIA_OLD lower-std was needed
Disk freed: none (target/nikaia-project-tests 765M, / 43G free, no new entry over 100 MB)
Reviewed: 112c7ca8c434a94bf4ea66f76ce1cd827bd50c1d757df9edd3c7e23267852286
Pushed: local 1c9b2e119bfb83d540bfc1fe8c714f103ebaa67c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
