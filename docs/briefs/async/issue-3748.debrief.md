1. **What cost the most:** the run before this one did all the work but committed none of it. So this run first had to review a large dirty tree. Next came the test `.stdout` files: the dumps held a raw pid and absolute tmp paths, so I had to change the test to print `PID` and `TMP` before blessing. Last, pre-push failed twice on the final commit: once on ADR citations, once on `cargo fmt` of one `project.rs` test I edited after formatting.
2. **What I looked up that the brief could have handed me:** how `check-adr-refs.nika` finds a decision (only `##`–`####` headings); that Nikaia refuses `if let` (use `match`); that `fs::read(...)?` inside a call does not parse; and how `moved()` runs its tasks on pool threads.
3. **Checks run:**
   - Run: the lower-std cycle and its fixpoint, `nikaia test --filter task_view_`, the std test, `project::tests::`, the quit-signal tests and clippy (Linux plus a cross check for Windows), workspace clippy, and pre-push, three times.
   - Wasted: the fails-before run with `$NIKAIA_OLD`, because that binary was built from the dirty tree. Two of the pre-push runs failed for reasons a `cargo fmt` right before staging and a heading check would have caught.
4. **One change that would save the most:** builder.md should say that a run which runs out of turns commits its verified steps as it goes (`Part: #N`), and never leaves the whole issue uncommitted for the next run.
5. **What the issue lacked:**
   - `knowledge: Core | a task started through task::moved is polled on pool threads, so a thread-local "current task" must travel in the future (Polled), not in the thread.`
   - `rules-gap`: no rule asks an issue whose ADR is new to check that its decisions are citable headings. ADR-tasks-view-v1 wrote them as bold paragraphs, and every `Dn` citation failed pre-push.
   - `rules-gap`: the Windows half (Ctrl+Break) had no primitive and no probe in the issue.
6. **Traps the next builder will meet:**
   - Fact: Core | check-adr-refs only counts a decision written as a `##`–`####` heading `Dn`; a bold `**Dn.**` paragraph makes every citation of it "no such decision".
   - Fact: Core | `$NIKAIA_OLD` may be built from a dirty tree left by an earlier run, so a fails-before run with it proves nothing; say so in the report.
   - Fact: Syntax gaps | Nikaia refuses `if let` ("A condition can't bind a name"); bind a nullable with `match x { null => …, v => … }`.
   - Fact: Core | a test that prints a pid or a temporary path must replace them (`PID`, `TMP`) before its `.stdout` is blessed.
7. **Next builder in this area:**
   - Fact: none — my brief named no topic section and I measured nothing.
