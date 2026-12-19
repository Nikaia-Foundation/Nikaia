1. **What cost the most:** a second bootstrap cycle. My first fix asked `no_integer_is` on `Seen[i64]` and so falsely refused `a_seen_field_is_written` (`Row { seen: k.get() }`). I only saw it in the filter run after the build. Second was tracing where `SharedMut(5)` becomes `SharedMut[?]` (`CheckState::hull` in check_reports.nika).
2. **What I looked up:** what `an_open_number_where_none_fits` guards on (check_numbers4.nika), where a `let` records flow facts (`check_core_stmt_let`, `open_elements`), and that `Ty::unseen()` strips the `Seen` stamp (ADR-281 D22/D24). The brief could have named the first two files.
3. **Checks:**
   - Useful: probes on `$NIKAIA_OLD`, the new tests against old and new, the filters seen/lock/shared/hull/open_number, the fixpoint `lower-std`, pre-push.
   - Wasted: the first `--bless`, which did not create the missing `.stderr`; I had to create an empty file first.
   - The commit.nika run printed pages of its own NK1308 warnings before its useful output.
4. **One change:** builder.md should say that a new refusal in a shared check must be probed first against the tests of the stamped forms (`Seen[T]`, views), the `seen` filter included.
5. **Issue lacked:**
   - `rules-gap`: it named no suspected function. `an_open_number_where_none_fits` plus the hull typing would have saved the trace.
   - `knowledge: Lowering | An open number inside a hull is typed SharedMut[?], so get() returns Seen[?] and plain is_unknown() checks miss it.`
6. **Traps for the next builder:**
   - Fact: Core | `nikaia test --bless` does not create a missing `.stderr`/`.stdout`; touch an empty file, then bless.
   - Fact: Core | The output of `scripts/commit.nika` starts with many NK1308 warnings about itself; read from the line "hunks of the listed sources" on.
   - Fact: Lowering | A check that asks `no_integer_is(want)` must ask it on `want.unseen()` when the value is a `Seen` read, else `Seen[i64]` targets are falsely refused.
7. **Topic section:** Fact: none
