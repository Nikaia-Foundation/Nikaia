1. **Biggest cost:** my first `ProverLeaving` was super-linear: it ran `rebinds` at every block inside a nested preorder. With it, `lower-std` ran for more than an hour, hung another agent's `lower-std`, and both were killed. Then a cold lower took 3m50, building and re-proving std with the new binary took another 8m14, and the run was interrupted on top of that.
2. **Looked up that the brief could have handed me:**
   - std names are reached only through their module (`use std::process::exit` draws NK1117);
   - an aliased std module (`use std::process as p; p::exit(2)`) draws NK1245;
   - `unaliased`/`aliases_of` resolve only package aliases;
   - `prover_outside` had no `own`, so the files of a package could not be seen there;
   - where the binding helpers live (`rebinds` in `bounds_basic.nika`, the `check_visit_stmt` visitors).
3. **Checks:** build, `lower-std` and its fixpoint, the filtered `nikaia test --both-settings` (15 passed), the new test run once on the old binary (it failed, as wanted), pre-push, and the probes by hand. Wasted: the first `lower-std` run with the super-linear binary, and one `sleep`/`pgrep` poll.
4. **One change:** builder.md should say that a prover or bounds pass runs on all of std during `lower-std`. A new scan in it must stay linear in the function body, and it is timed on one large std file before the cycle.
5. **What the issue lacked:**
   - The issue asks for an "aliased exit" test, but that form cannot be written today (NK1117 / NK1245): `broke I5`, since there was no probe that shows the form compiles.
   - `knowledge: Core | prover_outside gets the program but not the package's other files (own); a check that needs the package's functions must pass own in from prove_run.nika.`
6. **Facts for the next builder:**
   - `Fact: Core | Code in prover_*.nika and bounds_*.nika runs over all of std during lower-std, so a super-linear scan hangs every agent's lower-std; keep it linear and time it on one file first.`
   - `Fact: Lowering | std functions cannot be imported by name (use std::process::exit draws NK1117), and an aliased std module path (p::exit) draws NK1245, so tests reach std only as module::name.`
