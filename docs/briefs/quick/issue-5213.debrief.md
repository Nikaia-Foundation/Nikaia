1. Most time went into five `lower-std` + build cycles of 5-9 minutes each. Two were for a scope I dropped (lending locals, with a keep-plan change in `buffers.nika`), one for the `NK1154` wording, one for two unproved index writes.
2. I looked up the unmerged commit for #4984 on `queue/memory-gaps`, the keep plan (`untethered_*`), the view-change walk (`vc_lent_parts`), and what `lent_choice_viewed` and `a_lent_parameter` accept.
3. I ran probe matrices on the old and new binary, four test filters at both settings, clippy, fmt, unproved, pre-push and the fixpoint. Wasted: the first full round of tests and pre-push, since unproved then forced a code change; and `units::check`, which matched 0 tests.
4. Have `builder.md` say: run `scripts/unproved.nika -- --check` right after the first green build, before the long test filters. The brief could also list commits on other lanes' queues that touch the suspected function.
5. What the issue lacked:
   - `rules-gap`: it did not say that a local's plain name is refused in the same list, or that #4984, already fixed on another lane's queue, owns that; "the name alone is accepted" holds only for parameters the function lends.
   - `rules-gap`: it named no escaping shapes (a list returned or leaving its block), which decided the scope.
   - The suspected cause was right but partial: `check_core_list_literal` also hands the arms over first.
6. Traps:
   - Fact: Probes | A fix that lends a local into a container needs probes where the container leaves its block, loop or function (returned, in a struct, in a tuple, pushed outward), since each can turn a clean refusal into NK1343.
   - Fact: Core | Before building, run `git log --all --grep='#N'` for neighbouring open issues labelled `wip`, since their fix may sit on another lane's `queue/*` branch.
   - Fact: Core | `nikaia test --bless` did not write a missing `.stderr` for a refused program; create it empty first (2026-12-26, run of issue-5213).
7. For the next builder in this area:
   - Fact: Checker and views | Views in list literals: `check_core_args_lent_elements` (check_core_args.nika), `chosen_from_what_is_lent` and `lent_choice_viewed` (check_arm_leaves.nika), `check_core_stmt_lent_parts_viewed` (check_core_stmt.nika), keep plan `untethered_struct` (buffers.nika).
   - Fact: Checker and views | Accepting choices of locals in such lists turned nine escaping probe programs into NK1343, even with list items added to `untethered_struct` (2026-12-26, run of issue-5213, not committed).
