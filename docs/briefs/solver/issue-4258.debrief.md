1. **What cost the most:**
   - Getting quotients and list reads to export cost the most. I had to work out the chain of Alethe rules Carcara accepts for the `ite` truncating division (`div_intro`, `ite_intro`, `equiv1`, `la_generic` multipliers), one Carcara run at a time.
   - Running the dump over the whole book was second. It took a plain build plus a `--bounds` build, about 232k scripts.
2. **What I looked up that the brief could have given me:**
   - The real Carcara crate name and version.
   - That `tools/alethe` has to be a package to use `packages/logic`.
   - Where `lg_alethe_write`'s Rust callers live (`crates/nikaia/tests/common/nikaia_logic.rs`, `it/logic_queries.rs`).
   - The suite workflow's job layout (artifact unpack, the rustc fix).
3. **Checks:**
   - Run: the Nikaia package test, the tool test in both settings, the dump test, `it -- solver_ prover_ logic_queries`, clippy, the lowered fixpoint, and the tool on the full dump.
   - Wasted: one `it` run, red with E0432 from the removed writer, which a grep would have caught before. Also a toy least-i64 proof case that `lg_check` does not prove, later replaced by a read round trip.
4. **One change:** a brief that removes a public `lg_*` function should list its Rust test callers to delete or move along with it.
5. **What the issue lacked:**
   - `wrong I7`: the dump gap comes from the proving setting (a plain build vs `--bounds`), not from `proofs_ask_as`.
   - `wrong I5`: the issue's crate name `carcara-cli` does not exist; it is `carcara`.
   - `broke I3`: the issue names `tools/alethe.nika`, but the tool needs a package.
   - `knowledge: CI and caches | a cached ~/.cargo/bin/carcara with key carcara-1.2.0-<os>-<arch> installs in seconds on a hit.`
6. Traps:
   - Fact: Core | `nikaia fmt` on a package's `.nika` rewrites it to tabs; do not run it on `packages/*`.
   - Fact: Core | `nikaia.lock` of a package changes with every build; keep it out of `Files:`.
   - Fact: Lowering | `f(script.arena, ...)` on a field bound in a match arm can draw NK1343 (internal error); clone the field into a local first.
7. Next builder in this area:
   - Fact: Certificates | Carcara 1.2.0: `cargo install carcara --version 1.2.0 --locked`; check with `carcara check X.alethe X.smt2`.
   - Fact: Certificates | Measure: `NIKAIA_DUMP_QUERIES=DIR nikaia build` plus `build --bounds` in packages/logic, then `nikaia run --project tools/alethe -- DIR packages/logic/nikaia.proofs`.
   - Fact: Certificates | The tool printed `exported 50609, valid 50609, invalid 0, not exported 0` (2026-12-20, commit 4469be4e).
   - Fact: Certificates | 206 of 50,966 R/S book keys are dumped by neither setting (2026-12-20, commit 4469be4e).
   - Fact: Certificates | A truncating quotient is proved by `div_intro` on e and (- e), `ite_intro`+`equiv1` on (<= q q), `ite1`/`ite2`, then `la_generic` with args (k 1 1) or ((- k) 1 1) per case.
