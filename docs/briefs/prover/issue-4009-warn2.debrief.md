1. **Most time:** two lower-std/build cycles of about 10–15 minutes each. The second was needed only because pre-push's `walk-version` check wanted `WALK_VERSION` raised, and I learned that only after the first cycle and a full pre-push (945 expectations).
2. **Looked up:** where the `unproved-checks` setting is parsed (`project_settings.nika`), the gate in `project_check_check`, the Rust host `bounds_report::unproved`, and the spec paragraph and code-table spot for NK1316. The brief could have named all four along with the ADR commit 00ceeaa9d.
3. **Checks run:** the new test plus the NK1313 and item-1 tests, the fails-before run on `$NIKAIA_OLD`, fmt, clippy, pre-push twice, and `--unproved-checks=warn` and `--bounds` on the four packages. Wasted: the first full pre-push, whose expectations step ran again in the second.
4. **One change:** in builder.md's cycle, say that any edit to `bounds_*`, `prove*` or `prover_*` also raises `WALK_VERSION` in `bounds_proven.nika` before the first cycle (x or y, by the D19 rule).
5. **What the issue lacked:**
   - `broke I3`: *Files and limits* left out `project_settings.nika`, `project_check.nika` and the Rust host `crates/nikaia/src/bounds_report.rs::unproved`.
   - `knowledge: Prover | the refusal walk behind unproved-checks does not prove through loops (ADR-prover-loops-v1 D10), so sites the --bounds report names under D3 can stay silent at warn.`
6. **Traps:**
   - `Fact: Prover | a change to any bounds_*/prove*/prover_* file needs WALK_VERSION raised in bounds_proven.nika (pre-push walk-version), which re-proves std once more; raise it before the first cycle.`
   - `Fact: Prover | NK1313/NK1316 come from bounds_report_unproved, reached via ProjectCheckHost::unproved_checks (project.rs) and bounds_report.rs::unproved, which walks without through_loops.`
7. **Next builder in this area:**
   - `Fact: Ledger and bounds proofs | NK1316 at unproved-checks=warn: check --unproved-checks=warn on packages db, json, yaml, logic gives 0 sites; logic's --bounds report names SvSimplex.resumed at 4 sites (sv_simplex.nika 1627-1635), proved only through loops (2026-12-19, fe0aec73).`
   - `Fact: Ledger and bounds proofs | measure the sites per package with check --unproved-checks=warn src/main.nika | grep -c NK1316, against check --bounds ... | grep -c "another package may write".`
