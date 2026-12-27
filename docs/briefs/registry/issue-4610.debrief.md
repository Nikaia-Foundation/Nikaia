1. Most turns went to three things: recutting the shared fetch (`nkpkg::checkout` drew NK1308 for a caller's path, so it became `nkpkg::fetch`); about seven rounds of probes on NK1102/NK1154 in my own tests, which were by design; and the wait for one cold build cycle.
2. Looked up: when a function's `String` result counts as a view; NK1308's rules for paths and process arguments (ADR-raw-sinks-1 D4-D6); how the older tests copy the tool; D5 and section 6 of ADR-registry-1.
3. Ran: the build cycle, the `registry_`, `publish_` and `a_package_by_git` tests at both settings, nkpkg's test, `--locked` builds, warnings, fmt, clippy, pre-push twice. Wasted: `nikaia run` on test programs (refused), the first green run without `.stdout`, and one clippy run whose output I cut off with `head`.
4. In builder.md: say that a new test without `.stdout` passes on exit 0 alone, so record its output with `nikaia test --bless --filter NAME` and check it line by line.
5. Issue:
   - `broke I9`: the command line lacks `--author`, `--base` and `--since`, which items 3 and 4 need.
   - `wrong I6`: it puts the 72 hours in D5, while section 6 of ADR-registry-1 lists the length as undecided.
   - `rules-gap`: it did not say that a new file in `tools/registry/src` must be added to the copy lists of seven older tests.
6. Traps:
   - Fact: Core | A test program without a `.stdout` counts as ok on exit 0, so record and read its output before trusting a green run.
   - Fact: slices | A function returning `x.trim()` as `String` gives its caller a view, so keeping the result in a list or `push` draws NK1102, NK1103 or NK1154; return `x.trim().clone()`.
   - Fact: slices | A list literal whose items are loop views (`["--bare", bare]`) is refused with NK1102 where the callee keeps it; write `bare.clone()`.
   - Fact: Core | A `pub` function that passes its caller's path to `fs::*` draws NK1308, so keep the `fs` calls in the caller.
7. Registry:
   - Fact: Registry | `tools/registry/src/check.nika` holds the verdict, `publish.nika` the shared Git, manifest and signature helpers, and `packages/nkpkg` the hash and fetch.
   - Fact: Registry | A new file in `tools/registry/src` goes into the `copy_tool` list of every `publish_*`, `registry_index_*` and `registry_check_*` test that copies the tool.
   - Fact: Registry | Run `nikaia test --project tests/compiler --filter registry_check`: the first run of the five tests took 6 s, but all five failed to compile (2026-12-25, before ddf2940179); I did not time a green run.
