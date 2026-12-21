Result: blocked
Files: none
Commit: none
Body: Reproduced on develop 886d2b685 (target/fast/nikaia, built after 465e966a8): the two-file probe of the issue still gives `7 self.trail[self.head] checked: an index held in a field ... no rule of its type keeps at or above 0`. The cause is traced: `rules_candidates` (bounds_rules.nika) puts every field in a file beside's `BoundsBeside.changed` into `lost`. Checking b.nika's method as the file's own are (`rules_round`) means walking its body with b.nika's Program, interner and BoundsContext. That context is keyed by byte positions per file (`lengths`, `nonnegative`, `std_receivers`), so walking b's body under a.nika's context would read the wrong facts and could prove things that are false. The fix is the package-wide Houdini loop #4008 plans (every file checks the package's candidates at its own writes, repeated until nothing changes). That loop lives in the Rust driver (`contracts/panics.rs` `infer`, `bounds.rs`). The owner decided on 2026-12-18 that the driver moves into Nikaia first (#4008 comment).
Fixes: none
Pushed: none
Tests: none run beyond the probe: nothing committed. NIKAIA_FRESH_WALKS=1 target/fast/nikaia check --bounds src/a.nika on the issue's package gives `7 ... checked` today; with `other` moved into a.nika it gives `proved` (as the issue says).
Gate: green
Deviation: none
Found: none
Needs: #4008 (a field rule is lost where a write of its type stands in another file of the package; blocked on #4012 and #1123): a method of the type in another file is one such write, and checking it needs the package-wide walk #4008 builds
Changelog: none
Issue: broke I3: it does not name its dependency #4008 (open, blocked on #4012 and #1123), whose cause line is the same `rules_candidates`/`BoundsBeside.changed` drop and whose plan covers a write in another file, method or not
Owner: none
Comment: #4008 #4480 (SvSat.head gets no found floor because sv_pb.nika's method of SvSat writes self.head) is one case of this issue: a method of the type in another file is a write there, and checking it needs that file's own BoundsContext (keyed by byte positions per file). Its two-file probe goes into this issue's tests once the package-wide walk lands.
Friction: none
Disk freed: none
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhdt1HoerzhApEEjujc
Needs: #4008, #4012, #1123
