1. **Most cost:** nothing much. The run took two tool calls: one to read the brief, one to write the report. The answer was in the prompt: the issue's last comment names #4551 as what it needs, and the *State* list shows #4551 open.
2. **Looked up:** nothing. The brief and the prompt held the issue, its comments and the state of the issue it depends on.
3. **Checks:** I ran none. No probe, build or `git log` was needed, because an open dependency ends the run before any work. None were wasted.
4. **Change that would save the most:** the driver should not start an issue at all when one of its comments says `Needs: #N` and #N is open. Today it seems to read `Needs:` only from a run's report field, so a supervisor's `Needs:` written in a comment did not stop it from starting this run.
5. **What the issue lacked:**
   - `rules-gap`: when an issue is set aside on a dependency, nothing makes the `Needs #N` line go into its body, where builders and the driver check first. Here it sat only in a comment, while the *Goal* and *To build* still read as if the work were ready.
   - `broke I7`?: possibly. The body still gives the split across threads as the suspected cause, though the first comment ruled it out. I can't see whether the body was meant to be rewritten.
6. `Fact: Core | An issue whose latest comment says "Needs: #N" or "Continued after #N" is blocked while #N is open, even when its body reads as ready; check the comments against the State list before anything else.`
7. These come from the earlier run's comment on #4534 (measured 2026-12-21 at 0e8cc8604), not from this run:
   - `Fact: Benchmarks Game | fannkuch-redux at n 10, one thread each: speed.nika 83.5 ms vs C #6 66.1 ms (1.26x); at n 12, 11.09 vs 9.11 s (1.22x); wall medians of 31 interleaved rounds, 2026-12-21, 0e8cc8604.`
   - `Fact: Benchmarks Game | speed.nika's gap to C #6 is not its split into n blocks (it scales 3.71x on four threads, C 3.46x); about 40 % of the gap is C working out the next permutation before the flip, which speed.nika waits on #4551 to copy (2026-12-21, 0e8cc8604).`
