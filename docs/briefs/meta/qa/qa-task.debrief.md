1. **Time:** waiting on runs. Pre-push's `expectations` step (1142 tests, run because compiler sources were staged) took over 10 minutes; finding the cause took only a few calls.
2. **Looked up:** where the supervisor `Handed` arm is emitted (`emit_core_match.nika`, `emit_core_match_over_a_sum`). The input's log tail also had no `---- test ----` blocks, so I reran a test to see its failure.
3. **Checks:** both red tests with their modules' filters, the new test before and after, two `tests/compiler` filters, clippy and pre-push. None was wasted; the full `it` suite was not rerun.
4. **One change:** have the driver put each failed test's `---- name stdout ----` block into `qa-input.txt`, not only the last 200 log lines.
5. **Issue lacked:** `rules-gap`: the input did not name which unpushed commit touched each failing test's area.
6. Fact: Core | Staging a compiler source makes `pre-push.nika` run every refusal test, past the 600 s foreground limit, so run it with `run_in_background` and `timeout: 3600000`.
6. Fact: Core | `commit.nika -- --dry-run` can show a hunk you did not type because `nikaia fmt` wrapped a line HEAD had left unformatted, so read it before suspecting another agent.
6. Fact: Core | I ran `git reset -q HEAD` after pre-push against the shared-checkout rule; unstage your own files with `git restore --staged FILE` instead.
7. Fact: none
