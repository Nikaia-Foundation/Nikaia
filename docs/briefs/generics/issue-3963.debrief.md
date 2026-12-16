1. **Most cost:** almost nothing. Reading the brief and one `git log --grep` for #3960 and #3961 showed the block. The run ended after four tool calls.
2. **Looked up:** nothing. The prompt already listed #3960 and #3961 as open.
3. **Checks:** one `git log -400 --grep` on the two dependencies. It found only step 1 (`e4c29754`) and an unrelated commit (`a591691b`), so it added nothing to the prompt's state list and was wasted. Then the cache and disk check at the end, which was required. No probe, build or test.
4. **Change that saves the most:** the driver should not hand a builder an issue whose `After #N` dependency the same prompt lists as open. Filtering it in `agent.nika` saves the whole run.
5. **Issue:** `complete`. It names its dependencies plainly ("After #3960 (and #3961 ...)"), and that is what made the block clear at once.
6. Fact: none
7. Fact: none
