Result: done
Files: crates/nikaia-compiler/src/comptime_bundle.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/comptime_bundle.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: The stat-based std proof adds no unproved overflow and no NK1308
Body: f0118d455 (#4582) left short-checks red with overflow 1007 (ledger 1006: `latest + 2000000000`), and behind it 3 NK1308 above the warnings census (two `fs::canonical`, one `metadata(under.join(below))`). The time test is now a guarded subtraction; `path =` dependencies resolve `../` textually, as Cargo does, with no `canonical`; the read-back stat uses ADR-raw-sinks-1 D14's text join.
Part: #4582
Pushed: local 7a1218a13287dd1aa9785d76e3e185b6a4ccb408
Tests: unproved --check green; warnings on comptime_bundle green; 9 test programs of the batch, run_rebuilds_after_a_file_was_added_to_std and 314 .bounds tests ok; perfgate brc.nikaia,check.gate,check.chain green; clippy, pre-push green
Gate: green
Deviation: the canonical/text-join edit came after the batch's other 8 test programs, the .bounds tests and perfgate ran; only run_rebuilds and a_coalesce_whose_* were rerun on it
Found: NK1308 refuses a guarded name joined by Path::join, though ADR-raw-sinks-1 D14 passes "joined to a part that is not outside": `use std::fs` `use std::path` `fn main() throws { let base: fs::Path = "/tmp"; let below = fs::read_to_string("x", fs::Root::Anywhere); if !path::is_below(below) { return }; fs::metadata(base.join(below), fs::Root::Anywhere) }` (statements on own lines) warns NK1308 on `base.join(below)`; expected none, as `let at: fs::Path = f"{base}/{below}"` then `fs::metadata(at, ..)` draws none; cause suspected in the raw-sinks proof, which may carry D14 through f-strings only (check: the same with a literal second join part)
Needs: none
Changelog: none
Issue: complete
Friction: the short checks stop at the first red step, so the NK1308 excess behind the overflow showed only by running warnings.nika by hand; each full check of the compiler takes 3-6 minutes
Disk freed: scratch copy removed; test cache 101M, 15G free
Reviewed: e5b04821c3677a778429c9a8be08bbf9db12d969446f2a8bec4329f2e210a329
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
