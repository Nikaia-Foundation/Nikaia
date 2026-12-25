1. **Most cost:** the whole-package callgrind run. A single-thread `lower-std --findings` under callgrind ran 6,926 s and finished only the ledger dump before SIGTERM took it down with the builder. Before that, the NK1343 ICE in `tally` and the prover refusing a computed `vec[q]` index (NK1302) cost several write-and-run rounds.
2. **Looked up:** that `--findings` checks files in name order, then stable by bytes descending (`sysroot.rs` `bounds_tools`). That `NIKAIA_LOWER_THREADS=1` makes that order fixed. That several `--dump-after=` work, but not on the toggled function. That `NIKAIA_LOWER_TIMES` gives no per-file time in `--findings` mode.
3. **Checks:** the two `analysis_cost` test programs, `pre-push` twice and the `commit.nika` dry runs were all useful. The 2-hour callgrind run was wasted: I should have estimated first (native 368 s × ~50) and asked for a detached run.
4. **One change:** builder.md should say that a run longer than about 90 min under valgrind cannot be left running from a builder, because its child dies at teardown even under setsid/nohup. Such a step goes to the supervisor as `Needs:` at once.
5. **What the issue lacked:**
   - `broke I9`: the *To build* item "run on the whole package" needs hours of compute outside a builder's lifetime, which is the supervisor's.
   - `wrong I7`: the fallback "measured time per sampled file" assumes per-file timing exists; `--findings` has none, and adding it would be Rust.
   - `knowledge: Core | callgrind instruments the whole command and cannot switch instrumentation on at a function without a Rust client request, so a sample costs as much as the whole run.`
6. **Traps:**
   - `Fact: Core | a valgrind child started with setsid nohup is still killed (SIGTERM) when the builder's run ends.`
   - `Fact: Slices | `for line in fs::read_to_string(..).lines()` with `let (_, after) = line.split_once("=") ?? continue` gives NK1343 when `after` is assigned to a returned String; bind the text to a local first.`
   - `Fact: Slices | the prover refuses `v[q]` with a computed index (NK1302); a BTreeMap with `m[q] ?? 0` is accepted.`
7. **Next builder in this area:**
   - `Fact: Checker analyses | files: scripts/analysis_cost.nika (--files, --sample N, --read FILE reads FILE.1..N), test analysis_cost_per_file_names_every_analysis, docs/analysis-at-scale.md "Cost per analysis".`
   - `Fact: Checker analyses | measure: NIKAIA_LOWER_THREADS=1 under callgrind with --toggle-collect=*check_walked_walk*, a dump after *infer_package_checked and after each nikaia::sysroot::check_tools_file, run detached by the supervisor.`
   - `Fact: Checker analyses | lower-std --findings on one thread natively takes 368 s user (2026-11-21, c4087853c); under callgrind the ledger alone took over 6,926 s and collected 131,179,660,271 Ir inside the walks.`
