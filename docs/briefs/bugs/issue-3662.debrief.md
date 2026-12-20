1. **Most time:** the two background waits, the `lower-std` and build cycle and then `pre-push` with its expectations step over 967 tests. Turns cost little: the issue named the file and the line range.
2. **Looked up:** how the empty type `()` is written in the checker (`Ty::Tuple([])`, found in `ty.nika` `result_or_unit`). Also whether `state.jumps` covers `-> never` calls (it does, through `a_panic` → `a_never_call`), and the path rule for known tests (write `tests/NAME.nika`, from `known/README.md`).
3. **Checks run:** the issue's probe on a fresh build; a probe of the statement form, to decide whether refusing a `()` fallback in every position is right; a probe that diverging fallbacks still run; the `lower-std` cycle plus one fixpoint build; `test --known`; `cargo fmt`; clippy; `pre-push` with expectations. The fixpoint build was nearly free. Nothing was clearly wasted, though clippy over every target probably could have been limited to the compiler crate.
4. **Change to the brief:** say in Core that "returns nothing" is `Ty::Tuple([])` in the checker and that `state.jumps` already covers `panic` and `-> never` calls. Either one saves a grep round in any `??` or fallback fix.
5. **The issue:** complete. It had the probe, the expected message, the Part I section and a suspected cause with its settling check, and the cause proved right.
   - `knowledge: Core | In the checker the type of a call that hands back nothing is Ty::Tuple([]), compared with ==; there is no is_unit helper.`
6. Facts for the next builder:
   - `Fact: Probes | A test moved by nikaia test --known keeps its "// Known defect" first line (36 tests in tests/ do); leave it.`
   - `Fact: Core | target/fast/nikaia can predate HEAD at the start of a run even when the driver just built $NIKAIA_OLD; build before the first probe.`
7. `Fact: none`
