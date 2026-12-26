**(1) Cost:** nothing much; the whole run was about ten tool calls, and the `examples.rs` compile and clippy were the only waits.

**(2) Looked up:** where the failing test lives and what `examples/http` had been (commit d44c055d51); both came quickly from the log line.

**(3) Checks:** the `examples::no_example` test, `cargo fmt --all`, clippy and `pre-push.nika`; none wasted. I did not run a `find` for other target-only directories under `examples/`, only compared the listing with `origin/develop`'s tree. The test now skips any such directory anyway.

**(4) One change:** have the QA input list untracked or ignored leftovers in the failing test's directory, which would show at once that no unpushed commit caused the red.

**(5) Issue:** complete.

**(6) Traps:**
Fact: Core | When an example or package directory moves, a checkout that had built it keeps its ignored `target/`, so a test that reads the working tree can be red there while a fresh clone is green (examples/http, d44c055d51, fixed for `examples/` in 570f87f2).

**(7) Work area:**
Fact: none
