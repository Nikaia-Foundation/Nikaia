1. **What cost the most:** the five-call `lower-std` runs. Each one spent about 300 s in `infer_package` and up to 750 s cold before the next defect showed: first the refused `Test` item, then the sites table spliced into a string literal, then rustc's 414 errors. That came to three runs of about 20 minutes, and two of them were stopped halfway.
2. **What I looked up:**
   - The build-time path: `compiled_build_time_value` → `comptime_computed` → `comptime_run::run` → `comptime_bundle_run`.
   - That `lower-std` checks std with its `test` blocks in place.
   - Where the cache directory `~/.cache/nikaia/build-time/comptime/<key>/main.rs` is.
   - That `s.rfind` exists.
3. **Checks I ran:**
   - Useful: gdb counting of `comptime_run::run` (4 runs down to 1), the `grammar_members` and `comptime` test filters, the `lower-std` fixpoint, clippy, `pre-push.nika`.
   - Wasted: the first copy run (953 s) and two probe single files for the sites splice. A single file can never put a literal after the emitted `main`.
4. **One change that would have saved the most:** order "before batching, compile the target package's build-time bundle once with a trivial `comptime` value and confirm that rustc accepts it". That one 20-minute check would have shown at the start that To build (3) is blocked.
5. **What the issue lacked:**
   - `broke I5`: Done when assumed that the compiler package's derived program compiles as a Rust bundle, and no probe had shown it.
   - `wrong I7`: the issue suggested a build per call was the only cost. After batching, `lower-std` still could not finish, because the bundle itself is refused (414 rustc errors).
   - `knowledge: Lowering | lower-std checks a std file with its test/bench items in place, so anything that builds a sub-program from package items must drop them (comptime_keeps).`
6. **Traps the next builder will meet:**
   - Fact: Core | A build-time value in a std/compiler file starts `infer_package` on the whole package (about 300 s) and a rustc of about 9 MB, so try it once on a trivial value before building on it.
   - Fact: Lowering | When the compiler is the derived program, its own source holds the emitter's marker texts (`const __NIKAIA_SITES`, `fn main() {`) as literals, so text searches in the generated `main.rs` must anchor to what the emitter wrote (`rfind`, line start).
7. **What the next builder in this area needs first:**
   - Fact: Build-time values | Key files: `check_host.nika` (`compiled_build_time_value`), `comptime_tree.nika` (`comptime_sub_program`, `comptime_keeps`), `comptime_driver.nika` (`cr_with_driver`), `comptime_bundle.nika:848`. Generated output goes to `~/.cache/nikaia/build-time/comptime/<key>/main.rs`.
   - Fact: Build-time values | Measure by counting breakpoint hits on `nikaia::comptime_run::run` under `gdb -batch`, with `RUSTC` pointed at a logging wrapper. On 2026-12-13, commit baa36ffb, a four-call program went from 4 runs to 1.
   - Fact: Build-time values | On 2026-12-13, commit baa36ffb, the compiler package's build-time bundle got 414 rustc errors (`logic::` 302, `node_id::` 65, `json::` 35; `hash::base85n_hex` configured out; `strip_suffix` on an unsized `str`).
