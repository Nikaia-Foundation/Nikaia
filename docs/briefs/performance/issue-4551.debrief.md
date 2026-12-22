1. **Most cost:** finding the program. The probe's `speed.nika` (with `digits`/`TURN`) wasn't on `develop` or `origin/main`. A `git log --all -S'digits.lt'` ran past the 120 s timeout. It did, though, name 9566ac047, which is only on `origin/queue/fannkuch`.
2. **Looked up:** how the lane queues work (`docs/supervisor.md`, the `queue/<lane>` refs) and which branch holds the fannkuch lane's work. The brief could have named the branch and its tip commit.
3. **Checks:** I compared `develop`, `origin/main` and the queue branch, probed `Fixed.lt` on `develop` (it works) and ran `nikaia check` on the queue's `speed.nika` with `develop`'s compiler (NK1127, NK1298), which settled it. The searches of the scratchpads and the whole filesystem for `speed*.nika` were wasted.
4. **Change that would save the most:** the driver should not queue an issue in a lane whose base lacks the issue's files. When the probe's program sits on another lane's queue ref, it should hold the issue until that ref lands, or route it to that lane.
5. **What the issue lacked:**
   - `broke I5`: the probe is described as edits to a file version that `develop` doesn't have. It gives no branch or commit, and no snippet copied whole.
   - `rules-gap`: no rule asks an issue filed from a lane's queue work to name the queue ref and the commit its probe ran on.
6. `Fact: Core | A program or std change named in an issue may exist only on another lane's origin/queue/<lane> ref; check git branch -a --contains on the commit its Found names before planning, and a probe that develop's compiler refuses there is blocked on that queue landing.`
7. **Benchmarks Game:**
   - `Fact: Benchmarks Game | fannkuch-redux's current speed.nika (vector counts, C #6's flip, comptime TURN tables) is on origin/queue/fannkuch at 7f1c18c37, not on develop at b7d849e93 (2026-12-21); develop's compiler refuses it with NK1127 on a comptime Array[simd::Fixed[u8, 16], 16].`
