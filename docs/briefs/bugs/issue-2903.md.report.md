Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/let_over_a_lent_part.nika tests/compiler/tests/let_over_a_lent_part.stdout tests/compiler/tests/let_moved_ref_parameter.stderr
Commit: check: a plain `let` over a non-text part of something lent is a view of it, not NK2106 (Part I 6.5)
Body: `fn show(v: ref Vec[(String, Bytes)]) throws { for w in v { let want = w.1; println(f"{want.len()}") } }` gave NK2106 "`w.1` is bound to `want` by a `let`, but `w` is only borrowed here" on HEAD 421cee19a; so did `let d = p.data` (p: ref P, data: Vec[i64]) of a ref parameter, of a `for` over a ref list, and of a `let q = p` over such an element. Part I 6.5 and ADR-views-v5 D5 (supervisor decision on #2903) make such a `let` a view. Traced cause: check_core_stmt_let lent a plain `let` over a lent place only for text (`a_lent_text_place`, #839), else handed the part over (NK2106). Fix: `over_a_lent_part` in check_core_stmt_let (no `mut`, no type, one name, not a choice, not text, a type that moves, a place of a lent parameter or of a lent let, not D23's `over_part`) binds the name as a lent let (`&w.1`). Kept afterwards (`all.push(d)`) it is NK1102, returned NK1104, both with a `.clone()` help, as a `let` over a local's field already is (#1997). Element reads (`let x = v[0]`) already worked.
Fixes: #2903
Tests: new let_over_a_lent_part (--both-settings green; on $NIKAIA_OLD it FAILED with the three NK2106); let_moved_ref_parameter.stderr re-recorded (NK2106 at the `let` -> NK1104 at `return k`, same `.clone()` advice); a first draft turned a_field_of_mut_self_bound_and_kept_without_a_give_back_is_refused red (the D23 take), gated on `over_part == 0`, green; pre-push all green incl. expectations (845 tests); lower-std fixpoint stable (third run changed nothing, rebuild compiled nothing)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `let` over a part of something lent is a view - `let want = w.1` in a `for` over a `ref` list, or `let d = p.data` of a `ref` parameter, now reads the part in place instead of being refused with NK2106; kept or returned it asks for `.clone()` (NK1102, NK1104).
Issue: complete
Friction: `nikaia fmt` on check_core_stmt.nika also rewrapped five HEAD hunks (check_core_place_params, check_core_params_turn) that are not in fmt's style; I dropped them from my commit, so that file still is not fmt-clean on develop
Disk freed: none (target/nikaia-project-tests 1.6G, / 7.4G free, no new entry over 100 MB)
Reviewed: af5660feda994986c926d20995a1a6bd229c79cd85b9206cc15051fb70870e7f
Pushed: local e8c91d5dd92bbc19c4a4e0c587a4e7bb57095613
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
