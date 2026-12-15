1. **Most time:** working out bar 3's real rule and whether `badges.py` could call a Nikaia tool. That meant reading `self_hosting.py`, `badges.py`, `bump.py`, pre-push and `drive_badges_head`. Second was confirming that `lower-std --bounds` covers only the compiler package, not `logic` (read `sysroot.rs` `bounds_tools`).
2. **Looked up:** the game's CPU level (Nikaia built at x86-64-v3, `game.nika`) and the 1BRC cases (`1`, `16`, `16-v3`). Also the bars' markup and CSS (`nikaia.css` `.bars`, scaled to 40 %), the `site-build.sh` marker pattern, `fs::read_dir` usage, and the driver's exact `proved` command. The brief could have named all of these.
3. **Checks run:** scratch runs of `proved`, `leading` and `page`; the 5 bench_history and self_hosting_share tests under both settings; pre-push; `bash -n`; a yaml parse; the awk insertion on `index.html`; one full `lower-std --bounds --asserts` (232 s). None was wasted. The full bounds run was optional but confirmed bar 1 on real output.
4. **One change:** a builder.md line saying that a Python script used by pre-push, the driver or temp repositories cannot call `nikaia`, so the "Python moves" rule stops at those callers. That would have settled the `badges.py` question at once.
5. **What the issue lacked:**
   - `wrong I4`: bar 3 is described as all `.nika` under `compiler/`, but the badge counts the 249 names of `COMPILER_NIKA` (6 of them in `logic`, 49 compiler files missing).
   - `broke I9`: the Done when needs a hand-started Actions run.
   - `broke I11`: no limit is given for the extra bounds step inside the job's 120 minutes.
   - `rules-gap`: no rule asks an issue to say which CPU level each benchmark's Nikaia build counts at.
   - `knowledge: Scripts | lower-std --bounds reports only the tools package (sysroot.rs bounds_tools), never packages/logic`.
6. Fact: Core | `x ?? f()` with a unit-returning `f` passes the checker and fails rustc (NK1343 `From<()>`), so write the fallback as a value or a jump.
   Fact: Scripts | `scripts/badges.py` runs in pre-push's index copy, the driver's merge and temp repositories, with no nikaia binary at hand, so it cannot shell out to a Nikaia tool.
7. Fact: CI and caches | The home page bars come from `tools/bench-history.nika` (`proved`, `leading`, `page` writes `progress.html`), `tools/self-hosting.nika --tsv`, the steps in `bench-history.yml`, and the `<!-- progress -->` markers in `site-build.sh`.
   Fact: CI and caches | The full `lower-std --bounds --asserts` took 232 s locally and gave 4010/5021 indexes and 1921/2874 operations proved (2026-12-12, c71b3b1f).
   Fact: CI and caches | `tools/self-hosting.nika` gives 219017 of 239904 lines, 91.3 %, equal to `self_hosting.py --share` (2026-12-12, c71b3b1f).
