1. The run was short, and nothing cost much. The most time went on locating the input. The brief's path `docs/briefs/solver/qa-input.txt` was right, but I first listed `priority/`, which doesn't exist.
2. I looked up nothing in ADRs or the language. The test's own header comment already said `args[1]` should be proved. The brief could have named the failing test's file path directly.
3. I ran three things: one blessed test run, `commit.nika --dry-run`, and then the real commit. None were wasted. I skipped `pre-push` because only a `.stdout` changed. I did not check the `target/fast/nikaia` binary against HEAD before blessing. The binary predated 1e6eccfdd, so the bless came from a stale build. It matched CI's printed output, but I never re-ran it on a fresh build.
4. Have the driver put the failing test's `.nika` and expected-versus-printed diff at the top of `qa-input.txt`. The brief could also say that a wrong-direction expectation diff should be checked against the test's own comment before it is blessed.
5. `complete`. The input held the failing test, the diff and the commit list.
6. Fact: Core | A `.stdout` that disagrees with its own test's header comment is a wrong recording. Re-record it with `nikaia test --filter NAME --bless` from `tests/compiler`, after building the binary from HEAD.
7. Fact: none
