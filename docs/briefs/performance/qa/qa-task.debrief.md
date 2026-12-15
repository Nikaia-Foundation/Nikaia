1. The first `ls` of `docs/briefs/performance` listed hundreds of files and cost the most. The fix itself was one test line. I did not check the stale `qa/` step reports until later, and they were from earlier runs.
2. Nothing from ADRs or the language. The cause was only visible in the test source, so I read it. The brief could have said that `qa-input.txt` is in `docs/briefs/performance/`, not in `qa/`. It could also have said the `qa/*.step*.report.md` files are old.
3. I ran `nikaia test --filter drive_integrate`, `commit.nika --dry-run`, then the real commit. I skipped `pre-push.nika`, which was a gap. I did not run the test against the old code, and I did not repeat it to confirm the flakiness is gone.
4. Have the driver clear `qa/` of old step reports and put the failing test names at the top of `qa-input.txt`. A line in the brief such as "run `ls` only on the named directory with `| head`" would also have helped.
5. `complete`. The input held the failing test and its diff, which was enough. The cause, a timestamp tie in `git log` ordering, was not in it, and no rule asks an input to name a cause.
6. Fact: Scripts | A `tests/compiler` test that prints `git log` output orders commits with equal timestamps unpredictably, so use `--first-parent` or `--topo-order`, or give the commits distinct dates.
7. Fact: none
