1. **Cost:** waiting on two `lower-std` runs, about 5.5 minutes to report one `NK1383` and about 6 minutes re-proving after the build. My own slips also cost turns: a heredoc overwrote the existing `check_walk.nika` (restored from HEAD), and the test was rewritten four times (`out.status`, a moved `entry`, `std::json`).
2. **Looked up:** how `check` flows from `Explain` through `LowerHost`, `Around` and `CheckHost::check_against`; that units are checked on several cores (`check_ahead`); that expression spans are in `ParsedView::spans`; that messages write a type with `Ty::shown`.
3. **Checks:** build, `lower-std` to its fixpoint, clippy, 14 `tests/compiler` programs under both settings, 119 `it` tests, the fails-before run, two perf rows before and after, pre-push with 1090 expectations. Wasted: a `nikaia check` of one compiler file (killed after 2 minutes), a perf run refused for an absolute `--work`, and a first clippy that stopped on two tests building `Around`.
4. **One change:** `builder.md` should say to check a new file's name with `ls` and create it with the Write tool, which refuses to overwrite an unread file.
5. **Issue:**
   - `wrong I4a`: `nikaia check a.nika` prints no warnings, not two.
   - `wrong I7`: the call that goes round `check_core_expr` is in the `Expr::Async` arm of `check_core_value_of`, not in `check_core_task_walked`.
   - `rules-gap`: *Done when* asks for an expression entered twice, but the probe has none; a `comptime` parameter gives one.
   - `knowledge: Core | A new field of project::Around breaks the struct literals in tests/it/errors_lowering.rs and tests/it/send.rs.`
6. **Traps:**
   - `Fact: Core | A shell heredoc overwrites an existing .nika without a word, so run ls on a new file's name first (check_walk.nika is the tree-children helper, check_steps.nika the --walk recorder).`
   - `Fact: Tests and the gate | A tests/compiler program has no std::json; json is an official package, and process::Output has code, not status.`
   - `Fact: Scripts | perfgate.nika --work takes only a relative path below the working directory.`
7. **Next builder:**
   - `Fact: Check walk | The recorder and its JSON are in check_steps.nika, the switch is CheckFacts::walk.on, and project_lower_check prints the document; calc (D3) is still always [].`
   - `Fact: Check walk | nikaia run scripts/perfgate.nika -- --running --only check.gate,check.chain takes about 28 s; at 7e3e6d23's tree (2026-12-24, fast build, callgrind) check.gate is 1105008529 and check.chain 475154660.`
   - `Fact: Check walk | The lambda of async fn() { … } has no span in expr_spans, so its step shows the whole statement (2026-12-24, 7e3e6d23).`
