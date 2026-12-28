Result: done
Files: tests/compiler/tests/pieces_of_a_lent_text_pushed_into_a_mut_list_parameter_from_a_callers_loop.nika tests/compiler/tests/pieces_of_a_lent_text_pushed_into_a_mut_list_parameter_from_a_callers_loop.stdout
Commit: Pieces of a lent text pushed into a mut list parameter from a caller's loop: a test pins it (ADR-views-v4 D32)
Body: The Found's probe already runs on develop (HEAD 05a4c5dc7 and the kept binaries of 13a7f74c2 and fb6860b08): `put(w, out)` over `[make("abc x"), make("def y")]` lowers to `let words = ...; let mut out: Vec<&str> = vec![]; for w in words.iter() { put(w, &mut out); }` with no rebind of `words`, and prints `x` for out[1] (out is [abc, x, def, y]; the Found's expected `def` is out[2]); the `E { v: w }` form prints `def` for out[2]. Suspected fix, not bisected (no binary older than 13a7f74c2 is kept and a build of an old commit needs a second target): "A list of text is not bound again after a let of an open number (#490's rebind), and the lowered set for D32" (a54a33658, check_core_a_binding_naming in check_core_stmt.nika), whose message names this exact rustc error. The new test pins both shapes (Vec[String] and Vec[E], split in the callee) and expects `4 x def` / `4 ghi w`.
Fixes: #2480
Tests: new test passes on $NIKAIA_OLD (05a4c5dc7) with `nikaia test --both-settings --filter`; fails-before not shown: no kept binary predates the fix; pre-push green
Gate: green
Deviation: fails-before run not done: no binary older than the fix is kept, and the run may not build an old commit in a second target
Found: none
Needs: none
Changelog: none
Issue: wrong I5: the Found's expected output `def` for `println(out[1])` is wrong, out holds [abc, x, def, y] so out[1] is `x`
Friction: none
Disk freed: none (target/nikaia-project-tests 3.0G, / 8.5G free, no new entry over 100 MB)
Reviewed: 7003206766198e51d27802267b229311bf66ad698ff1aba3546113918795ca06
Pushed: local 5dc263b49d27382471ae5a3db9820fdede42d65c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-28: auto-accepted (Result/Deviation as written)
