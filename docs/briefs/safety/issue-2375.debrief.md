1. **Most turns:** the NK1185 and NK2105 refusals in the new `OutsideProof` code took the most turns. `leads.get(..) ?? BTreeSet()` mixed a borrowed value with a fresh one, and `source ??` was used inside a loop. After that came the run of the 66 touched tests and checking that its 3 failures were already red on develop.
2. **Looked up:** where guards are desugared (`return x if c` becomes `Stmt::Expr(If{else: null})`, in tree_build `guarded`), the helpers `raw_sink_parts`, `raw_sink_name` and `outside_source_named`, and how `prove_run` copies the pre-pass result into `state.outside`. The brief could have named all of these.
3. **Checks run:**
   - Useful: 15 probes on the old and new binaries, the fails-before run of the new test, `lower-std` and its fixpoint, `pre-push`, and the commit dry run.
   - Partly wasted: the touched-test run of 66 filters, because 3 of its failures were already red on develop. Rerunning them on the old binary cost one long run.
   - Fully wasted: my first try passed test names as positional arguments, which `nikaia test` refuses; it wants `--filter`.
4. **One change:** keep in builder-facts a list of the tests currently red on develop, or have the driver hand it over. Then a builder does not spend a run proving they predate its change.
5. **What the issue lacked:**
   - `broke I7`: the issue does not say that D14's "whatever its arguments are" is unsound for a function that returns a parameter it has guarded. The refinement I added (`leads`) needs an owner decision on the ADR text.
   - `knowledge: Core | nikaia test takes --filter NAME, never a bare test name.`
   - `knowledge: Lowering | in compiler .nika, map.get(k) ?? Fresh() draws NK1185; write map.get(k)?.clone() ?? Fresh().`
6. **Traps for the next builder:**
   - `Fact: Core | a_manifest_allows_untrusted_paths_per_operation_and_source, migrate_views3_writes_keep_from_the_ledger and nikaia_test_warms_the_program_std are red on develop at c75ae5c36; rerun them on the old binary before blaming your change.`
   - `Fact: Lowering | a value read with ?? inside a loop draws NK2105; compute it once before the loop.`
