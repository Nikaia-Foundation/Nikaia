Result: done
Files: crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs
Commit: bounds walk: a one-sided `a & m` leaves an element read to its range, so a byte masked by a parameter is proved again
Body: 57144cc let a `&` with one side read bound the result by that side alone; where the other side was an element read (`data[0] as i64`, no term) the mask parameter became the only bound and shadowed the range route, which had proved `table[(data[0] as i64) & mask]` (a_u32_built_from_bytes_keeps_its_range, 15 -> 14 proved). An element-read null side now returns null as before.
Pushed: local 7144a0884d7eb032bc88734d5a538ff120f7830f
Tests: a_u32_built_from_bytes_keeps_its_range and a_mask_by_a_term_bounds_the_let_it_names ok both settings; all 47 tests matching `bounds` ok; lower-std fixpoint
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none
Reviewed: fa19f30342aafd4c527acae799958b13631e8c022866c389db8eb364c44294b8
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
