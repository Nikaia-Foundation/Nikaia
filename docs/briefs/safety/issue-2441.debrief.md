1. **Most time:** two compile-and-lower cycles of about 10–15 minutes each. The second was only to change which help text a joined part gets. Also one false green: the first `--bless` wrote no `.stderr`, so the test passed and I only saw that the warnings were missing by checking the file directly.
2. **Looked up:** ADR-raw-sinks-1 D11, D13 and D14. That `Root::join` lowers to `runtime/paths.nika` `root_join`, which does `Dir(dir.join(part))` with no check. The `prover_raw_sink` loop and `raw_sink_dir` in `prover_walk.nika`. How tests write `fs::scratch()`.
3. **Checks:** fails-before on the old binary; the neighbouring raw-sink tests with `--both-settings`; NK1308 counts on old vs new for every script; `lower-std` stable on a second run; fmt, clippy, pre-push. Wasted: the first bless with no `.stderr`, and a first test run where `cache` didn't exist and the program failed at runtime.
4. **One change:** in builder.md, say "create an empty `NAME.stderr` before `--bless` for a test that should warn".
5. **What the issue lacked:**
   - `broke I5`: no expected output and no ADR line saying why a joined outside name breaks D11. I had to check `root_join` myself to see that `..` really escapes.
   - `knowledge: Probes | once a guarded name is passed as an argument to a call (bounds_basic any_holds_path), the guard no longer counts for its later uses, so a test with two guarded sinks needs each one first after its own guard`.
6. **Traps the next builder will meet:**
   - Fact: Core | `nikaia test --bless` only rewrites an existing `.stderr`; a test expected to warn needs an empty `NAME.stderr` created before the first bless, or it passes without recording the warnings.
   - Fact: Probes | a test of a `Dir` root needs the directory to exist (use `fs::scratch()` and `create_dir`); `fs::exists` under a missing root fails at runtime with "the name leaves the root".
