**(1) What cost the most:** a second build cycle, about 15 minutes. Before the first build I checked that the emitter cast reads `counted`, but not where the checker sets it. The `?.` path, `check_core_a_safe_call`, never set it. A `where.nika -- counted.insert` before building would have caught this. A smaller waste: my test script dropped its extra `--filter` arguments (it had no `"$@"`), so that run tested only 4 programs.

**(2) What I looked up:** the earlier `?.bytes` fix (commit 023c40061) was the template. It showed `a_safe_field`, `emit_core_safe_field` and the facts `text_scalars` / `text_graphemes`. The issue could have named that commit; I found it with `git log --grep=2911`.

**(3) Checks:**
- **Useful:** the probes on HEAD, the fails-before run on `$NIKAIA_OLD`, two cycles with an md5 check that lowering was stable, the touched tests (63, both settings), clippy, fmt and pre-push.
- **Wasted:** the first narrow test run, which was the script bug above.
- **Not mine:** pre-push's `adr-refs` was red on another file, and I could not tell at once whether that blocked my commit.

**(4) One change that would have saved the most:** builder.md could say that for an emitter fact (`counted`, `lent_reaches`), you grep every place it is inserted, including the `?.` path, before the first build.

**(5) What the issue lacked:**
- `wrong I7`: the suspect, `emit_core_safe_method`, only writes facts. The lend and the missing cast are decided in `check_core_call_on.nika`, `check_core_a_safe_call`.
- `rules-gap`: a Found that follows a fix (#2911) should name that fix's commit as the template to extend.
- `knowledge: Lowering and lower-std | The ?. method path (check_core_a_safe_call) records its own facts and calls neither check_core_method_resolved nor sets counted, so a fact set for plain calls is missing after ?.`

**(6) Traps:**
- `Fact: Lowering and lower-std | A ?. method call reaches emit_core_method_call with a null receiver and only on_node, so a fact the plain path reads via receiver (is_counted) must be read by on_node to cover ?.`
- `Fact: Scripts | pre-push's adr-refs scans the whole tree, not only what is staged, so another file's archived-ADR citation turns it red; check the flagged path before judging your commit.`

**(7) Work area:** `Fact: none`.
