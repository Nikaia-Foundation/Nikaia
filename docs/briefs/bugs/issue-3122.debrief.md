1. **What cost the most:** getting the probe to run, not the bug. `probe.nika --file` refused my scratchpad path. Then I guessed the syntax wrong: Nikaia has no `error Boom {}` declaration. I found the right form by grepping the existing `within:` tests, and that also turned up the fix.
2. **What I looked up:** how a user error type is declared (a `struct` with `impl Error`) and how a throwing function is written (plain `throws`). Grepping `tests/compiler/tests` for `within:` would have shown me both and the fixing test in one step.
3. **Checks:** a check that the binary is newer than HEAD (useful), the first probe (wasted on the path refusal), the second probe (wasted on the wrong syntax), a `git log` grep (did not find the fix, whose subject has no "within"), the grep of the tests (found it), and one `nikaia test --filter` run (needed). Two of the six were wasted.
4. **One change that would save the most:** in the generated brief, before the first probe, grep `tests/compiler/tests` for the Found's distinctive snippet (`within:`, the error text). A duplicate filed from the same run (#3127 came after #1237's run) would show up at once.
5. **What the issue lacked:**
   - `broke I5`: the Found gives a one-line snippet without its declarations (`fails`, `Boom`), and the line as written does not parse. A whole, runnable program was needed.
   - `rules-gap`: no rule asks the driver to look for a twin issue filed from the same `Found:` text. #3127 holds the same Found and was fixed three days before this run.
6. **Traps:**
   - Fact: Probes | `scripts/probe.nika --file` takes only a path relative to the working directory (copy the file under `target/`), so scratchpad files go through `cd $S && nikaia run F.nika` instead.
   - Fact: Probes | A user error is a `struct` with `impl Error for T { fn message(ref self) -> String }` and a throwing function is declared plain `throws`; there is no `error Name {}` form.
   - Fact: Core | A Found filed by the driver can be a twin of a later issue fixed already: `grep -rl` a distinctive token of the probe in `tests/compiler/tests/*.nika` before building.
7. Fact: none
