Result: done
Files: crates/nikaia-compiler/src/check_exprs.nika crates/nikaia-compiler/src/lowered/check_exprs.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_text_position_has_no_text_of_its_own.nika tests/compiler/tests/a_text_position_has_no_text_of_its_own.stderr
Commit: An `f"…"` hole or a print of a `text::Pos` is refused with NK1201, which names `p.bytes()` and `p.scalars()`
Body: Reproduced on develop 97d269e36 (fresh target/fast): `use std::text` + `let q = "hello".end()` + `println(f"{q}")` (and `println(q)`, and `p:here ... -> { println(f"{p}") catch {} ... }` in a grammar action) gave NK1343 `Pos doesn't implement std::fmt::Display`. Traced: `a_value_with_no_text_in_a_hole` (check_exprs.nika) leaves every `std` type named with `::` alone, and text::Pos has no Display on purpose (ADR-text-positions-v3 D11: a position is read only as a number in a unit it names). Now both an f-string hole and a print call of a `text::Pos` draw NK1201 with help `{p.bytes()}` / `{p.scalars()}`; `{p:?}` still prints `Pos(5)`. The commit also carries `nikaia fmt`'s reflow of three multi-line conditions in check_exprs.nika (whitespace only; splitting it out would have needed a lowering of its own).
Fixes: #3486
Tests: new tests/compiler/tests/a_text_position_has_no_text_of_its_own (.stderr, three NK1201s) green --both-settings, FAILED on $NIKAIA_OLD (97d269e36, which accepted it); nikaia test --filter hole 45/45, --filter print 30/30; lower-std cycle clean (only lowered/check_exprs.rs and lowered.rs moved); pre-push all green, expectations 900 tests green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An `f"…"` hole or a print of a `text::Pos` is refused (NK1201) and names `p.bytes()` and `p.scalars()`; before, rustc refused the generated code (NK1343).
Issue: complete
Friction: none
Disk freed: none (cache 2.0G, 6.0G free)
Reviewed: 3823bb860b07d548618a13d42ebdc0c7ffa64d1d55744c5c554a16048dd579b5
Pushed: local a3d38f4ecb96c11432efa1f4625d7f981e19af12
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
