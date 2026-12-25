1. **Most time:** the build cycle. The old binary's `lower-std`, the build and the new binary's `lower-std` took about 10 minutes; tracing the cause took about 5 turns.
2. **Looked up:** where NK2127 is raised (`check_walks_values_untouched` takes only NoTouches and UnknownResource), and whether ADR-async-v7 D46 limits NK2127 to calls with no touch set. It does, so I fixed the NK2104 side rather than adding a warning. The issue gave me `order.nika reduce` and both function names, which saved most of the search.
3. **Checks:**
   - Ran: the probe and a variant with a literal option, the new test on `$NIKAIA_OLD` (failed, as it should), one cycle, a second build and `lower-std` (fixpoint), `test --both-settings --filter races_file`, `test --filter races`, pre-push, and the commit dry run.
   - Wasted: the first run of the new test before its `.stderr` existed. It passed trivially because the program simply ran.
4. **One change:** the brief could say "a refusal test needs its `.stderr` written by hand first, or the test passes as a run", next to the line on new test programs.
5. **Issue judgement:**
   - `rules-gap`: the Found offered "NK2104 or NK2127" and named neither the narrow fix nor the rule that decides between them. ADR-async-v7 D46 limits NK2127 to calls with no touch set.
   - `knowledge: Probes | fs::open is read by its shape in check_walks_note_handle, not by the ledger walk, because order.nika's reduce stops at any call with options.`
6. Facts:
   - `Fact: Core | A new tests/compiler/tests refusal test without its .stderr passes on any binary as a plain run, so write the .stderr before running the fails-before check.`
   - `Fact: Lowering and lower-std | A one-line change to a check_*.nika reached a stable lower-std in one cycle (about 10 min, 2026-12-12, 5013f2f4); the second build finished in 0.07 s with no changes.`
7. `Fact: Races (new) | NK2104 file races: check_walks.nika check_walks_note_handle and check_walks_handle_door read fs::open handles by shape; order.nika reduce marks other calls with options as Opaque, with no NK2127; tests are tests/compiler/tests/races_*.nika (21, all pass, 2026-12-12, 5013f2f4).`
