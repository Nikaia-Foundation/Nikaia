1. **Most time:** the whole `tests/compiler` run (35 min), and I cut its output with `tail` before the failing names showed. Next were the two cold `lower-std` measurements, then a third cycle that the pre-push `walk-version` guard forced late.
2. **Looked up:** that the lowering asks with `[published, std_ledger()]`. So its question must hash the same as `[published_only, own]`, and a plain per-layer hash would have broken proof reuse. I also had to find that the issue's "std package" figure fits the 286-file compiler package of `lower-std`, and that the pre-push `walk-version` check demands a raise for any change to `bounds.rs`.
3. **Checks:** both cold measurements and the filtered bounds tests (390) were useful, as were clippy and the pre-push run. The full `tests/compiler` run was wasted, since its output was cut and the filtered run covered the issue's set. Running pre-push twice was needed: the first run showed the version guard.
4. **Change:** the brief should say: "a change to `bounds.rs` trips the `walk-version` guard; plan the `WALK_VERSION` raise and its `lower-std` cycle up front". With that I would not have run a full cycle late.
5. **Issue:**
   - `wrong I5`: the issue calls the 37.605 s figure the "std package", but `lower-std` prints no package names. On this machine the compiler package (286 files) gave `panics` 25.193 s; which package the issue meant is ambiguous.
   - `rules-gap`: it did not name the matching requirement against `proven_taken`'s `[published, std]` question. It is the main constraint on the hash design.
   - `knowledge: Ledger and bounds proofs | WALK_VERSION must be raised for any change to bounds.rs (pre-push walk-version), and a key-only change raises y.`
6. Facts:
   - `Fact: Lowering and lower-std | A cold lower-std of HEAD (e41abef4d, its own binary) rewrites lowered/logic/lowered/sv_simplex.rs:1720 without a proof the committed file has; leave that file and logic/lowered.rs unstaged, and put HEAD's lowered.rs back after commit.nika, or lowered_digest_names_its_set fails.`
   - `Fact: Core | Run nikaia test --project tests/compiler with --filter NAME (repeatable) and save the whole output to a file, never piped through tail.`
7. Facts for this work area:
   - `Fact: Ledger and bounds proofs | Bounds question keys: bounds.rs ledger_hashes sums per-function hashes (LedgerHashed, worked out once in panics::infer); the lowering's [published, std] question must stay equal to infer's [published_only, own, library] (0539da708).`
   - `Fact: Ledger and bounds proofs | Measure: NIKAIA_LOWER_TIMES=1 NIKAIA_LOWER_CACHE_SALT=<fresh> nikaia lower-std --sysroot <git archive copy>/crates, then grep "ledger panics" in its log; package order is a tiny one, logic, nikaia-compiler (286 files), runtime.`
   - `Fact: Ledger and bounds proofs | Cold lower-std, 4 cores, 2026-12-20, e41abef4d -> 0539da708: compiler package panics 25.193 s -> 21.880 s, ledger 73.873 s -> 63.864 s; logic panics 18.263 s -> 17.143 s.`
