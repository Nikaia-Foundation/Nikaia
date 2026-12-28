1. **What cost the most:** little did; the run took about 10 turns. Two things slowed it. The issue gives `crates/nikaia-std/src/compiler/keep.nika`, which no longer exists, and the item it asks for was already built under the overwrite issue (#2858). I needed one `git log -S` to see that.
2. **What I looked up:** where `keep.nika` lives now (`crates/nikaia-compiler/src/`). I also searched the history for the commit that added `swap_remove` to `SHEDS`. The brief could have named the existing test `a_swap_remove_frees_the_buffer_it_takes`.
3. **Checks run:**
   - `git log -S'"swap_remove",'` found the fix commit; it decided the run.
   - The existing test, run on `$NIKAIA_OLD`, passes.
   - dhat on three builds: `swap_remove`, `remove(0)`, index overwrite. Two of them were needed to show the 345 KB peak is shared by all shapes.
   - None were wasted. I did not build, did not run `lower-std` and did not commit.
4. **One change that would save the most:** before writing a brief, the driver (or builder.md's first step) checks the *To build* item against HEAD. That means grepping the named constant or entry. "Already built" would then be caught before a run is spent on it.
5. **What the issue lacked:**
   - wrong I5: its path `crates/nikaia-std/src/compiler/keep.nika` and line numbers are stale since the compiler moved into its own crate (#3660).
   - rules-gap: no rule asks whoever files or queues an issue to check that its fix is not already on `develop`. #2856 duplicates the `swap_remove` part of #2858, and the #2858 commit says `Fixes #2858` only.
   - knowledge: Measuring | dhat peaks of these keep tests are about 54 KB higher than in late November, and the rise is the same for every shape.
6. Fact: Core | A commit that fixes two issues at once must name both in `Fixes #A, #B`, or the other stays open and is queued for a builder again (#2856 was fixed under #2858).
7. Fact: Measuring | dhat peak of the keep tests in `tests/compiler/tests/`: `nikaia build` the program in a scratch project, then `valgrind --tool=dhat target/nikaia/bin/p` and read `At t-gmax`.
   Fact: Measuring | On 2026-12-21 at fa6d3e8f6 (dev profile, valgrind 3.22) the peaks were:
   - `a_swap_remove_frees_the_buffer_it_takes`: 344,848 B
   - its `remove(0)` twin: 345,424 B
   - `a_frame_keep_holds_buffers_whose_views_died`: 345,424 B

   At the #2858 fix (2026-11-28) the same tests measured about 291 KB, against 17.8 MB before that fix.
