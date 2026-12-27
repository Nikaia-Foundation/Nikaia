Result: done
Files: benches/taskblock/README.md
Commit: Count Option F as built: binary-trees 16 at 76.0 instructions a node
Body: Item 4 is 3a5b3425 (a turn value built whole in the turn, of a type holding only memory, is lent as &*ManuallyDrop::new(f(..)) and freed by the turn's region with no drop walk); this commit writes the recount of item 5 into benches/taskblock/README.md under Option F.
Fixes: #3551
Pushed: local 313979dad9b52902359209e97830ef18acd4c15a
Tests: turn_region filter both settings 3/3 ok (turn_region_no_walk new: passes on the old compiler 6de778d3a too, same output by design, the change is cost only); drop 32/32, box 21/21 (a_coalesce_over_a_boxed_part_handed_on_takes_it once "settings disagree", ok on three reruns, no ManuallyDrop in its lowered Rust), region 3/3, tree 17/17; clippy clean; lower-std fixpoint holds; binary-trees 16 76.0 instr/node (from 144.4 / 140.7), same output; game suite 2026-12-10 on 3a5b34256 all within 1% of the README's 2026-12-08 count except json-deep 187.6 vs 184.4, whose generated Rust has no turn and no ManuallyDrop (only binary-trees' has)
Gate: green
Deviation: item 4 drops only a call result lent as an argument inside a turn (check(bottom_up(d))) whose function builds whole in the turn and whose type is a non-generic enum or struct of the file with no Drop/Cleanup and only scalar or such fields; a let-bound turn value or one holding a list or text is still dropped (lists and text may move to pages when they grow)
Found:
Needs:
Changelog: A tree built whole in a loop turn is no longer walked to drop it: the turn's region frees it at once (ADR-327 D18); binary-trees 16 falls from 144 to 76 instructions a node, 1.76 times Rust.
Issue: met I1-I13; items 1-3 were on develop as the brief said
Owner:
Comment: #3551 binary-trees 16: 76.0 instructions/node, 0.447 mispredicted (callgrind, 3a5b34256, 2026-12-10), Rust #5 43.3; taskblock regions.sh unchanged (tree regions 56.2/node)
Friction: nikaia lower writes FILE.rs, nikaia.contracts and nikaia.derived beside the source, not to stdout; a grep over its stdout read nothing and 24 files landed in benches/game (deleted)
Disk freed: target/i3551 deleted; target/nikaia-project-tests 2.5G, / 8.1G free of 252G (80 %); no new cache entry over 100 MB
Reviewed: e0cf2c4bafaf9af4039d5fd1e8f977441249aee5e0c832b155de21483067620a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: accepted (2026-12-10): Done when holds (binary-trees 16 at 76.0 a node); the narrowing in Deviation is sound and stays within D18 (a value not proven whole keeps its drop); json-deep +1.7 % has no turn in its Rust, so it is not this change.
