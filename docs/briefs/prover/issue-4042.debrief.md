1. **Most cost:** almost nothing. The prompt's state list showed "Needs #4041" as open, so the run ended after two turns: reading the brief, then writing the report.
2. **Looked up:** nothing. The prompt already held the dependency's state.
3. **Checks:** I read the brief and the disk figures. None were wasted. I didn't run the probe, because the open dependency ends the run first.
4. **Change:** the driver should not hand out an issue whose `Needs #N` is open in the state list it builds itself. It has that data when it writes the prompt, and a blocked start still costs a run.
5. **Issue:** complete. It names its dependency plainly, which is what let the run stop at once.
6. Fact: none
7. Fact: none
