1. **What cost the most:** designing the sink summary itself. That meant a new ParamSink, carried-parameter tracking through let, for and assignment, and a third fixpoint in pass 1. The NK1106 slip (a view given to an owned field) cost one more cycle. Before compaction, the binary turned out to be older than HEAD, so I had to rebuild before the probes meant anything.
2. **What I looked up:** ADR-raw-sinks-1 D2, D6 and D14, and ADR-396 D1. I also had to find where the prover asks preconditions at a call (prover_calls.nika `free_function` / `arguments_in_order`) and how pass 1 reaches its fixpoint (prover_passes.nika). The brief could have named the functions that ask preconditions and unwritten checks at a call, since they are the model for this fix.
3. **Checks run:** a fails-before run on the old binary, the new test with `--both-settings`, six related raw-sink tests, the lower-std fixpoint plus an md5 check, `cargo fmt`, pre-push, and an old-vs-new NK1308 count over scripts/ and packages/.
   - That last check was not wasted: it showed the direct warnings are unchanged and found the new warnings in the scripts.
   - Wasted: one `--bless` run, which wrote no `.stderr` because none existed yet. One `ls` hunting for `$S/old`.
4. **One change to save the most:** builder.md should say that `nikaia test --bless` only rewrites expected files that already exist. Touch an empty `.stderr` first for a test that should warn.
5. **What the issue lacked:**
   - `wrong I7` | it says only private parameters miss taint; pub parameters are not tainted either, and no callee sink summary existed at all.
   - `broke I7` | it named no file or function where the call-site ask lives (prover_calls.nika, prover_passes.nika fixpoint).
   - `rules-gap` | it did not ask what a change in warning count does to the repo's own scripts (drive 24 → 171 warnings).
6. **Traps for the next builder:**
   - Fact: Core | `nikaia test --bless` writes a `.stderr` only when that file already exists; create it empty first.
   - Fact: Lowering | a `ref String` local given to an owned `String` struct field draws NK1106; build it with `String()` and `push_str`.
   - Fact: Core | any change to NK1308 changes the warning counts in scripts/ (raw-sinks = "warn"); compare old and new counts with `nikaia check` per script before committing.
