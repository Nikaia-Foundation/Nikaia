Result: done
Files: crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/either_text_tuple_return.nika tests/compiler/tests/either_text_tuple_return.stdout
Commit: text tiers: a tuple copied or taken apart keeps the tier its source hands back
Body: Cause traced in the text-tier pass (text_tiers.nika), not the emitter: a callee's tuple result holding a view of its parameter beside text of its own is mixed (EitherText) by design, and callers link to it when the tuple comes whole (`kept.push(p)`), but `flow_tuple_parts` found no source for `x.clone()` or `list[i]` (source_of saw neither), and `tier_let` left the names of `let (a, b) = pair(..)` unbound (text of their own) when the tuple was mixed. New `tuple_read` follows `.clone()`, `list[i]` and tuple fields to the declared tuple with its path (via `part_root`); `flow_tuple_parts` links through it, and a tuple `let` binds each text part with the kinds its position holds. The issue's `.to_string()` form is now NK1301 (refused before rustc), so the test uses the bare view; that form failed the same way.
Fixes: #1311
Tests: new tests/compiler/tests/either_text_tuple_return (issue probe, `.clone()` of a tuple local and of a typed one, `let (a, b)` of a call) failed on the unfixed binary (three NK1343 rustc errors at the pushes), passes now with --both-settings; `nikaia test --both-settings --filter tuple` 64 ok, `--filter either` and `--filter text_tier` ok, `cargo test -p nikaia --test it -- text_tiers::` ok; lower-std fixpoint clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a tuple of text a function hands back with a view of its parameter beside text of its own, copied by a caller (`t.clone()`, `pairs[i].clone()`) or taken apart (`let (a, b) = f(x)`), no longer fails in rustc with EitherText tuples.
Issue: wrong I7: the cause is not the emitter or `.to_string()` (now refused as NK1301) but the text-tier pass losing the link to the callee's mixed tuple at `.clone()`, `list[i]` and a tuple `let`; broke I5: the probe's `fn main()` prints without `throws` (NK2605 today)
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 378M, one new entry rlib/df8bcfe6 378M; / 21G free)
Reviewed: f5a21193582a7d9c942ac2d31bbf2d4472b699645376f12aa855f197d8ac2abd
Pushed: local 3a1e8efcf28552b0571b7767b8c841da06cc99ce
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
