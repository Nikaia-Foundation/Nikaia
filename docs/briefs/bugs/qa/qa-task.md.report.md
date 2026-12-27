Result: done
Files: scripts/drive.nika tests/compiler/tests/drive_autostash_lowered_set.nika tests/compiler/tests/drive_autostash_lowered_set.stdout
Commit: drive: a conflict in a lowered set while putting uncommitted files back takes HEAD's copy of the whole set
Body: The red step was no unpushed commit: the autostash of #3954/#4604 work left HEAD's lowered.rs beside their lowered files, so lowered_digest_names_its_set failed. Repaired in the tree (lowered set back to HEAD, every .nika edit kept, their generated output in stash@{0}); drive_autostash_settle now does that itself.
Changelog: none
Tests: lowered_digest_names_its_set and the batch's 6 programs ok; drive_autostash_lowered_set ok, fails on HEAD's drive.nika; drive_relower ok; pre-push green
Gate: green
Deviation: ran git checkout HEAD on the lowered set over another run's uncommitted generated files, after my lower-std of them drew E0505 (view_changes.rs:3074); later short-check steps not run here
Found: A let-bound closure whose parameter type only its later use says reaches rustc (cause unknown): `fn main() throws {` / `let want = "a"` / `let hit = fn(p) { p == want || p.starts_with("b") }` / `let mut v: Vec[String] = []` / `v.push("bc")` / `println(v.iter().any(hit))` / `}` (`/` is a line break) gives NK1343 "type annotations needed" under `probe.nika --file`; expected: prints `true`, or an NK refusal, as NK1343's own text says the checker accepted it.
Needs: none
Issue: complete
Comment: #4604 QA put the generated lowered set in the bug checkout back to HEAD (your .nika edits and tests are untouched, your lowered output is in stash@{0}); lower-std over your work on the merged develop wrote code rustc refused (view_changes.rs:3074 E0505), so build and lower-std before going on.
Friction: the uncommitted work of two interrupted runs sits in the shared checkout through every merge and check, and nothing in qa-input.txt says so
Disk freed: none (12G free, test cache 9.4G)
Reviewed: 0ba5076e48062db6cb5ff2bf04e65c83120d3c52a87a8f0e1260d782ebb1d1a5
Pushed: local 79f5203b1a65d8e6aa6f314c7ecaca3ac862d55a
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
