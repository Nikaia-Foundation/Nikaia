1. **Most turns:** tracking down the issue's baseline "after 11be3458". The short hash is in neither HEAD nor a plain fetch of `develop`. A grep for `#4297` on `develop` found nothing, and the "by number" hits came from #3399. The commit turned up only after I fetched each queue ref, on `queue/performance`. That took about 6 turns.
2. **Looked up:** where the #4297 commit lives (`queue/performance`), and whether `prover_arena.nika` already numbers its variables. The brief could have given the dependency's state and its location.
3. **Checks:** `git log --grep`, `git fetch` of `develop` and of four queue refs, `merge-base --is-ancestor`, a grep for `var_ids` and `BoundsChanged`. None were wasted, though the first `develop` fetch only updated FETCH_HEAD, not `origin/develop`, which misled me for one turn. I built nothing and ran no probe.
4. **One change:** the driver's *State of the issues* line for #4297 could say "Part commit 11be34584 on `queue/performance`, not on this lane". Better still, it could hold back an issue whose text says "Follow-up of #N" or "After <sha>" while #N is open.
5. **What the issue lacked:**
   - `broke I3`: the dependency on #4297 is written as "Follow-up of" plus a bare commit hash, never as `Needs #4297`.
   - `rules-gap`: no rule asks an issue that quotes a baseline commit to say which branch holds it, or whether it is on `develop`.
   - `knowledge: Core | A commit an issue cites may sit only on another lane's queue ref; git fetch origin queue/<lane> and git log FETCH_HEAD --grep find it.`
6. **Traps:**
   - Fact: Core | `git fetch origin develop` alone updates only FETCH_HEAD here, so `origin/develop` stays old; read `git log FETCH_HEAD`, or fetch with an explicit refspec.
   - Fact: Core | An issue that is a "Follow-up of #N" whose base commit is not on HEAD (`git merge-base --is-ancestor SHA HEAD`) is blocked on #N, even without a `Needs` word.
7. **Work area (solver arena and bounds walk):**
   - Fact: Solver | 11be34584 (`queue/performance`, Part of #4297, 2026-12-20) changes `packages/logic/src/prover_arena.nika`: `var_names` is dropped, `variable_numbers`, `by_name` and `variable_node` are added; build #4335 on top of it.
   - Fact: Solver | Figures from 11be34584's commit message, not re-measured: callgrind `check` of a fresh copy of `byteset_every_search_is_the_byte_by_byte_one.nika` gives 1,747,428,007 Ir and 3,986,532 allocator calls; `scripts/gate.nika` gives 1,017,653,565 Ir and 3,016,976 calls.
