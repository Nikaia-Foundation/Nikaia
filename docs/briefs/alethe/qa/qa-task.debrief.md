1. The run was short, about 6 tool calls. Most of the time went to reading `qa-input.txt` and finding the one failing test, `gate_full_dry_run`. Its log tail was cut off by the NK1383 and NK1350 warnings.
2. I looked up nothing in ADRs or the language. I had to find `gate.nika` line 353 and the commit that added the logic-sound step, `a2e210474`. The brief points at `docs/briefs/alethe/qa-input.txt`, but its own path text says `qa/…`. Core already warns about this.
3. I ran the one failing test, `gate_full_dry_run`, and it passed after the edit. I ran `commit.nika` with `--dry-run` and then for real. I skipped `pre-push.nika`, fmt and clippy, since only a `.stdout` changed. None of the checks was wasted, but I did not confirm that `gate_full_dry_run` was the only red step. The input lists a single failing program, though its log was truncated.
4. Make the driver put the diff of the failing test (`- expected / + printed`) at the top of `qa-input.txt`, ahead of the warning noise. The test's compiler warnings are in the log tail and add nothing.
5. `complete`. The input was a QA input, not an issue.
6. Fact: Scripts | Changing the text `scripts/gate.nika` prints in `--dry-run` (the `would run:` lines) turns `tests/compiler/tests/gate_full_dry_run.stdout` red. Update the expected line in the same commit.
   Fact: Core | In `qa-input.txt` the `+`/`-` lines of a failed program's diff come before its compiler warnings. Read them first and ignore the NK1383 and NK1350 warnings, which are not the failure.
7. Fact: none
