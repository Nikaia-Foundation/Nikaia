Result: done
Files: crates/nikaia/src/comptime_run.rs
Commit: A private @stream grammar of a package with its own item type builds in a build-time program
Part: #5073
Body: A build-time program nests each package it reaches in a module, where the private item type of a private `@stream` grammar stands in the public interface `grammar!` writes: rustc E0446, shown as NK1178. The units of a package are now lowered there with the existing setting that writes every item `pub` (ADR-403 D4). One condition in the Rust host `emit_unit`, no new function.
Tests: the shape has no program of its own; `comptime_grammar_cuts_its_end` and `a_dsl_block_whose_grammar_repeats_a_rule_is_parsed_at_build_time` fail with NK1178 without this change once the fixture `stream_beside.nika` of the next commit is in the test package, and pass with it
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `comptime` value builds when a package it reaches has a private `@stream` grammar with a private item type | It was refused with NK1178 around rustc's E0446.
Issue: complete
Friction: none
Reviewed: 802e769e03579bcee0040b3e806d0092dda9d34e62c9e34693d0e6aa69e123c1
Pushed: local 100ba117b103ac0201dd9dd00e4add527edb7325
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
