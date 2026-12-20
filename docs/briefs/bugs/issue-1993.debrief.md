1. **What cost the most:** finding a test shape that fails on the old binary. Three single-file programs passed on both binaries, because a test program's functions get no ledger, so the result never counts as owned. Second: `nikaia fmt` re-indented four compiler files from spaces to tabs, and I restored them from HEAD and re-applied my edits by hand.
2. **What I looked up:**
   - The build-time program is compiled where rustc's output is thrown away (`comptime_bundle.nika` keeps it in `NOT_BUILT`). The real error only showed through a `RUSTC=` wrapper script that saved stderr.
   - Each package keeps its build-time programs in its own `target/nikaia/build-time/comptime/`, not in `~/.cache`.
   - The test pattern that builds a throwaway package (`a_dependency_default_beside_...`).
3. **Checks:**
   - Useful: the old/new A/B run of the test; `nikaia check` on yaml; the rustc wrapper; `lower-std` fixpoint; pre-push.
   - Wasted: three single-file test runs that passed on both binaries; the first test that drew NK2302; `fmt` on the edited compiler files; looking for the build-time program in `~/.cache`.
4. **One change:** a builder.md line: "NK1127 with 'this compiler's fault': run with `RUSTC=<wrapper that tees stderr>`. The program is at `<pkg>/target/nikaia/build-time/comptime/<hash>/main.rs`."
5. **What the issue lacked:**
   - `wrong I7`: it put both clones on the either-return shape. Line 2027 is a separate defect: `Error` becomes a struct holding a reference, and rustc reports E0106.
   - `broke I5`: no probe that fails today. The real shape needs a library package whose ledger records the result as owned.
   - `knowledge: Core | a single-file test never reproduces a ledger-pinned owned result; build a scratch rust-library package as a_dependency_default_beside_a_type_error_is_not_refused_again does`.
6. **Traps:**
   - Fact: Core | `nikaia fmt` re-indents `crates/nikaia-std/src/compiler/*.nika` to tabs and rewraps yaml grammar actions, so never run it on those files; let pre-push judge fmt on what is staged.
   - Fact: Core | NK1127's "couldn't build" hides rustc's error; set `RUSTC` to a script that appends stderr to a file to see it.
   - Fact: Lowering | `nikaia check` in `packages/yaml` creates `packages/yaml/target` (gitignored), so delete it after the run.
7. **Work area:** Fact: none. The brief named no topic section and I measured no figures.
