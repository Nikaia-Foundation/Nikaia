1. **What cost the most:** the #2732 map-loop crate under `cargo kani`. I ran it in the foreground; the solver was still running at 600 s, so the tool moved it to the background, and the session ended before it finished. Second: finding out where "the Kani mode reports" lives. I read the emitter's `// unwound:` comments and `project_drive_cargo_kani` before I found `tools/kani.nika`.
2. **What I looked up:** that `tools/kani.nika` is the Kani run, with one line per program. That the `_verified_by_kani` tests only run through it. That unsafe crates declare `check-cfg = ['cfg(kani)']` in `[lints.rust]`. That the `forget` in contracted harnesses comes from #4121, not from the destructor. That #4167's run had probe crates under `/tmp/claude/issue-2732/k`.
3. **Checks run:**
   - Useful: the issue's probe crate before and after the fix; `kani.nika` on the new test, with the fix reversed and with it applied; the driver test re-recorded; task-block's build, test and clippy; pre-push.
   - Wasted: the map-loop run, which gave no result; `check-unsafe-crates.sh`, which fails because cargo-miri is not installed. My plain `cargo build` also regenerated task-block's `Cargo.lock`, which I then restored.
4. **One change:** builder.md should say that a `cargo kani` run of a nikaia-std program crate goes in the background with `timeout -s KILL` and a fixed limit, since CBMC can run past 20 minutes.
5. **What the issue lacked:**
   - `broke I3`: step 3 says "the Kani mode reports" but names no file (`tools/kani.nika`).
   - `knowledge: Kani | the _verified_by_kani tests are proved only by nikaia run tools/kani.nika -- NAME; nikaia test alone checks just the output`.
   - `rules-gap`: the Done-when "the map-loop test reaches its own check" gives no time limit for CBMC.
6. **Traps:**
   - Fact: Core | `check-unsafe-crates.sh` stops at Miri when cargo-miri is not installed for the auto-installed nightly; that says nothing about the change.
   - Fact: Kani | a `cfg(kani)` in an unsafe crate needs `[lints.rust] unexpected_cfgs = { level = "warn", check-cfg = ['cfg(kani)'] }` in its Cargo.toml, or `check-unsafe-crates.sh` fails on the warnings it turns into errors.
   - Fact: Core | a plain `cargo build -p task-block` rewrites `crates/unsafe/task-block/Cargo.lock` (hashbrown entries); restore that file before committing.
7. **For the next builder in this area:**
   - Fact: Kani | the Kani run is `nikaia run tools/kani.nika -- NAME`; a one-program run took 43 s wall (2026-12-20, before commit 39176033).
   - Fact: Kani | the issue's `h_plain` probe (block Vec from `any_vec::<u8,8>`, dropped) verifies in 1.1 s, 0 of 2781 checks failed (Kani 0.68.0, 2026-12-20, commit 39176033).
   - Fact: Kani | the #2732 map loop at unwind(17) compiles under Kani but gave no CBMC result within 20 min (2026-12-20, commit 39176033).
