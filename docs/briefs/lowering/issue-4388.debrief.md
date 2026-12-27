1. **Most time: measuring.** Nothing counts `method_index` calls, so I patched a timer into the lowered `ty.rs` and wrote a cold-copy script. Its first run failed because `--sysroot` must name `X/crates`. Parallel appends also garbled about 16 log lines, which I had to filter out and then fix in the logger. Second: adding fields to `EmitWorld` forced the lifetime order of `Emitter::world()` to be guessed before lowering.
2. **Looked up:**
   - The issue's `check_against_in` builds no index; the build is in `walked`.
   - In `sysroot.rs`, the `facts` `OnceLock` is shadowed by the check's own `facts`.
   - `std_ledger()` is static, so a `OnceLock` index of it is exact.
   - The emitter's index lived in `EmitState`, not `EmitWorld`.
3. **Checks run:** `cargo check`, one cycle (lower-std, build, lower-std; fixpoint stable), two cold instrumented lower-std runs plus `diff -rq` (byte-identical), `--filter _keep` both settings (266 passed), clippy, `cargo fmt`, pre-push (974 expectations green).
   - Wasted: `cargo test --lib check:: emit:: contracts::keep` ran 1 test.
   - Wasted: the scratch-copy `nikaia fmt` of `emit_core_calls.nika`; HEAD's version already differs from line 276 on.
4. **One change:** ship a `scripts/` counter for one function (calls and summed time, through an environment variable) plus the cold lower-std copy command. Then "calls and time before and after" is one command, not a dozen turns.
5. **What the issue lacked:**
   - `knowledge: Lowering | the per-package method indexes are built in walked (check/mod.rs), not check_against_in, and PackageFacts is the OnceLock facts in sysroot.rs lower_one`.
   - `rules-gap`: no rule asks an issue that orders before/after figures to give its measure command; it gave the figure (~7000 calls, 12.5 s) but not how it was taken.
   - Otherwise `complete`: the issue's cause was right (I measured 7071 calls / 17.4 s against its ~7000 / 12.5 s).
6. **Traps:**
   - `Fact: Lowering | each ref field added to a Nikaia struct of references (EmitWorld) adds a lifetime parameter to the lowered struct, so lower-std rewrites the signature of every emit_*.rs that names it (33 files for #4388).`
   - `Fact: Core | lower-std --sysroot must name the copy's crates/ directory, not its root.`
   - `Fact: Lowering | nikaia fmt on a scratch copy of HEAD's emit_core_calls.nika re-indents dozens of block ends (line 276 on) while pre-push fmt is green; do not read that diff as yours.`
7. **For the next builder in this area:**
   - `Fact: Lowering performance | measure: git archive <sha> crates packages Cargo.toml Cargo.lock into a fresh dir, then NIKAIA_LOWER_TIMES=1 NIKAIA_LOWER_CACHE_SALT=<unique> nikaia lower-std --sysroot <dir>/crates, timing in the lowered ty.rs method_index.`
   - `Fact: Lowering performance | cold lower-std of 60d00ca2b sources, 2026-12-20: method_index 7071 calls / 17.4 s at HEAD 60d00ca2b, 1230 / 1.95 s with 7ccc3c89; wall 126.4 → 110.2 s; compiler ledger lap 61.5 → 53.4 s, files lap 36.2 → 28.1 s.`
   - `Fact: Lowering performance | left after 7ccc3c89 (2026-12-20): keeps_infer per call (contracts/mod.rs), tether.rs buffer_plans(None), check/host.rs None path, and the project emit per file; 361 calls on ledgers of 5000+ functions, 1.73 s.`
