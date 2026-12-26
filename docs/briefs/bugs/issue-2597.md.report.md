Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_flow.nika crates/nikaia-std/src/compiler/check_takes.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_flow.rs crates/nikaia-std/src/compiler/lowered/check_takes.rs tests/compiler/tests/a_tuple_a_lending_walk_hands_is_only_borrowed.nika tests/compiler/tests/a_tuple_a_lending_walk_hands_is_only_borrowed.stderr
Commit: check: a tuple a lending walk hands a `for` is only borrowed, a part given to `??` or a keeper is NK2106 (#2597)
Body: A `for` over `.iter()` (or a walk in `lent_walks`, each side of `zip`, the item of `enumerate`) records its tuple binding in the new `flow.walk_lent_tuples`; `hands_over_path_of` refuses a part of it handed over (NK2106), and a `let` over such a part is a lent let (`let want = wanted.1` in project_tests.nika keeps working). `local.lent` is left as it was, because setting it refused that let.
Fixes: #2597
Tests: new a_tuple_a_lending_walk_hands_is_only_borrowed (.iter, enumerate, zip) passes --both-settings; on the unfixed compiler ($NIKAIA_OLD) check accepted it and run gave NK1343 (E0507); tests/compiler filters let_lent, borrowed, tuple, iter_, walk all ok; lower-std fixpoint clean; pre-push green
Gate: green
Deviation: none
Found: `fn f(v: ref Vec[(String, Bytes?)]) throws { for (s, b) in v.iter() { println(f"{size(b ?? Bytes([]))}") } }` (and the same over `for (s, b) in v`) gives NK1343 on HEAD, rustc "the trait bound `nikaia_std::bytes::Bytes: Into<_>` is not satisfied"; it should either run or be refused with NK2106 like `p.1 ?? ...` (Part I 6.5, a borrowed part is not given away); cause unknown
Found: `fn show(v: ref Vec[(String, Bytes)]) throws { for w in v { let want = w.1; println(f"{want.len()}") } }` gives NK2106 "`w.1` is bound to `want` by a `let`" on HEAD; Part I 6.5 says a `let` over a place is a view of it where the value would otherwise move, but #839 reads a borrowed field in place only as text; suspected gate check_core_stmt_element_view / read_viewed returning 0 for non-text in check_core_stmt_let; no decision yet
Needs: none
Changelog: Fixed: a part of a tuple that `for p in v.iter()` (also through `enumerate` and `zip`) walks, handed to `??` or to a keeper, is now refused with NK2106 instead of failing in rustc (NK1343).
Issue: complete; I7 cause confirmed (the `.iter()` binding was not lent, so a tuple, which has no view type, counted as owned)
Owner: none
Comment: none
Friction: `nikaia test --filter X --bless` in tests/compiler printed the refusal but wrote no .stderr for a new refusal test; I wrote it from `nikaia check` output
Disk freed: none (target/nikaia-project-tests absent, / 16G free of 252G, no new cache entry over 100 MB)
Reviewed: cee71b444424cd13f16b1573af01d162e074da97ad847ac0b3aeb4965f523268
Pushed: local ed4bcf75e8046a10f11d33e963fb4c463a4feb09
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
