1. **Most turns:** getting the probe to run. The issue's one-line snippet does not parse (it puts `throws` before the result type, has no newlines around `if` blocks, and calls `Error(...)` as a function). Then `probe.nika --file` refused my scratchpad path. That was four turns before the real check.
2. **Looked up:** how to write `async(handle)` and declare an error type. An existing test, `async_fail_handle_fallback_join_unwrapped.nika`, turned out to be the issue's probe word for word. If the brief had named it, the run would have taken two turns.
3. **Checks run:** the binary-age check (useful), three failed probe tries (wasted), `git log --grep` (found 8c6df5733), the one filtered `nikaia test` (useful), and the disk figures.
4. **One change:** the issue-filing driver could grep `tests/compiler/tests/` for the Found's function body before it files the issue. Builders could also run that grep in their first turn. This issue would never have been filed.
5. **What the issue lacked:**
   - `broke I13`: it was filed after the fix under #2799 had landed, together with a test that pins it.
   - `broke I5`: its probe is not a runnable program (wrong `throws` order, `Error(...)` is no function).
   - `knowledge: Probes | async tests named async_fail_handle_* hold the canonical handle, join and fallback shapes; grep them before writing a probe.`
6. Traps:
   - `Fact: Core | probe.nika --file takes only a path below the checkout (e.g. target/), so a scratchpad file is refused; run a scratch project directly with target/fast/nikaia run src/main.nika.`
   - `Fact: Probes | Nikaia has no Error(...) constructor; a probe that throws declares struct Bad {} with impl Error for Bad { fn message(ref self) -> String }.`
   - `Fact: Probes | a probe.nika snippet joined with ; still needs newlines inside if blocks; write it as a file when it holds blocks.`
7. `Fact: none`
