1. **Most cost:** chasing the first red (the `a_table_filled…` bounds mismatch) with traces and fact diffs. A lane merge had already fixed it by the time my run was resumed.
2. **Lookups:** the driver keeps per-commit binaries in `target/bins/<sha>`, which made the bisect cheap. The red input was replaced between the interrupted run and its continuation.
3. **Checks:** clippy, `check --bounds` with the HEAD binary and the kernel log settled it. The `lower-std` and build before reproducing were wasted, and so was most of the fact diff. I did not run `pre-push`, since nothing was committed.
4. **One change:** the driver should retry a short check that ends in `signal: 9, SIGKILL`, not send it to QA.
5. **Issue:**
   - `knowledge: Core | A short-check red with "signal: 9, SIGKILL" is usually the shared memory cgroup running out (see dmesg), so re-run the step before reading it as a code failure.`
6. **Traps:**
   - `Fact: Core | On a resumed QA run, re-read qa-input.txt and re-run the red step on the newest target/bins/<sha> binary before continuing an earlier diagnosis.`
   - `Fact: Core | suite.log for a killed rustc or clippy is mostly its command line and unused-dependency warnings; grep it for "signal: 9" first.`
7. **Next builder:**
   - `Fact: Prover | When a --bounds-trace line says "the budget cut a fact it needs", diff the trace's facts between two target/bins/<sha> binaries to see which new facts pushed it out (2026-12-24, a_table_filled_in_place…: 16 of 18 operations at 2b35d4a7a9, 15 at 32787358ae, 16 again at 8bf31c26c4).`
