Result: partial: the issue's exact probe (string literals in a list literal) still fails, through a separate text-tier defect filed as the Found below; the copied-part shape with owned text is fixed
Files: crates/nikaia-std/src/compiler/keeps.nika crates/nikaia-std/src/compiler/lowered/keeps.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_copied_part_of_a_tuple_parameter_keeps_nothing.nika tests/compiler/tests/a_copied_part_of_a_tuple_parameter_keeps_nothing.stdout
Commit: A tuple parameter's parts are its fields in the keep pass: handing back a part that copies (`return site.0`) keeps nothing of the tuple
Body: keeps.nika `keeps_uses_of` gave only struct parameters a field table, so `a_field_that_copies` read a tuple parameter's `site.0` as unknown and kept `site`. So `fn first(site: (int, String, int)) -> int { return site.0 }` lowered by value: `first(t); first(t)` drew NK2105, and `xs.sort_by_key(first)` was rustc NK1343 (`fn((_, Text, _))` where `fn(&(_, Text, _))` is wanted). Now each part gets a field by position, so the parameter is lent (`first(site: &(i64, String, i64))`), as `return site.n` of a struct already was. Before: the new test drew NK2105 twice on $NIKAIA_OLD; after: it prints `5 5 a` / `b true`.
Part: #2444
Pushed: local f290348a4b0b3b8fc831b3e01578d29e1620ad8e
Tests: new test a_copied_part_of_a_tuple_parameter_keeps_nothing green --both-settings, failed on $NIKAIA_OLD (NK2105 x2); tests/compiler --filter tuple 68 ok, --filter keep 132 ok; it keeps:: 33 ok; lower-std fixpoint (2nd run changed nothing besides my keeps.rs/lowered.rs); clippy nikaia-std --features compiler clean; pre-push green
Gate: green
Deviation: none
Found: `fn first(site: (int, String, int)) -> int sync { return site.0 }` + `fn main() throws { let mut t: Vec[(int, String, int)] = [(5, "a", 1), (2, "b", 3)]; t.sort_by_key(first); let at = t.binary_search_by_key(5, first); println(f"{t.len()} {at ?? -1}") }` on HEAD+this fix gives NK1343 "Expected reference `&(_, nikaia_std::block::Text, _)` found reference `&&(_, &'static str, _)`" (the lowering is `let mut t: Vec<(i64, &'static str, i64)> = vec![...]; t.sort_by_key(|__nikaia_a0| first(&__nikaia_a0))`), should print `2 1` as the same program with the strings made by a `fn make` with `push_str` does; suspected text_tiers.nika: the list literal's text parts are tiered to `&'static str` although the list is handed to a named function value whose parameter holds an owned `String` (check: `nikaia check --tethers` on the probe, then trace where the tier pass reads named fn values)
Found: `fn klen(x: String) -> int sync { return x.len() }` + `fn make(s: String) -> String { let mut g = String(); g.push_str(s); return g }` + `fn main() throws { let mut t: Vec[String] = []; t.push(make("abc")); t.push(make("b")); t.sort_by_key(klen); println(f"{t[0]}") }` gives NK1343 "Expected function signature `for<'a> fn(&'a nikaia_std::block::Text) -> _` found function signature `fn(&str) -> _`" (lowered `t.sort_by_key(klen)` bare), should print `b` as `t.sort_by_key(fn(s) { s.len() })` does; suspected emit_core_args.nika `emit_arg_lent_params`: a text parameter lent as `&str` at a `fn(ref T)` slot with `T = String` counts as matching (both lend), so no closure is written around the name (check: the same with `xs: Vec[Site]` of a struct passes bare and compiles)
Needs: none
Changelog: A function that hands back a number out of its tuple parameter (`return site.0`) now only borrows the tuple: the caller can use the tuple again, and the function can be handed to `sort_by_key` and `binary_search_by_key`.
Issue: wrong I7: the suspected `emit_arg_lent_params` case 2 (`*a0`) was not the cause; HEAD wrote no closure at all, because keeps.nika `keeps_uses_of` built no field table for a tuple parameter, so `return site.0` kept the tuple and `first` was lowered by value; the issue's probe with literal strings also hits a separate text-tier defect
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 2.9G, / 9.0G free, no new entry over 100 MB)
Reviewed: 615bc000c524d28c912ea2795f4a5d68fb6c93842280bfe57e549ed83ac51c44
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-22: accepted partial; the remaining probe fails through the Founds filed as #2771 and #2772 (queued); #2444 stays open until they are fixed.
