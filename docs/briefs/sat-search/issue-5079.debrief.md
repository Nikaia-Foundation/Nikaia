1. **Cost:** tracing the NK1308 false warning in `agent.nika` (a guarded `let mut` name loses its proof), and the `drive_stop` test, whose first version put the "other lane" stand-in under the stub driver, where it was rightly ended. I can't give turn counts, since the early part of the run was compacted.
2. **Looked up:** where `docs/supervisor.md` speaks of `WAKE MERGE` and of starting the driver, which tests pin driver texts (`drive_take_shared`), and how `--watch` records the driver's session.
3. **Checks:** `drive_*` and `agent_*` tests by filter, `warnings.nika`, `fmt --check`, pre-push. Wasted: `drive_stop` on HEAD's scripts ran twice into its limit (200 s, then 300 s), because the first run's output was filtered away. The late `warnings` run found one NK1350 of mine; run earlier, it would have saved a repeat.
4. **Change to `builder.md`:** say that the "fails on the unfixed code" run of a process test gets a short `timeout` and prints its exit code, since a hang is the expected failure.
5. **Issue lacked:**
   - `rules-gap`: which tests pin the texts to be changed (`drive_take_shared.stdout` for `WAKE MERGE`).
   - `rules-gap`: whether `--stop` also ends the detached `--check-wait` of the mark; I let it go on and documented that.
6. **Traps:**
   - Fact: Core | The Bash hook refuses a command whose heredoc merely contains a long `sleep`, so write such a test source with the Write tool.
   - Fact: Core | A `let mut` name checked with `process::is_operand` loses that proof at any later call that reads it (NK1308, and a throw at run time), so far seen with `fs::exists` and `println`; an unreassigned `let` keeps it.
   - Fact: Core | `nikaia fmt --check` already lists `scripts/drive.nika` and `scripts/agent.nika` on HEAD (2026-12-26, a1eba9b881), so compare with HEAD's copy before reformatting.
7. **Work area:**
   - Fact: Driver and agent processes | `scripts/drive.nika` holds `drive_halt*` (`--stop`) and `scripts/agent.nika` sets the mark `NIKAIA_AGENT_RUN=<lane dir>/<session id>`; the tests are `drive_stop`, `drive_check_turn`, `drive_watch`, `drive_take_shared` and `agent_leftovers`.
   - Fact: Driver and agent processes | Test process-ending code only in a scratch lane directory with its own mark, never on the lane whose driver runs you.
   - Fact: Driver and agent processes | Measure with `nikaia run scripts/warnings.nika -- scripts/drive.nika scripts/agent.nika tests/compiler/tests/drive_stop.nika`: 9 warnings, none above the census (2026-12-26, 6b58a89f).
