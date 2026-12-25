1. **What cost the most:** nothing. Reading the brief took one turn and writing the report took one more. The prompt already gave each dependency's state (#3363 open, #3387 open), so the run could end blocked before any edit.
2. **What I had to look up:** nothing. The prompt's state list was enough. I don't know what #3363 is about, since only its number and state were given and its title wasn't. My report could only name it by number.
3. **Checks:** I ran none, so none were wasted. I skipped the probe because an open dependency ends the run on its own.
4. **The one change that would save the most:** the driver shouldn't start a run for an issue whose comments name an open `#N` as blocking. Two comments on #3357 already said it waits for #3363 and #3387, so this whole run (a brief, a session, a report) bought nothing.
5. **What the issue lacked:**
   - `broke I<n>` (dependency rule): the body has no `Needs #3387` / `Needs #3363` line. The dependencies live only in comments, and the status label must still say `ready`, or the driver would not have queued it.
   - `rules-gap`: the open dependency #3363 is named by number only. Its title (or a one-line summary) in the state list would let a report name it properly.
6. **Fact:** Core | Before reading anything beyond the brief, look at *State of the issues named above* in the prompt: an issue that a comment says is blocked on a `#N` listed there as open ends the run at once with `Result: blocked`, `Gate: green` and `Needs: #N`.
7. **Fact:** none. I did no work in the Measuring or Lowering area, so I have no new figure; the issue's own figures (395.5 instructions and 7.05 mispredictions a row at 11c4b3f3) are still the starting point.
