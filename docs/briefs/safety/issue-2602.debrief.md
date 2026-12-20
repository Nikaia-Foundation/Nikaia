1. **Most cost:** a `lower-std` with the item-4 `toml.nika` ran 31 minutes with no output before I took a gdb backtrace. A whole-package `nikaia check toml.nika` was also stopped after 10 minutes. Before that, scratch runs of `p2.nika` (about 2.5 min each) found errors one at a time: NK1185, then NK2106, then NK1125, then rustc E0382.
2. **Looked up:** how members `name:` runs (`grammar_member_names` → `compiled_build_time_value`). ADR-321 D1 and Part I 9.1 (every file is compiled). `a_safe_reach` with its copied and viewed facts, and `emit_core_safe_field`. That `test` blocks in std run from the lowered file. Which manifests use which sections.
3. **Checks:**
   - Useful: the scratch run of the test as `main` (it found the moved-value defect) and the gdb backtrace.
   - Also run: pre-push, the `safe_`, `optional_chain` and `toml` filters, and the fixpoint hash.
   - Wasted: the first `nikaia test --std --filter toml` before `lower-std`, the 10-minute `nikaia check`, and the 31-minute cycle.
4. **One change:** the brief should say: "a `members[..](..; name: f)` with `f` in the compiler package compiles the whole package at build time; measure one call first, in the smallest change." That has the shape of builder.md's "stop threshold, measure first" rule.
5. **What the issue lacked:**
   - `rules-gap`: the cost of the D4 `name:` run inside a large package (#3136 was built and tested on small programs only), and no stop threshold for `lower-std` time.
   - `knowledge: Lowering | a std `test` block runs from the lowered .rs, so a new one shows in `nikaia test --std` only after lower-std and a build.`
6. Traps:
   - Fact: Lowering | A build-time run (`comptime`, members `name: f`) inside the compiler package infers and compiles every file of the package, once per call; `lower-std` then does not finish.
   - Fact: Core | A `lower-std` silent for more than 15 minutes is stuck: `gdb -p PID -batch -ex "thread apply all bt 30"` shows where, instead of waiting.
   - Fact: Lowering | The help of NK2106 offers `x.f.clone()` on a `T?` field; write `x.f?.clone()` (NK1125).
7. Work area:
   - Fact: Grammar typed reads | Key files: `toml.nika` (the members rules), `check_grammar.nika` `grammar_member_names`, `check_host.nika` `compiled_build_time_value`, `comptime_tree.nika` `comptime_computed`.
   - Fact: Grammar typed reads | Measured 2026-12-12, at the HEAD before dcbf60c292, fast profile: a `lower-std` with `toml.nika` changed, then a build, then the fixpoint took 9.5 min. With five `members` calls carrying `name: toml_name` it was more than 31 min and unfinished.
