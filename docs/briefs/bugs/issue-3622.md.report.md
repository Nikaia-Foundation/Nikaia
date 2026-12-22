Result: done
Files: tests/compiler/tests/a_raw_read_as_a_statement_drops_the_value.nika tests/compiler/tests/a_raw_read_as_a_statement_drops_the_value.stdout
Commit: tests: a raw read as the last statement of an unsafe block drops the value (ADR-pointers-v1 D13)
Body: The issue's probe already compiles on HEAD (80893312f): `unsafe { p.read() }` as a unit function's last statement lowers to `unsafe { p.read() };`, also in a method, a generic fn, a sync fn, under an if and after a let. The test pins it. The test with a cleanup type found a second defect, fixed in its own commit ("A type with a cleanup named as a call's type argument is held in its Cleaned..."): `raw::alloc[Noted]` and `none_of[Noted]()` wrote `::<Noted>` while every other place writes `CleanedSend<Noted>` (NK1343); emit_core_args.nika now routes a bare type-argument name through `type_argument_named`.
Fixes: #3622
Pushed: local 3e3e8fd842d2a8dce261cf2dfefb5368601db542
Tests: a_raw_read_as_a_statement_drops_the_value and a_type_argument_with_a_cleanup_is_held_as_its_value pass --both-settings; the second fails on $NIKAIA_OLD (NK1343 CleanedSend<Noted> vs Noted), the first passes there too (already fixed before this run); clippy -p nikaia-compiler clean; pre-push green (expectations 947 tests); lower-std fixpoint clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a type with a cleanup named as a call's type argument (`f[Res]()`, `raw::alloc[Res](n)`) builds; a raw read as the last statement of an unsafe block drops the value (pinned by a test).
Issue: wrong I5: the probe compiles on develop 80893312f (`fn drop_it(p: raw::PointerMut[String]) { unsafe { p.read() } }` lowers to `unsafe { p.read() };`), so the defect was fixed by an unnamed commit between 4ad6aa9bfc and HEAD
Owner: none
Comment: none
Friction: none
Disk freed: none
Reviewed: e7b6c7740a5c003cb35bab13b5db36bc6ba97b283c18a730f9f8d19bd53897cd
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
