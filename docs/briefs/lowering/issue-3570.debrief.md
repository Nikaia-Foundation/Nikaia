1. **Most turns:** the issue's probe already passed on HEAD. Finding a shape that still made copies per type took about 12 turns: reading `check_function_field_walks` until I saw that only a function that also reads `K::name` (or hands `K` back) is copied. One build cycle was lost to NK1185 on `named.strip_prefix("mut ") ?? named`, a view on one side of `??` and owned text on the other.
2. **Looked up that the brief could have given:**
   - when a function is copied per type (`check_function_field_walks`, ADR-type-kinds-v1 D2/D10/D11);
   - that `unused_parens` is already allowed at the crate root (`EMIT_PROGRAM_GLOB_SHADOWING`, #3558);
   - that the emitter can ask `host.block_mentions(body, name)`;
   - which code reads `params` back by prefix (`starts_with(head)` for lifetimes, the kani lists, `split(": ")` in the twins).
3. **Checks:**
   - Run: the probe on the old binary, a fails-before run of the new test, the build cycle twice, a fixpoint build, the touched test filters (22), clippy, and pre-push with expectations.
   - Wasted: the first cycle, which a `nikaia check` of the edited `.nika` would have caught in seconds. Also the project-test run of the original probe, which proved nothing because no copy was made.
4. **Change to builder.md:** before the build cycle, run `target/fast/nikaia check crates/nikaia-compiler/src/FILE.nika` on each edited compiler file to catch view/owned refusals cheaply.
5. **Issue:**
   - `wrong I7`: the probe no longer reproduces on HEAD. A bare kind test is lowered once (`is_text`), so it needs `K::name` to make a copy.
   - `wrong I7`: item 2 (parentheses) was already settled by #3558.
   - `broke I5`: there was no reference run on HEAD at filing time showing that the probe still fails.
6. **Traps:**
   - Fact: Core | An `x.strip_prefix(p) ?? x` where `x` is an owned `String` draws NK1185 (view vs owned); write `let mut b = x.clone(); if x.starts_with(p) { b = (x.strip_prefix(p) ?? "").clone() }`.
   - Fact: Core | Rustc `unused_parens` is allowed crate-wide in every program (`EMIT_PROGRAM_GLOB_SHADOWING`, #3558), so a parentheses warning in a probe is never reproducible today.
7. **Work area:**
   - Fact: Lowering | A generic function becomes a copy per type (`name__Type`) only when `check_function_field_walks` (check_function.nika) records it: a type in the parameter list, a shape walk, `K::name`/reflection, or a text/bytes arm handed back as `K`. A bare `match K::kind` is lowered once, under `$test`.
   - Fact: Lowering | `params` in `emit_function` are matched by prefix later (lifetime renaming, kani lists, `__lent`/`__here` forwarding); decorate only the copy passed to `emit_fn_signature` (`signed`, 2026-12-19, 98dcef0b).
