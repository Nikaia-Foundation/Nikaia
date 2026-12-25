1. **Most cost:** after the parser fix, the probe still drew NK1343. Tracing that to a nullable view not being copied cost the most: `substituted` drops the view for a `Nullable` binding, so my first `copies_as_a_view(held)` fix missed and needed a second cycle. The interruption also cost a cycle to restore `lowered.rs` and `emit_core_calls.rs`, and the full `it` run was cut off by the background time limit.
2. **Looked up:** ADR-330 D9 and NK1233, the warning on a bracket form decided by the signature. Also `copied_results` (ADR-views-v4 D12), the NK1151 leaf-arm sites a new `Expr` variant needs (7 matches), and how grammar type arguments are expanded (`grammar_types.nika`).
3. **Checks:** old-binary `lower-std`, the build cycle, probes t1, t2 and p1–p3, both new tests `--both-settings` (and on the unfixed compiler), filters type_arguments, grammar_a_rule, index, slice, generic and handed_back, a filtered `it` run, clippy, fmt, pre-push and the commit dry run. Wasted: the unfiltered `it` run (killed at the limit), `cargo test --lib parser::` (matched 0 tests), and `--bless`, which did not write the `.stderr`.
4. **One change:** builder.md should say that a fix whose steps all touch `lowered/` goes in one commit. `lowered.rs`'s `LOWERED_DIGEST` covers the whole lowered set, so `commit.nika` refuses a partial commit; I wrote a step-1 report for nothing.
5. **Issue lacked:**
   - `broke I4b`: the probe prints with `"${a ?? 0}"`, which is not interpolation in Nikaia (`f"{a ?? 0}"`).
   - `broke I7`: the cause named only the parser, unmarked; the parsed call still drew NK1343 in `check_core_call.nika`.
   - `rules-gap`: nothing said the bracket form draws NK1233 by design, so the test's `.stderr` was a surprise.
6. **Facts:**
   - `Fact: Core | lowered.rs's LOWERED_DIGEST names every lowered file, so commit.nika refuses a commit that stages some lowered files without lowered.rs; changes to lowered files go in one commit.`
   - `Fact: Lowering | A new Expr variant needs an arm in each exhaustive match (NK1151 in ast, bounds_derived, check_core_expr, names, node_numbers, views ×3) plus the id_slot arm in crates/nikaia/src/ast/mod.rs.`
   - `Fact: Core | nikaia run refuses a file in tests/compiler/tests that is not the project entry; copy the probe into a scratchpad project.`
   - `Fact: Core | test --bless did not write a missing .stderr for a warning-only test; write it from nikaia check's output, run in tests/compiler.`
   - `Fact: Lowering | substitute keeps a view-bound T that is bound to Nullable(..) as Nullable(Named{view:false}), so test the view with view_of_type(held), not held.`
7. **Work area:** `Fact: none`. No topic section was named, and I measured nothing.
