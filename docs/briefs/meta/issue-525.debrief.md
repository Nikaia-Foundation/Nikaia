1. The two background runs cost the most time: the build and `lower-std` cycle, then clippy, `it` and pre-push with its 1101 expectations. Few turns were lost; one edit round went on reverting an unrelated `fmt` hunk in `check_kinds.nika`.
2. Looked up:
   - ADR-321 D16-D19.
   - The run-time words for a negative index (`crates/nikaia-std/src/index.rs`).
   - The reporter for a stopped run (`a_build_time_run_that_stopped_at` in `check_reports.nika`).
   - Where the bounds are read (`raised_bounds` in `check_kinds.nika`).
3. Checks run:
   - Both new tests on the old and the new binary, the `lower-std` fixpoint, clippy, `it` for `build_time` and `comptime` (100 passed), and pre-push.
   - Little was wasted. The fixpoint's extra `cargo build` had nothing to do (0.13 s), and pre-push's expectations ran the two new tests again.
4. Change to the brief: resolve the conflict over GitHub. The brief says to post issue comments with `gh api`, while `builder.md` says builders have no GitHub access. I followed `builder.md` and posted nothing. It cost little here, so no change would have saved much.
5. What the issue lacked:
   - `rules-gap`: item 1 gave the wanted words only for an index past the end. A negative index (`XS[-1]`) took the same `NK1165` path but has another run-time sentence, *the index is -1*.
   - `rules-gap`: item 2 named no file or function for the bound check, though item 1 did for its refusal.
   - My report says `Issue: complete`; these two points are smaller than a missing requirement, but they belong here.
6. Traps:
   - Fact: Core | `nikaia fmt` on `check_kinds.nika` also re-indents an old broken `if` head in the `name == "char"` branch, so revert that hunk until #4100 lands.
   - Fact: Core | An index out of bounds has two run-time sentences: a negative one says `the index is N` without the length (`crates/nikaia-std/src/index.rs`), any other says `the len is L but the index is N`.
7. For the next builder in this area:
   - Fact: Build-time code | A folded `comptime` is refused in `build_time_value` (`check_host.nika`), a compiled run that stopped in `a_build_time_run_that_stopped` (same file); both report through `a_build_time_run_that_stopped_at` (`check_reports.nika`), where `at` = -1 means no stop line is known.
   - Fact: Build-time code | `steps` and `ram` are read in `raised_bounds` (`check_kinds.nika`), and a run past them is reported by `a_build_time_run_over_its_bound` (`check_buildtime2.nika`).
