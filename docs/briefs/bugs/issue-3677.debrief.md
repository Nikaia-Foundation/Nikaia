1. **Most cost:** waiting on the build cycle (two `lower-std` runs plus the build, then a fixpoint build) and the test and pre-push runs. In turns, the most went to tracing how touches flow through the code: `check_walks` → `touch.nika` → `order.nika` → `ledger.nika` text. Running `nikaia fmt` on whole files also cost a hand revert, because it reshaped `check_walks.nika` (the pre-#2976 `if`-head layout).
2. **Looked up:** the text of ADR-281 D39; which functions decide whether two tasks race (`verdict_beside` and `open_order`, against `verdict` for statements in one line); and that touches are serialized as `kind(param) access`, with `how` written as the access word.
3. **Checks:** shape probes (a–i) on the old binary, which were all useful; one build cycle plus the fixpoint; `--known`; six test filters; clippy; pre-push with expectations. Mostly needed. The second fixpoint build was only needed because I reverted the fmt hunks in the middle of the cycle, so the fmt slip caused it.
4. **One change:** in the facts, say "run `nikaia fmt` on a scratch copy, then copy in only your hunks". Today the fmt fact says to fmt every changed file and only later warns about the 116 files still in the old shape.
5. **What the issue lacked:**
   - `knowledge: Core | A fix that exempts something from the task race check belongs in order.nika verdict_beside (tasks only), never in Reached::conflicts_with, which also orders statements in one line.`
   - `broke I7`: the suspected cause named only `check_walks_door_on`. The same cause also lives in `touch.nika` `door_at`, the function form, which the issue did not name.
   - Otherwise the probe and the expected output (from the supervisor's comment) were enough.
6. **Traps:**
   - `Fact: Core | Running nikaia fmt on check_walks.nika (one of the pre-#2976 files) re-indents a dozen if-heads; fmt a copy, or revert those hunks before the cycle, or a fixpoint build is lost.`
   - `Fact: Probes | scripts/probe.nika --file refuses a path outside the working directory (/tmp); put probe files under target/<name>/.`
7. **Work area (races and lock doors):**
   - `Fact: Races and locks | A lock door's race reach is set in check_walks.nika check_walks_door_on (locals) and touch.nika door_at (parameters); tasks are judged in order.nika verdict_beside, and --races labels come from meeting_status.`
   - `Fact: Races and locks | A new Touch.how word needs ledger.nika touch_of to parse it; Touch::text in ty.nika writes it unchanged (2026-12-20, 27dc7b96).`
