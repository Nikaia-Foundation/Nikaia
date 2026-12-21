Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_list_filled_with_views_ends_before_its_source_changes.nika tests/compiler/tests/a_list_filled_with_views_ends_before_its_source_changes.stdout
Commit: A list filled with views by pushes, or a literal list of structs with a text field, ends at its last use
Body: Cause traced, as the issue says: `check_core_view_lists_end` (check_core_stmt.nika) dropped only a `Vec[ref T]` at its last use, and took the list's sources only from its `let` value, never from later `push`es. A block `List` has no `#[may_dangle]`, so the list held its source borrowed until the scope ended (ADR-views-v4 D9). Fix: (1) sources now also include the names in the arguments of method calls on the list (`check_core_list_filled_from`). (2) A list bound from a list literal (`check_core_a_fresh_list`) whose element may lower to a view (text, a tuple with text, a struct with a text or view field, `check_core_a_list_of_lent_parts`) is dropped too, but only where no statement reads it into something that outlives it (`check_core_list_read_into_another`) and the last use is a call or a non-block `let` (`check_core_stmt_a_plain_one`; an `if` that moves it in its body would read a moved value). A first, wider version added drops in 66 lowered files and broke `check_core_expr.rs` (E0382 on `extend(fails)` inside an `if`). The final rule changes no lowered file except check_core_stmt.rs itself. The issue's probe now prints `abc def`; so do `Vec[String]` and `Vec[ref String]` filled by push, and `let es = [E { v: ns[0].raw }]`.
Fixes: #3319
Pushed: local f8267e4a23e241f2c86a1cd1c64cf85fcb0b2262
Tests: new tests/compiler/tests/a_list_filled_with_views_ends_before_its_source_changes (--both-settings ok; on $NIKAIA_OLD f32c4e5fc its four list shapes each fail with NK1343 "cannot borrow `ns` as mutable"); --filter list_of_views 14 ok, view_list 4 ok; lower-std fixpoint stable (lowered.rs digest unchanged on the second run); cargo clippy -p nikaia-std --features compiler -D warnings clean; pre-push green
Gate: green
Deviation: none
Found: a tuple holding a text field read from a list element, pushed into a list, moves the text out of the element instead of lending or cloning it: `struct N { raw: String }` `fn make() -> String { let mut s = String(); s.push_str("abc def"); return s }` `fn main() throws { let ns = [N { raw: make() }]; let mut es: Vec[(i64, String)] = []; es.push((1, ns[0].raw)); println(es[0].1) }` gives NK1343 "cannot move out of a shared reference" (HEAD f32c4e5fc and this run's build; lowered `es.push((1, unsafe { proven::read(&ns, 0) }.raw))`), and should print `abc def` (the same push of `E { v: ns[0].raw }` or of `ns[0].raw` alone works); suspected: the tuple-part lending in text_tiers.nika (one text kind per tuple literal, #2756), check by `nikaia check --tethers` on the probe
Needs: none
Changelog: A list filled with views by `push`, or a literal list of structs with a text field, now ends at its last use, so what it views can be changed afterwards instead of drawing NK1343 (#3319).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 1.8G; / 5.5G free; no new cache entry over 100 MB)
Reviewed: b48024d1a8580dcbb6760cd71a86d884c11395d69cfa3cecb73aa88b0ba9f235
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
