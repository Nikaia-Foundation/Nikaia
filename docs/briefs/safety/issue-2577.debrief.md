1. **Most turns:** working out which tests passed scratch paths and which ran with cwd = scratch. That meant grepping 22 files and changing each by hand. Two traps also took a turn each: drive_run_body's tokens.txt has to hold the realpath'd absolute brief name, and drive_time_up calls `fs::scratch()` twice in one test, so the two lanes needed separate names.
2. **Looked up:** whether `fs::Root::Dir(".")` accepts an absolute path inside the cwd (it does, by probe), and the names `fs::create_dir`/`fs::remove` with `recursive:` (in std.contracts). I also checked how `fs::scratch().path().file_name()` behaves, to get a per-run id. The brief could have given the helper pattern `test_lane(repo, name)` directly.
3. **Checks run:**
   - `check` on each test and on drive.nika (NK1308 count)
   - one drive-test run against the old tests (it showed 9 tests failing, which was the useful baseline)
   - one `--both-settings` run over drive, focus_rotation and found_collected
   - a rerun of drive_run_body, a probe that `--report-aside` refuses an outside directory, and pre-push

   Wasted: that baseline run piped its output through `grep … | head`, so nothing appeared until the end.
4. **Change that would have saved the most:** the decision comment should list every test that passes a scratch path with cwd = repo. drive_wip and focus_rotation were missing from the list, and the prose spread them over several hooks. It should also give the lane helper as a snippet.
5. **What the issue lacked:**
   - `rules-gap`: no rule asks an issue that changes a script's input contract to list every test that calls those hooks.
   - `knowledge: Core | fs::Root::Dir(".") accepts an absolute path that lies inside the cwd, so the driver's realpath'd briefs keep working under it.`
6. **Traps the next builder will meet:**
   - `Fact: Core | In a test, two calls to fs::scratch() give the same directory, so a lane id taken from it needs a distinct name per lane.`
   - `Fact: Core | drive's tokens.txt rows name a brief by its realpath, so a test that writes them must use realpath of the repo-relative lane, not the relative name.`
7. **For the next builder in this area:**
   - `Fact: Raw sinks | scripts/drive.nika: $NIKAIA_OLD check scripts/drive.nika | grep -c NK1308 gave 328 before and 90 after (2026-11-21, 6b89aa5a); the 90 left are production-loop sites (drive_settle, drive_suite, drive_stop, drive_builder, drive_queue, lock and focus.txt writes), #2470 step 1.`
   - `Fact: Raw sinks | Drive tests now make target/drive-test/<test>/<scratch id> with a test_lane helper copied into each test, pass relative names and remove the lane at the end (2026-11-21, 6b89aa5a).`

I edited the tests with ad hoc Python scripts in the scratchpad. CLAUDE.md wants helper tools in Nikaia, so that may need a supervisor's look.
