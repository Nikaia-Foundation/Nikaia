1. **Most turns:** the compiler defect met in item 1 (NK1343, a view of an `f"…"` kept in a `let`), with nine probe shapes and a `lower-std` cycle. After that, putting back about 280 lines `nikaia fmt` had rewritten in `emit_core_reads.nika`, and working out the pin order for item 3.
2. **Looked up:** the shape of `check.nika`'s verdicts, the `decide`/`tell` shell in `merge.yml`, and how `emit_core_reads.nika` holds a temporary. The brief could have handed me the first two as line ranges.
3. **Checks:** `registry_`, `publish_`, `temporary`, `view_of`, `held`, warnings, clippy, pre-push, YAML with `bash -n`, and `decide`/`tell` against stand-ins.
   - **Wasted:** one `tell` run (my `gh` stand-in returned 1) and an extra pre-push only to trace a warning that was the script's own.
   - **Gap:** I did not run the finished compiler test file on the unfixed compiler, only its shapes as probes.
4. **One change:** the brief should say "a workflow pinned to the tool is committed after the last tool change, with the pin at that commit". Item 2's pin was moved again in item 3.
5. **Issue:**
   - `rules-gap`: items 2 and 3 were ordered so that item 2's pin could not serve item 3; no rule I know of asks for the order of a pin and the tool it names.
   - `rules-gap`: it did not say how an owner who did not open the pull request can object. I chose "say so here", and nothing stops the merge until a maintainer closes it.
   - `knowledge: Core | nikaia fmt on emit_core_reads.nika, emit_core_calls.nika or views.nika rewrites lines you did not touch, so reapply only your hunks.`
6. Traps:
   - `Fact: Core | A workflow cannot name its own commit as its pin: commit the tool first, then the workflow with that commit's full sha, which must reach the public repository without rebase or squash.`
   - `Fact: Core | The raw-sinks warning NK1308 in pre-push output comes from scripts/pre-push.nika itself, not from your change.`
7. Registry:
   - `Fact: Registry | Key files are tools/registry/src/check.nika (verdicts, owners), tools/registry/workflows/{check,merge}.yml (equal TOOLCHAIN pins) and tests/compiler/tests/registry_*.nika.`
   - `Fact: Registry | In tests/compiler, nikaia test --both-settings --filter registry_ passed 11 tests, 2026-12-26, on the tree of 744df1d8.`
   - `Fact: Registry | The run steps of merge.yml can be tried locally with stand-ins for gh, curl and the tool; nothing had run on GitHub Actions as of 744df1d8, 2026-12-26.`
