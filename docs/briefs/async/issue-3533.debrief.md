1. **Cost:** waiting on the filtered `tests/compiler` run with six `--filter`s (about 400 programs). That run was what turned up the one test left.
2. **Looked up:** #3532's report, to get the list of refused programs (it was empty, since #3532 had rewritten them all), and the ADR-wait-order-v1 D2/D8 wording in the NK2720 help. The brief could have said that #3532 already rewrote the 18 tests.
3. **Checks:**
   - Useful: the filtered run (found the test); the run over the 16 channel tests the name filters missed; `tests/language` (404 passed); `check examples/http`; pre-push.
   - Wasted: none really, though `tests/language` and the http example were already known green from #3532.
4. **Change that would have saved the most:** when a follow-up issue depends on a check that a fix run just landed, the brief should quote that run's `Tests:` line, which lists what was refused and what was rewritten. Then the builder starts by hunting what that list missed, not by rebuilding it.
5. **What the issue lacked:**
   - `broke I5`: *To build* item 1 points at #3532's list, but every program on it was already rewritten, and the issue does not say so.
   - `knowledge: Tests and the gate | a test that writes a child program as a string is not seen by a grep for refused files, only by running it under nikaia test`.
6. **Traps:**
   - Fact: Tests and the gate | A new whole-program check can refuse child programs that tests write as strings and run with `nikaia run`; only running those tests (e.g. `--filter task`) shows it, never `nikaia check` on the test file.
7. **Next builder in this area:**
   - Fact: Async and channels | On 2026-12-13 (eafb6f53) every `tests/compiler` program using a channel passes ADR-wait-order-v1; a quick rescan is `nikaia test --project tests/compiler --filter channel --filter async --filter send --filter race --filter task --filter reply`, plus the tests that `grep -lE 'channel::|\.send\(|recv\('` finds outside those names (16 more).
