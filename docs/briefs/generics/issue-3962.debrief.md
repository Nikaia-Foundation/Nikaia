1. **Most cost:** the background test and pre-push runs (about 10 minutes) and finding my way around the checker's call sites. The `nikaia fmt` detour cost several turns: it rewrote lines in five files that weren't mine, so I had to restore the files and reformat only my own changes by hand.
2. **Looked up:**
   - where NK1164 is emitted (`check_reports.nika`, `check_compare.nika`)
   - the checker hook after the walk (`check_walked.nika` calling `check_crossings_language_impls`)
   - `CheckComparable`'s `totally`/`orders`/`hashes`/`clones`
   - `ParsedView` and `CheckWorld.beside`/`here_at`
   - `Ty::Var` shows as `$T`
   - how `nikaia explain` works

   The brief named `traits.nika` but not the checker hook, and that hook was where the work actually went.
3. **Checks run:** the 12-shape probe matrix on `$NIKAIA_OLD`, the build cycle, the fixpoint, the three new tests plus the fails-before run, a 222-test trait/bound/impl/generic filter, clippy, and pre-push (921 expectations).
   - Wasted: the first `nikaia fmt` pass, and `nikaia explain NK1397`, which can't print a code entry.
4. **Change:** before a builder starts, the driver should run `grep -c 'NK<code>' crates/nikaia-compiler/src/*.nika` on each code the issue reserves. A code that is already emitted means the issue is a decision, not ready.
5. **What the issue lacked:**
   - `wrong I6`: NK1397, reserved for this issue, was already taken by the grammar label refusal (3d8886d0, #3966).
   - `wrong I8`: the "Done when" asks `nikaia explain NKnnnn` to print an entry, but no code has an explain text.
   - `broke I5`: there is no probe of its own beyond #3989's.
   - `broke I11`: the files list misses `check_walked.nika`/`check_crossings.nika` (the hook after the walk) and `types.nika` (D3).
6. **Traps:**
   - Fact: Core | `nikaia fmt` on traits.nika, types.nika, check_core_call_on.nika, check_crossings.nika or check_walked.nika rewrites lines already on HEAD (multi-line `if` conditions), so format only your own hunks.
   - Fact: Core | `nikaia explain` reads rustc's JSON on stdin; no NK code has an explain text, and the only entry for a code is Part III's table.
   - Fact: Checker and views | before using a reserved NK code, grep `crates/nikaia-compiler/src/*.nika` for it, because another lane may already emit it (NK1397, 2026-12-16).
7. **Work area:**
   - Fact: Checker and views | refusals that need the whole file and CheckState (NK1249, NK1398, a trait parameter's bound) run after the walk from `check_walked_walk` (`check_crossings_language_impls`, `check_crossings_generic_traits`).
   - Fact: Checker and views | D6 mismatches are collected in `check_calls.nika` `read_off_bounds` and reported by `a_bound_with_other_arguments` (cff94520, 2026-12-16).
   - Fact: Tests and the gate | pre-push's expectations step ran 921 tests in about 8 minutes (cff94520, 2026-12-16).
