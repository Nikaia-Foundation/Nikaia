1. **Most time:** waiting on long runs: the package tests (3 min 20 s), then the ledger, lower-std and build cycle, then clippy. The code itself took few turns. A smaller cost: `nikaia check` needs a FILE argument, and I first ran it on the package with none.
2. **Looked up:** how the reader adds side facts (`self.side`, `fresh_name`). Also that a new name under `|sv!|p:` becomes a definition atom, and that the arena does not share `ge` nodes, so a fresh bit has to be cached by node id. And that `packages/logic` is lowered into `crates/nikaia-compiler/src/lowered/logic/`, so it needs lower-std and a compiler build. The brief could have named all of these.
3. **Checks run:** `check`, the filtered package tests, `--bless`, fmt on a scratch copy, lower-std plus build (fixpoint held), clippy, `cargo fmt`, pre-push. Clippy changed nothing here, since only generated lowered Rust changed.
4. **One change:** a short *Solver bit-vectors* topic section with the facts in (2), and the note that `nikaia test` in the package rewrites its ledgers.
5. **What the issue lacked:**
   - `knowledge: Core | packages/logic is lowered into crates/nikaia-compiler/src/lowered/logic/, so a change to its .nika needs lower-std and a compiler build before commit.`
   - `knowledge: Solver bit-vectors | the exhaustive circuit-vs-words harness evaluates only x, y and b, so fresh bits (division) must be enumerated existentially there.`
   - `rules-gap: the issue orders three commits, but each commit must regenerate the same ledgers and lowered copy; it does not say whether one commit is acceptable.`
6. Traps for the next builder:
   - `Fact: Core | nikaia check takes a FILE (a package's own src file checks the whole package), not a directory.`
   - `Fact: Solver bit-vectors | an arena ge node over the same var is a distinct atom, so fresh bits reused across terms must be cached by node id (the reader's made map), never rebuilt by name.`
7. Next builder in this area:
   - `Fact: Solver bit-vectors | key files packages/logic/src/sv_bv.nika (now about 870 lines; the barrel shifter may push it past 1 000) and sv_bv_eval.nika; tests packages/logic/tests/a_bv_*.nika.`
   - `Fact: Solver bit-vectors | nikaia test --filter a_bv_ --filter multiplier --filter divisions in packages/logic took 3 min 20 s wall on 2026-12-20, run with HEAD 475b54377's binary on the tree that became aea97c46; it also regenerates nikaia.contracts/proofs/derived/lock.`
