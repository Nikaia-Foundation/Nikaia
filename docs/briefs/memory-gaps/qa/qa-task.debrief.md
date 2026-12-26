**(1) Cost.** Waiting on the `check-tree` test run and the census. Reading came second: a 43 KB preview of `qa-input.txt` and the drive log, and the work of finding out that the dirty files and running processes belonged to the #5140 builder.

**(2) Lookups the brief could have given.** That a builder was live in the same checkout; that `target/bins/<HEAD>/nikaia` is the binary at HEAD; that `target/check-tree` is free for running tests on the committed state; that an empty "nikaia check failed:" can mean an OOM kill.

**(3) Checks.** Used: the 73 `it` tests, the new program test, the `unproved --check` rerun on compiler/src, pre-push, rustfmt. The `unproved` rerun only confirmed what `dmesg` had shown, but it was needed to call the step green. None was wasted. I did not rerun clippy or the fails-before run.

**(4) One change.** The driver should not start QA while a builder is running in the same checkout, or `qa-task.md` should say so and name the tree and binary to use.

**(5) The brief (there was no issue).**
- `rules-gap`: it did not say that another agent was active.
- `knowledge: Core | A check step that fails with an empty message may have been OOM-killed; look at dmesg before reading the commits.`

**(6)**
- `Fact: Core | While another agent has uncommitted compiler edits, test the committed state in target/check-tree with target/bins/<sha>/nikaia, and restore that tree afterwards.`
- `Fact: Core | A new block in a specification page renumbers every later one in tests/specification/EXPECTED.txt and COMPILES.txt, and check.log's left: string is the new content.`
- `Fact: Core | A literal pushed into a list is lent since c3e00d98d3 (2026-12), so a test of "push keeps its value" needs an owned String.`

**(7)** `Fact: none`
