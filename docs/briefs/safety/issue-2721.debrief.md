1. **What cost the most:** trying out Kani by hand before building anything. Getting from `proof_for_contract`, which needs a contract on the function, past unbounded unwinding and an out-of-memory CBMC run with `any_vec::<i64, 8>` to a passing plain `#[kani::proof]` took several 1–5 minute runs. After that came the plumbing of the setting through Rust in five places: `main.rs`, `project.rs`, `emit/mod.rs`, `modules.rs` and `comptime_run.rs`.
2. **What I looked up that the brief could have handed me:**
   - "ADR-306 D14" does not exist.
   - The proven-sites tables in `emit_contracts` and `EmitState`.
   - Where `preamble` and `emit_program_preamble` write the crate head.
   - That `nikaia test` puts its programs in `~/.cache/nikaia/test-places`.
   - That Nikaia has no type named `Map`; it is `collections::BTreeMap`.
   - That match arms take `|`, not `,`.
3. **Checks:**
   - Useful: two build cycles; the byte-identity diff of `q.nika`; the two new tests with `--both-settings`; clippy; the `project::` unit tests; pre-push; a `cargo kani` run on a `nikaia build --kani` package.
   - Wasted: the `cargo kani` run on a test-place crate (it fails on the missing `compiler_tests` crate), and the first Kani runs with `proof_for_contract`.
4. **One change that would have saved the most:** the brief should name a program whose function is fully proved, and say that Kani rejects `proof_for_contract` without a contract and runs out of memory on 15 GB with `any_vec` of 8 under contract checking.
5. **What the issue lacked:**
   - `wrong I3`: "ADR-306 D14" does not exist; the nearest is ADR-prover-checks-v1 D14.
   - `wrong I5`: the Done-when program `a_counted_loop_drops_its_index_check_for_kani.nika` has no fully proved function, so the `cargo kani` run is vacuous.
   - `rules-gap`: the issue prescribed `#[kani::proof_for_contract]` without a probe by hand showing that Kani accepts it on a function without a contract.
   - `knowledge: Lowering | a rustc warning on an unknown cfg name such as cfg(kani) surfaces as an NK warning on main.nika:1:1, so cfg-gated output needs #![allow(unexpected_cfgs)]`.
6. **Traps:**
   - Fact: Core | `nikaia test` builds programs in `~/.cache/nikaia/test-places/<hash>/<n>-<name>/project/target/nikaia/gen/`, not in `target/nikaia-project-tests`.
   - Fact: Lowering | the generated Rust ends in a line-map table of `(rust line, column, nikaia line)` rows, so any added line shifts the rows; a byte-identity test must drop them before comparing.
   - Fact: Syntax gaps | a match arm with several literal patterns takes `"a" | "b" => …`; a comma between them fails `nikaia fmt` with "Expected `=>`".
7. **For the next builder in this area:**
   - Fact: Kani | Kani 0.68.0 is installed (`cargo kani`, toolchain nightly-2026-08-21); a `#[kani::proof] #[kani::unwind(10)]` harness with `any_vec::<i64, 8>` on `positives` verified in 38 s, 0 of 326 checks failed (2026-12-12, 9dddead8).
   - Fact: Kani | `proof_for_contract` plus `kani::requires(true)` with `any_vec::<i64, 8>` ran CBMC out of memory on this 15 GB machine; `any_vec` of 3 passed (2026-12-12, before 9dddead8).
   - Fact: Kani | to run Kani on a program: `nikaia build --kani` in a package, then copy `target/nikaia/gen/<pkg>/<pkg>.rs` into a crate that depends on `nikaia-std` by path, with an empty `[workspace]` table, and run `cargo kani -Z function-contracts -Z loop-contracts`.
   - Fact: Kani | the harness code is `emit_kani_harness`, `kani_all_proved` and `emit_kani_argument` in `emit_function.nika`; the switch is `EmitState.kani` (an `EmitContractsProven?`), set in `emit_contracts.nika`.
