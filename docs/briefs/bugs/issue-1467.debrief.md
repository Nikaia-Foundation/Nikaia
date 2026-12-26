1. **What cost the most:** the one build cycle in the background, about 10 minutes, and the wait for it. Finding where the issue really stood took only a few probes. My first probe used `Int`, which drew NK1135 and cost one turn.
2. **What I looked up:** that #2033's fix had already covered the issue's example, and what NK1252 means. That meant reading the tooling spec row and ADR-347 D3, which give NK1252 to an enum's type name, not to a variant. I also had to find `MatchPattern::List` and the list types (`Vec`, `Array`, `List`) in `ast.nika` and `check_patterns.nika`.
3. **Checks:** the shape matrix on the old binary was the most useful step: it found the one shape still failing (list pattern). Also run: the fails-before test, the cycle, 4 named tests, the 3 list-pattern programs, pre-push, the commit dry run. Wasted: my first matrix used `_` arms and `if let` / `let-else`, which the parser refuses. That made a second matrix necessary. A run on the old binary, before writing it, would have caught this.
4. **One change:** the driver could run the issue's probe on HEAD before starting a builder, and put the output into the brief. A probe that already gets a checker code would then turn the brief into "find the shapes still failing".
5. **What the issue lacked:**
   - `wrong I3`: the probe's shape was already refused on `develop` (NK1117, since the fix for #2033).
   - `wrong I3`: it asked for NK1252, which ADR-347 D3 reserves for an enum named by its type alone.
   - `broke I7`: it named no file or function for the cause. That was `kind_an_undeclared_call` in `check_kinds.nika`.
6. **Traps for the next builder:**
   - Fact: Core | A probe's `match` catch-all is `else =>`, not `_ =>`, and `if let` / `let ... else` are parse errors, so check a probe matrix's syntax on one shape before writing all of them.
   - Fact: Core | A builder probe for an enum variant uses `i64`, not `Int` (NK1135).
7. **For the next builder in this area (checker, patterns):**
   - Fact: Checker patterns | NK1117 for a one-word `name(…)` pattern lives in `a_pattern_naming_nothing` / `kind_an_undeclared_call` / `kind_a_certain_subject` in `crates/nikaia-std/src/compiler/check_kinds.nika` (since 2026-11-21, commit 85bd1fb1, it also walks list patterns). NK1252 is a separate check, for an enum written by its type name.
