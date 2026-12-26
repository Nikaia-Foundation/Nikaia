1. **Most cost:** reproducing the bug. The issue framed it as std's tier pass typing an unannotated `mut` literal. I re-lowered a `git archive` copy of std, which gave `String::from` because the real reassignments are f-strings. Only a literal-only variant failed, and only a two-file user package showed it is a cross-file `String?` defect. Tracing it into `check_wrap_for` (check_overflow.nika) took the next most turns.
2. **Looked up:**
   - ADR-282 D3/D12/D22 (text tiers, published positions).
   - Where the "bound to the literal" note lives (`a_view_kept`, check_exprs.nika).
   - That text tiers are decided per file (`tier_beside_calls`, text_tiers.nika).
   - That `nikaia test` filters with `--filter`, not a positional name.
3. **Checks:**
   - Run: the probe matrix (7 shapes) on the old and new binaries, the lower-std cycle and fixpoint, the new test with `--both-settings` (also on the old binary, where it failed), 15 related NK1102 programs, `cargo fmt`, and pre-push.
   - Wasted: the uncached std re-lowering of the `git archive` copy, and one positional-filter `nikaia test` loop that printed nothing.
4. **Change that would save the most:** have builder.md say "reproduce first in the smallest user program (one file, then two files) before re-lowering std". A user package takes seconds; a std re-lower takes minutes.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause, "std text-tier pass on an unannotated mut literal", is false. The defect is neither std-specific nor about `mut`: `check_wrap_for` wraps a literal-bound view into a kept `String?` of another file.
   - `broke I5`: the expected result was missing. ADR-282 asks for NK1102, as for a `String` parameter. The issue gave no shape that should build or be refused.
   - `broke I7`: no settling check was named, e.g. "does a one-file program fail too?", which would have split per-file tiers from the checker in one run.
6. Traps the next builder will meet too:
   - Fact: Core | `nikaia test --project tests/compiler` takes `--filter TEXT` (repeatable), not a positional test name, which it rejects with "unexpected argument".
   - Fact: Lowering | Text tiers are decided per file. A literal-bound name passed to a published `String`/`String?` parameter of another file must be refused NK1102, while in one file the tier pass makes it `String::from`. So a cross-file probe is needed for any text-tier bug.
   - Fact: Lowering | `check_wrap_for` (check_overflow.nika) returns `Constructor` for any non-null value going into a `T?` and does not ask view versus owned. Callers must screen views before it, as check_arguments.nika now does for kept `String?`.
7. Fact: none. No topic section was named, and nothing was measured.
