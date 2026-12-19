1. The red step was one failing line in a 25 KB `qa-input.txt`. I spent my first turns locating it (a `head` that showed only passing tests, then a `grep` for the failure). After that the cause was clear from the test source and took about 3 turns.
2. I looked up two things the brief could have given me:
   - The path mismatch: the brief says `docs/briefs/prover/qa-input.txt`, which is correct, but the Facts line about `qa/…` is confusing.
   - How the test collects its output: it merged `out.stdout` and `out.stderr`.
   - I did not need an ADR. The unpushed-commit list already named the one that changed the default (`unproved-checks defaults to warn`).
3. I ran one check, the failing test with `--filter`, which passed. I did not run `pre-push.nika` or the `expectations` step. I changed only a test `.nika`, so I judged them unnecessary, but that was unverified. I did not check that the binary was newer than HEAD. The `git log` I ran showed only a ratchet commit as newer, which does not touch this behaviour.
4. `drive_qa_copy` should put the failing test names first in `qa-input.txt`, followed by only the diff of that one test's expected and printed output. Today the input is mostly 200 lines of `ok`.
5. `complete`. The input named the failing test and its diff, and the unpushed log showed the cause. Whether to bless the new warning or filter it out was my judgement call, and I chose filtering. I did not confirm that choice against the owner's ADR on the new default.
6. Fact: Core | A test that scans `out.stdout` and `out.stderr` together for a pattern breaks whenever a new default warning is printed on stderr. Read the stream that carries the report (`--bounds` rows are on stdout).
   Fact: Core | When the default of a lint such as `unproved-checks` changes, grep `tests/compiler/tests` for tests that run `check` through `process::run` and read stderr.
7. Fact: none
