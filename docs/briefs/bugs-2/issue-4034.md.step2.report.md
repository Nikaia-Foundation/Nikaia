Result: done
Files: crates/nikaia-compiler/src/one_variant.nika crates/nikaia-compiler/src/lowered/one_variant.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/one_variant_short_forms_everywhere.nika tests/compiler/tests/one_variant_short_forms_everywhere.stdout
Commit: an enum of one variant is written by its type's name in a hole, a comptime, a race arm and a grammar too
Body: ov_expand walked function bodies but not the holes of an f-string, a comptime, the arms of async(race) and select, a grammar's rules and actions, and defaults, so ADR-347's short form drew NK1151 there. The walk reaches them all.
Part: #4034
Changelog: The short form of a one-variant enum (ADR-347) works in f-string holes, comptime values, async(race) arms, grammar rules and defaults (was NK1151)
Reviewed: 909aff2e87cb14863f3196717f00e208652af4865758d23b95470eb2f04b7e02
Pushed: local 0a04dee140262032a1cef54186aa968a698930eb
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
