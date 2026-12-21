1. **Most time:** waiting on the build cycles (old `lower-std`, build, fixpoint build). After them, the ADR-282 citation: pre-push failed on it, I had to change it, and the reworded comment forced another `lower-std` run. Writing the new test's `.stderr` by hand cost a few turns too.
2. **Looked up:** where a `let` tuple pattern is checked (`tuple_let` in `check_binds.nika`, not `check_core_stmt.nika` as the issue suspected). Also the `Ty::as_a_view` helper, and that ADR-282 is archived and replaced by ADR-text-representation-v2.
3. **Checks:** the probe matrix of 6 shapes on old and new binaries, the fails-before run on `$NIKAIA_OLD`, the `tuple`/`lent`/`pair` filters in both settings, clippy on `nikaia-std`, pre-push, and the commit dry run. None were wasted. The first probe was malformed: `1u32` is not Nikaia syntax.
4. **Change:** have the driver map an archived ADR in a `Found:` line to its live record when it files the issue. Failing that, add a facts line: "pre-push's adr-refs is red on any archived ADR; look it up in `docs/history/adr/README.md` before citing."
5. **What the issue lacked:**
   - `wrong I5`: it cites ADR-282 D2, an archived record. The live one is ADR-text-representation-v2 D2.
   - `wrong I7`: the suspected file `check_core_stmt.nika` only hands off. The binding happens in `check_binds.nika` `tuple_let`. The mechanism it suspected (`b` bound as `String`) was right.
   - `knowledge: Probes | Nikaia has no literal suffix such as `1u32`; type a number with `let x: u32 = 1`.`
6. Facts:
   - `Fact: Core | `nikaia test --bless --filter NAME` does not create the `.stderr` of a new refusal test; write it from `nikaia check FILE` run in `tests/compiler`.`
   - `Fact: Core | An ADR cited from an issue may be archived (pre-push adr-refs red); map it through `docs/history/adr/README.md` before writing it in code or tests.`
   - `Fact: Lowering and lower-std | A checker change to how a binding is typed can re-lower unrelated tool files (#2987 moved prover_loops.rs and tether.rs); commit them with the fix after the fixpoint build.`
7. Fact: none
