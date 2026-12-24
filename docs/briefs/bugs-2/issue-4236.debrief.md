1. **Cost:** four compiler cycles, each followed by the touched tests and usually pre-push. Two were avoidable: I first widened `NK1154` (mixed `sync`/pausing lists) without checking the spec, then removed that. The removal exposed a false refusal under a declared type, which took another cycle.
2. **Looked up:** where lambdas are marked kept (`check_core_a_kept_lambda`) and emitted (`emit_flow_kept`, `emit_expr_kept_function`), how declared types reach a literal (`check_simd_wanted`), Part I on `NK1154`, ADR-135, ADR-callable-v1 and ADR-lambdas-v2 D5.
3. **Checks:** about 40 probes on the old binary first (worth it), a standalone rustc test of the cast shape (worth it), filtered tests in both settings, clippy, pre-push three times. Wasted: pre-push on the first two versions, `cargo test --lib` of nikaia-compiler (0 tests), and one test failure from copying a refusal into `.stdout`.
4. **One change:** in builder.md: "If your change makes a program accepted that an `NK` code refused, grep that code in the specification before building."
5. **Issue lacked:**
   - `broke I7`: the suspected cause had no settling check (the issue said so itself).
   - `wrong I7`: giving the elements the existing cast was not enough; it leaves parameter types open and fails for `[a, b]`.
   - `rules-gap`: the failing neighbour shapes (tuple, nested, `push`, named functions, lent argument) were not listed.
   - `knowledge: Lowering and lower-std | A Rust as-cast to Arc<dyn Fn(&str) -> &str> does not tie the returned view to the parameter, but a typed let does.`
6. **Traps:**
   - `Fact: Lowering and lower-std | Code kept where Rust has no expected type needs an entry in facts.kept_code_types, which emit_kept_code_type writes as a typed let.`
   - `Fact: Core | Before a change accepts what an NK code refused, grep the code in docs/specification, since NK1154 for lists of differing code types is specified.`
   - `Fact: Core | To keep fmt noise out of an old-shape file, run git merge-file on HEAD, HEAD formatted and your version formatted.`
   - `Fact: Probes | Write a test's .stdout only after the run exits 0, or a refusal is recorded as the expected output.`
7. `Fact: none`
