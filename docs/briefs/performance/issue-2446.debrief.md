1. **Most time:** waiting on builds. The HEAD rebuild took 3m46s because the binary was stale, then a full cycle followed. I also lost one compile round to a `String` mismatch: in `project.rs`, `String` is `nikaia_std`'s, but the cache API wants `std::string::String`. And I split the trait impl by accident with a scripted edit.
2. **Looked up:** where the cache key takes the proofs digest (`with_lower_host`, `choices.proving`). That `DriveHost::write_ledgers` is the only caller of `write_proofs`. The `Cache::record` signature. Which existing test reads `NIKAIA_WRAPPER_TRACE` (`a_cached_crate_infers_no_ledger`). The issue could have named that test as the template.
3. **Checks run:** the probe on the old binary and on HEAD, the cycle, the fixpoint, clippy, `project::` unit tests, three program tests and pre-push. The probe on the pre-HEAD old binary was wasted: I had to redo the fails-before run on the HEAD build. My first trace file also mixed the output of two runs, because the trace appends.
4. **One change:** builder.md should say that `$S/old/nikaia` must be a HEAD build, and that the copy is taken after the stale-binary rebuild, not before.
5. **What the issue lacked:**
   - `rules-gap`: the issue's probe uses the solver program, which builds in minutes. Any one-file fresh project shows the defect (an empty book still leaves `nikaia.proofs` absent), and the issue could have said so.
   - `knowledge: Core | the cache key includes the nikaia.proofs digest (with_lower_host), so any change that writes that file changes the key the next lookup uses.`
   - Otherwise complete: the traced cause was right.
6. **Traps the next builder will meet:**
   - Fact: Core | In `crates/nikaia/src/project.rs`, `String` is `nikaia_std`'s `Text`, so a map handed to orchestrator APIs needs `std::string::String`.
   - Fact: Core | `NIKAIA_WRAPPER_TRACE` appends to its file, so remove it between builds or two runs' lines mix.
   - Fact: Packages | A wrapper or cache test copies `tests/compiler/tests/a_cached_crate_infers_no_ledger.nika` (scratch project, `NIKAIA_CACHE_DIR`, trace, `cargo-fresh` delete).
