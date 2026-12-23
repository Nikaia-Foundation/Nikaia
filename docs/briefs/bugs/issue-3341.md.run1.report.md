Result: blocked
Pushed: none
Tests: probe on target/fast/nikaia built at HEAD 4d58a1c2 (no compiler commit since): `struct P {\n\ta: i64,\n\ta: String,\n}\n\nfn main() throws {\n\tlet p = P { a: 1 }\n\tprintln(f"{p.a}")\n}` gives `Checked` exit 0 under --check, and under run NK1343 `Rustc output: field `a` specified more than once.` exit 101; nothing built
Gate: green
Deviation: none
Found: none
Needs: supervisor decision: an NK code block reserved for #3341 (the 2026-12-06 comment decides a new code "from the block the building lane's supervisor reserves", but neither the issue nor the brief names a code or block; docs/builder-facts.md Core: a brief that needs a new NK code without a reserved one is blocked at once)
Changelog: none
Issue: broke I9: the decision comment orders a new NK code but no code was reserved, so the issue is not buildable as written
Owner: none
Comment: #3341 Still reproduces on develop 4d58a1c2 (check exit 0, run NK1343 "field `a` specified more than once"). Blocked only on the reserved NK code; the check goes beside NK1172 `a_field_written_twice` (check_buildtime.nika) for struct and enum-variant declarations.
Friction: none
Disk freed: none
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Needs: #3524
