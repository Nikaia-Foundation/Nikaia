Result: done
Files: crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/text_of_a_lent_element_handed_to_a_keeper_is_refused.nika tests/compiler/tests/text_of_a_lent_element_handed_to_a_keeper_is_refused.stderr tests/compiler/tests/known/text_of_a_lent_element_handed_to_a_keeper_is_refused.nika tests/compiler/tests/known/text_of_a_lent_element_handed_to_a_keeper_is_refused.stderr
Commit: Text of an element of a lent list handed to a keeper is NK1131, not a rustc error
Fixes: #3687
Changelog: Text read out of an element of a borrowed list and handed to a parameter that keeps it (`s.push(path[0])`, `put(b, path[0])`, `s.push(path[0].n)`) is refused with NK1131, as a struct element is, instead of reaching rustc as NK1343.
Reviewed: 2c22510b23bcfea92f5754873097b670c23fa82c01566cb3d8a88bbce1218de2
Pushed: local fc68f74ce58cc2cabc45028ea90108f0eb51eb32
Body: check_core_a_lent_place_given_away (check_core_leaves.nika) exempted all text from NK1131; now text of an element of a lent list, or a field of one (`v[0].u`), passed to a parameter the callee keeps (`keeps`) is refused like a struct element. Text a callee only reads stays lent (ADR-text-representation-v2 D5; probe `r(path[0])`, `contains(path[0])`, `f"{path[0]}"` still prints `a1`/`4`). Expected NK1131, not a view: the neighbours `let x = path[0]; s.push(x)` (NK1102) and `s.push(h.n)` (NK2106) are already refused, and D13 keeps the refusal where the walk makes no view. Before the fix the issue's probe gave NK1343 "cannot move out of a shared reference" (`$NIKAIA_OLD`), now NK1131 "You can't give away `path[…]` here: `path` is only borrowed." Known-defect test committed first, moved by `nikaia test --known`.
Tests: known test text_of_a_lent_element_handed_to_a_keeper_is_refused failed on $NIKAIA_OLD (4x NK1343 at lines 12, 18, 24, 30), passes now; nikaia test --filter lent (200 ok), --filter element (141 ok); lower-std fixpoint clean (lowered.rs digest stable); pre-push green, expectations green (970 tests); no Rust changed beyond lowered output.
Gate: green
Deviation: none
Found: `fn j(path: ref Vec[P]) -> i64 sync { let mut s = []; s.push(path[0]); return s.len() }` with `struct P { n: String }` (and the same with `ref Vec[String]`) gives NK1343 "cannot move out of a shared reference" today; it should give NK1131 as the typed `let mut s: Vec[P] = []` does (Part I ownership: an element of a lent list is not the callee's to give away); suspected: check_core_args.nika's guard `!expected[at].is_open()` before `check_core_a_lent_place_passed` skips an argument whose wanted element type is still open; settle by tracing that guard on this probe
Found: `struct W { p: P }` + `fn j(path: ref Vec[P]) -> String sync { let w = W { p: path[0] }; return w.p.n }` (and `struct W { n: String }` with `W { n: path[0] }` out of `ref Vec[String]`) gives NK1343 "cannot move out of a shared reference" today; it should give NK1131 as `s.push(path[0])` does (Part I ownership); suspected: no struct-literal field site calls check_core_a_lent_place_given_away (check_core_leaves.nika), cause unknown beyond that
Found: `fn j(path: ref Vec[String]) -> String sync { let mut s: Vec[String] = []; let x = path.first() ?? return ""; s.push(x); return s.join(" ") }` (and `s.push(path.first() ?? return "")`) gives NK1343 "mismatched types" today; it should give NK1102 as `let x = path[0]; s.push(x)` does (a view of a `String` where one of its own is wanted); cause unknown, suspected: the `??`-unwrapped element read is not typed a view at the push argument (check_core_args.nika)
Needs: none
Issue: wrong I7: the `text` exemption was the cause, but dropping it whole would also refuse text a callee only reads (D5) and double-report a borrowed `h.n` (NK2106); the fix limits it to an element passed to a keeper
Owner: none
Comment: none
Friction: `nikaia test --filter NAME --bless` wrote no `.stderr` for a new refusal test until an empty `NAME.stderr` existed
Disk freed: none; target/nikaia-project-tests 756M, / 43G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
