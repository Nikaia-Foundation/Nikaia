1. **Most turns:** tracing the guarded shape (`task::TimedOut if quiet`) through `throws.nika` and the checker, only to find its cause is a separate Rust defect in `contracts/throws.rs`. The two background waits (the cycle, then the tests) cost the most wall time, but they could not be avoided.
2. **Looked up:** the split of a `match error` by member is in `emit_core_match.nika` (around line 1760). A boxed catch has `caught_sum == ""` (`emit_core_calls.nika`). `nikaia_std::error::reopened` exists in `error.rs`. Throws inference for library calls is Rust (`crates/nikaia/src/contracts/throws.rs`, `contribution`), not `throws.nika`. Test programs read stdin from a `NAME.stdin` file.
3. **Checks:** the issue's probe, three neighbour probes on the old binary, one cycle, a fixpoint `lower-std`, five `--filter` runs in both settings, the fails-before run, clippy on nikaia-std, pre-push. Wasted: my first neighbour probes, which I wrote with wrong syntax (`io::args_count`, `throws E -> T`), costing two reruns.
4. **One change:** the issue's traced cause names only one of the two rustc refusals. A probe rule saying "quote every NK1343 note, not the first one" would have shown both fixes up front.
5. **What the issue lacked:**
   - `broke I7`: it is marked traced, but covers only the `From<Box>` refusal, not the second one, `From<Thrown<TimedOut>>` from the copied `else` arm.
   - `knowledge: Lowering and lower-std | a `match error` over a boxed catch repeats its catch-all arms in each member block (emit_core_match.nika), so they must type-check there too.`
6. Traps:
   - `Fact: Probes | Nikaia writes `fn f() -> T throws`, never `throws E` (NK on a typed list); `cli::args()` has `len()`, not `count()`.`
   - `Fact: Lowering and lower-std | Throws inference for library calls is Rust (`crates/nikaia/src/contracts/throws.rs`, `contribution`), and a `within:` call's `task::TimedOut` is missing from the inferred channel today.`
7. `Fact: none`
