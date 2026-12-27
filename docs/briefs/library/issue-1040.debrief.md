1. **Cost:** six build cycles of about 10-25 minutes each, mostly `lower-std` on the rebuilt compiler. Three were avoidable: an `if` choosing between two lambdas (rustc refused it), an `if` with tuple arms (NK1245), and a message that printed `??`. A `pgrep -f` wait that matched its own shell cost 10 more minutes.
2. **Looked up:** how an action is lowered (`emit_failing_action` already ran one as its own body), where text of either kind is wrapped, and that the checker already refused most wrong-typed returns.
3. **Checks:** the new tests before and after, the `grammar` filter, `it` grammar and specification, clippy, and pre-push with expectations. Wasted: one full round on a stale binary after a refused `lower-std`, one blessing with the old binary, and `cargo test -p nikaia-compiler --lib`, which has 0 tests.
4. **One change:** give builder.md's cycle as a script that stops at the first `lower-std` or cargo error, so no test or blessing runs on a stale binary.
5. **Issue:**
   - `knowledge: Lowering | An action that can fail is already lowered as a closure of its own (emit_failing_action), where return works.`
   - `knowledge: Lowering | A rule whose String is of either kind needs each return wrapped, not only the action's last value.`
6. **Traps:**
   - Fact: Core | A wait loop with `pgrep -f PATTERN` matches its own shell and never ends; anchor the pattern (`^sh /path`) or wait on the PID.
   - Fact: Core | After a refused `lower-std` or failed build, `target/fast/nikaia` is the old binary, so `--bless` records its output.
   - Fact: Self-hosting | An `if` whose arms are tuples of owned text and of literals is NK1245; bind each part with its own `if`.
   - Fact: Tests and the gate | A new checker refusal can change `tests/specification/EXPECTED.txt` with no spec edit; run `it -- specification::`.
7. **Grammar actions (new section):**
   - Fact: Grammar actions | Checked in `check_function_action` (`check_function.nika`) and `check_core_returns` (`check_core_leaves.nika`), lowered in `emit_grammar_rule`, `emit_returning_action` and `emit_failing_action` (`emit_grammar.nika`).
   - Fact: Grammar actions | `nikaia test --project tests/compiler --filter grammar` runs 156 tests (2026-12-23, 91fa6e8b); `nikaia lower F.nika` shows the generated `grammar!` block.
