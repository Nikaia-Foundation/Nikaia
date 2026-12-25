1. **Cost:** builds and test rounds. The first cycle took 10m35s (old `lower-std`, build, re-lowering). I then ran two more long rounds, because the fix narrowed two compiler functions' error channel and `project.rs` no longer compiled. My own slips cost about 6 turns: a broken probe script, `fs::read` for `fs::read_to_string`, `extern` in a non-library test, and a `| head` that cut off a build.
2. **Looked up:** where `throws.nika` takes its input (`CheckMethodCalls` to `throws_graph` to `with_methods`), the two call paths in `check_core_call.nika` (run in place, kept), and the `[build]` manifest for the export probe.
3. **Checks:** old-compiler failure run, probes of all shapes, ten test filters at both settings, unit tests, clippy, pre-push, `lower-std` fixpoint. Wasted: the second round's tests and clippy, which ran on although the build had failed. `a_call_in_a_loop_from_two_places_is_inlined` failed once and then passed every rerun; I did not find the cause.
4. **One change:** have the cycle in `builder.md` build again whenever the second `lower-std` changes a lowered file, and stop at the first build error before any test runs.
5. **Issue:**
   - `broke I5`: the probe names the manifest keys but not that they belong under `[build]`; under `[package]` they are refused.
   - `broke I7`: the traced cause names only the parameter call, not its other forms: a `let`-bound lambda, an optional callback, and a `catch` that demanded an `else`.
   - `knowledge: Lowering and lower-std | A name of code is called on two checker paths, check_core_call_unresolved (run in place) and check_core_call_kept (kept or let-bound), and a fix to one usually belongs in both.`
6. **Traps:**
   - `Fact: Lowering and lower-std | A more precise error set turns a lowered function's Box<dyn Error> into Thrown<E>, so its hand-written Rust callers in crates/nikaia/src stop compiling only at the build after the second lower-std.`
   - `Fact: Probes | Do not pipe nikaia build into head: head closes the pipe and the build ends early without its artifact.`
   - `Fact: Probes | nikaia lower refuses pub extern fn outside a c-library project (NK1238), so a ledger test writes the entry point as a plain pub fn.`
7. **Same area:**
   - `Fact: Error sets | Key files are throws.nika (with_methods, throws_places, params_as_places), check_core_call.nika and check_core_args.nika (what is recorded per call), and emit_sums.nika (the channel conversion).`
   - `Fact: Error sets | To see a set, run nikaia lower F.nika in a scratch directory and read the throws lines of the nikaia.contracts written beside it.`
   - `Fact: Error sets | Calling a throws function through let f = fails was still NK1343 on f7c1f1da86 (2026-12-25), since f keeps Thrown<E> while the call's map_err takes a Box<dyn Error>.`
