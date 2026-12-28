Result: done
Files: crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/text_plus_view_item_on_the_left_keeps_the_items_views.nika tests/compiler/tests/text_plus_view_item_on_the_left_keeps_the_items_views.stdout
Commit: A view on the left of a text `+` no longer asks the declared list it came from for owned items
Body: Probe `fn main() throws { let words: Vec[String] = "x y".split(" ").collect(); for m in words.iter() { println(m + "b") } }` gave NK1103 (items are views, the let declares their own) on HEAD 4876d4b21 while `"b" + m` printed bx, by; now prints xb, yb (ADR-081 D2: a text `+` is `concat::plus`, which takes a view on either side, `impl Plus<&str> for &str` in concat.rs). Cause traced: `tier_expr` `Expr::Binary` in text_tiers.nika called `kept_unseen(lhs)` for a still left operand of `+`, a rule ported from the Rust tier pass from before every text `+` was emitted as `concat::plus`; `kept_unseen` demoted the items of `words` (via `demote_inside`) to owned. The rule is removed; lower-std rewrote only text_tiers.rs (fixpoint holds, no other tools file moved).
Fixes: #2764
Tests: new tests/compiler/tests/text_plus_view_item_on_the_left_keeps_the_items_views (fails on $NIKAIA_OLD with NK1103 at the split().collect(), passes on the new build); cargo test it text_tiers:: 58 passed; 313 tests/compiler programs that use text `+`, `split` or tiers run one by one as scratch copies against their .stdout: 260 pass, the same 53 fail identically on $NIKAIA_OLD (they need the project: sibling files, args); full `nikaia test --both-settings --project tests/compiler` not finished locally (disk full, below); clippy nikaia-std --features compiler green; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A text `+` with a view of a list item on its left (`m + "b"` over a declared `Vec[String]` from `split`) is accepted like `"b" + m`
Issue: complete
Owner: none
Comment: none
Friction: `nikaia test --both-settings --project tests/compiler` filled the disk: it wrote 16 GB into /root/.cache/nikaia/test-places/<hash> regardless of NIKAIA_CACHE_LIMIT=2G (the end-of-run rule only prunes target/nikaia-project-tests, which this run no longer uses), every tool call then failed with "Disk full"; deleting that one directory freed it
Disk freed: 16 GB (/root/.cache/nikaia/test-places/7dc92ecbc6408721, this run's own); target/nikaia-project-tests absent; / 14 GB free
Reviewed: 73c4a6e8732af13537909f84580e16ef61a451d1cb8a712c3ed6af9f3a915f2e
Pushed: local 5415d85f1291a3eea4775b7124a83a61a2cdc96d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
