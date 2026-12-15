1. **Most cost:** `nikaia fmt` from HEAD's build reformatted about 90 hunks of committed code in my files. Pulling out only my own hunks took about 6 turns. The two build cycles (fixpoint) were the most wall time, but they were needed.
2. **Looked up:** how a fact gets from the checker to the bounds walk (`CheckFacts` → `bounds_proven.nika` → `BoundsContext`, plus the Rust digest in `bounds.rs`). I also had to look up where the walk handles `Expr::Match`, and how a `.bounds` expectation gets created: by blessing over an empty file. The decision comment cites ADR-361, which does not exist.
3. **Checks run:** the probe matrix on the old binary, the cycle plus the fixpoint, the new test on the new and old binaries, 21 bounds tests, the `bounds_checks`/`bounds_report` `it` tests, clippy and pre-push. The only one wasted was the first `--bless` run, which wrote nothing because the `.bounds` file did not exist yet.
4. **One change:** builder.md should say that `nikaia fmt` may rewrite hunks that are not yours, and that you then keep only your own hunks. Today it says `fmt` "rewrites only your lines".
5. **What the issue lacked:**
   - wrong I7: the suspected `bind_pattern` (`bounds_shape.nika`) only counts names; the cause is `bounding_expr`'s `Expr::Match` arm in `bounds_walk.nika`.
   - wrong I6: the decision cites ADR-361, which is not in `docs/specification/adr/`.
   - knowledge: Ledger and bounds proofs | a pattern-bound name needs a checker fact keyed by the arm body's node, because the walk has no types of its own.
6. **Traps:**
   - Fact: Core | `nikaia fmt` from HEAD's build rewrites committed multi-line `if` conditions in `bounds_walk.nika`, `check_core_flow.nika`, `check_facts.nika` and `bounds_frame.nika` (2026-12-15, 010840547), so filter its diff down to your own hunks.
   - Fact: Ledger and bounds proofs | a new `.bounds` expectation is made by creating the file empty, then running `nikaia test --filter NAME --bless` in `tests/compiler`; bless does not create a missing file.
7. **For the next builder here:**
   - Fact: Ledger and bounds proofs | a new walk fact goes through `CheckFacts` (`check_facts.nika`), `BoundsContext` (`bounds_walk.nika`, built in `bounds_proven.nika` and `bounds_frame.nika`) and the digest tuple in `crates/nikaia/src/bounds.rs`.
   - Fact: Ledger and bounds proofs | a walk that proves more rewrites about 17 lowered compiler and logic files on the fixpoint `lower-std` (2026-12-15, 314fcb4b), and all of them go into the commit.
   - Fact: Ledger and bounds proofs | a tuple `let (a, b) = p` still keeps no fact (2026-12-15, 314fcb4b): `bounding_let` takes a name as a whole number only when the `let` binds one name.
