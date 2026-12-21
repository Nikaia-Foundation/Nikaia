Result: done
Files: crates/nikaia-compiler/src/check_simd.nika crates/nikaia-compiler/src/lowered/check_simd.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/simd_lookup_mut_rests_on_another.nika tests/compiler/tests/simd_lookup_mut_rests_on_another.stdout tests/compiler/tests/simd_lookup_mut_rests_on_an_unbound.nika tests/compiler/tests/simd_lookup_mut_rests_on_an_unbound.stderr
Commit: check_simd: a let-mut byte vector assigned a lookup from another let-mut vector keeps its bound, resting on that one's (ADR-377 D10)
Body: `first = flip.lookup(first)`, both `let mut` vectors proved below 16, was NK1298 at the assignment: `lanes_assigned` refused a value resting on any other `let mut` vector than those its `let` rested on, though D10 (extension of 2026-12-20) asks only that every assigned value be proved. `lanes_of_a_mut` now adds the other `let mut` vectors its assigned values rest on to the binding's `lanes_rests`, so the assignment is kept and a lookup by the binding is still refused where one of those loses its bound (`lanes_settled`). Test simd_lookup_mut_rests_on_another failed before (NK1298 at 16:9), passes now; simd_lookup_mut_rests_on_an_unbound (the other vector assigned an unproved value: both lookups NK1298) holds before and after. Needed by fannkuch-redux speed.nika's C #6 flip (#4417).
Part: #4417
Changelog: A `let mut` byte vector assigned a lookup from another `let mut` vector (`first = flip.lookup(first)`) keeps its lane bound where that one keeps its own, so it indexes a `lookup` with no mask (ADR-377 D10).
Reviewed: cde7bfc471f902e653b92feef58495872669418238564fca1642d5fc4645fc2e
Pushed: local f224ef7731f50d019461f3c655f0bad909e80fa1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
