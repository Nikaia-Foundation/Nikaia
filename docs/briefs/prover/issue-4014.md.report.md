Result: done
Files: tools/bounds-census.nika
Commit: Bounds: tools/bounds-census.nika sums the census of --bounds-trace all reports
Body: 39258294 items 1-3: `--bounds-trace all`/`FILE:all` traces every line in one walk (third number in the asked bytes; rows carry `@at:N;`), each goal row ends in `census:` (cheapest form asked again through the raw `ask`, outside the book; open goals: each unknown name's kind from the new BodyShape.kinds and whether the open part reads it); WALK_VERSION 3.4 (proves the same). d8f33fe1 item 4: tools/bounds-census.nika sums reports.
Fixes: #4014
Pushed: local d8f33fe1058bbf87ea28543bbe53bcd65357242f
Tests: bounds_trace_all and bounds_census new, pass --both-settings, both FAILED on the old compiler 877622ffd; bounds_trace_* (5) unchanged and pass; ledgers --check current; pre-push green (expectations 928, walk-version green); nikaia-compiler --lib bounds ok
Gate: green
Deviation: forms add `not linear` (products, quotients) between linear and `||`/`!=`; a goal the solver proves only with rules, D11 or the book reads `proved, not by these facts alone`; a let bound to a call or method is `call's result`; nikaia.proofs changed only for the edited bounds_*.nika files' own goals
Found: `for name in args { let mut file = name; let line = "bounds in a"; file = line.strip_prefix("bounds in ") ?? line; println(file) }` in `fn main() throws` after `let mut args: Vec[String] = []; for a in cli::args() { args.push(a) }` (use std::cli), `nikaia run p.nika -- r` on HEAD 39258294: NK1343 internal error, rustc `Expected reference &EitherText<'_> found reference &str`; the same assignment with `let mut file = args[0]` outside a loop draws NK1105 (help: `.clone()`), so this should draw NK1105 or compile; cause unknown, suspected the `for` binding's view type over `Vec[String]` slipping past the checker's NK1105 owned-vs-view assignment check
Needs:
Changelog: Bounds: `check --bounds --bounds-trace all` traces every line of a file in one walk and names for each goal the cheapest form of facts that proves it or the kind of each name an open goal knows nothing of; `tools/bounds-census.nika` totals them per package (#4014)
Issue: met I1-I13; clear To build and Done when
Owner:
Comment: #4012 census (#4014, commits 39258294 d8f33fe1, 2026-12-18). packages/logic, every file (`check --bounds --bounds-trace F.nika:all src/main.nika`): proved 1272 = no fact 2, interval 68, difference 222, octagon 1, two names with factors 16, linear 154, with ||/!= 202, not by these facts alone 607; open 800 by kind of unknown name (goals/names/read by open part) = every name known 405/0/0, length 218/218/218, parameter 74/74/74, field 65/70/70, other 24/24/24, element read 23/23/23, loop counter 20/20/20, pattern binding 17/17/17, call's result 7/7/7. bounds_walk.nika (`lower-std --bounds --bounds-trace bounds_walk.nika:all`): proved 343 = no fact 8, interval 115, difference 191, two names with factors 3, linear 19, with ||/!= 7; open 193 = every name known 60, length 58, field 40/40/40, parameter 37/38/38, loop counter 15, other 9/10/10, element read 6, call's result 1
Friction: `nikaia fmt` on bounds_rules/bounds_walk reformats the whole file (their continuation indents differ from fmt's), so my hunks were fmt'ed on HEAD copies and diffed back; in a `nikaia run` tool `cli::args()[0]` is the binary and an absolute path leaves `fs::Root::Dir(".")`, cost 3 runs
Disk freed: target/nikaia-project-tests absent (0); / 50G free of 252G; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Supervisor: 2026-12-18: accepted (Deviation as written: the extra forms are sound; Found filed as its own issue)
