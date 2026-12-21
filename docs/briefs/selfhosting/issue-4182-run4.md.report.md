Result: done
Files: crates/nikaia-compiler/src/views.nika crates/nikaia-compiler/src/lowered/views.rs tests/compiler/tests/a_dependency_record_of_views_handed_back_points_into_self.nika (+.stdout) (fde21304); crates/nikaia/src/parsed.nika, lowered/parsed.rs, check/mod.rs and 13 callers (2a800628)
Commit: fde21304 A literal of a dependency's record of views handed back points into what it reads; 2a800628 parsed_view_of is Parsed::view in parsed.nika (#4182 item 4)
Body: The checker's ParsedView is built by the Nikaia method Parsed::view (parsed.nika). check::parsed_view_of is gone and its callers use .view(): net hand-written Rust in crates/nikaia/src +28 -98. On the way I fixed a defect: package_borrowing_types (views.nika) skipped a dependency's types that hold views, so `fn view(ref self) -> lib::V { return lib::V { p: self.p } }` was widened to 'static (NK1343). New test is a_dependency_record_of_views_handed_back_points_into_self; it fails with NK1343 on the unfixed binary target/bins/a101ffc4e33d.
Fixes: #4182
Pushed: local 2a800628
Tests: new test passes with --both-settings and fails on the unfixed binary; it views_handed_back:: views_kept:: stored_views:: tethers:: keeps:: 89 ok; it contracts:: text_tiers:: views_handed_back:: migrate 117 ok; tests/compiler --filter handed_back 64 ok; nikaia lib 37 ok; clippy -D warnings ok; lower-std fixpoint clean; pre-push 975 passed, 2 failed (let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it, already red on HEAD before my change)
Gate: green
Deviation: Done when names the *Ops traits as Nikaia, but LedgerOps stays Rust: the supervisor's comment moves it with block B1 (Checker and Contracts, #4183)
Found: none
Needs: none
Changelog: A function that hands back a literal of a dependency's record of views is tied to what it reads, not widened to 'static (NK1343 before). The checker's borrowed view of a parsed file is written in Nikaia (Parsed::view).
Issue: complete
Owner: none
Comment: #4183 LedgerOps (crates/nikaia/src/contracts/mod.rs) is still Rust after #4182, by the supervisor's decision; it moves with this block.
Friction: run interrupted mid pre-push (killed driver); pre-push takes ~10 min, so ran it in background on the second try
Disk freed: none; target/nikaia-project-tests 2.3G, / 28G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
