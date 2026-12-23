1. **Most turns:** two extra cycles. The first version of the check refused `Expr` views pushed in `tools/*.nika` (check_arguments.nika:539, 899, 930; check_arith.nika:802; check_arm_leaves.nika:28). The second refused a user method with a `ref String` parameter (emit_grammar.nika:395, 398). Each refusal surfaced only at the second `lower-std`, after a full build.
2. **Looked up:**
   - That std method arguments are checked against the unbound signature.
   - That the checker spells a text view two ways: `str` with view set (TEXT_VIEW), and `String` with view set.
   - That `expect_code` maps a `let` to NK1103 and an argument to NK1102.
   - That ADR-282 is archived into ADR-text-representation-v2.
3. **Checks:**
   - Run: the probe matrix on the old and the new binary, three lower-std/build cycles, the new test (`--both-settings`, plus once on the unfixed binary), `cargo fmt`, pre-push.
   - Wasted: the first two cycles, which a std-wide scan for kept views would have caught before any build.
4. **One change:** the brief should say that a new checker refusal is first tried against all of std/tools by the old binary's `lower-std`. That shows false refusals before a build: run lower-std with the change as a warning-only pass, or grep the push sites.
5. **What the issue lacked:**
   - `wrong I7`: it suspected the lowering's argument emission (emit_core_args). The real cause is the checker, which never compares a kept bound `T` with the type given.
   - `wrong I5`: it cites ADR-282, which is archived into ADR-text-representation-v2.
   - `knowledge: Lowering | std method arguments are checked against the unbound contract signature, so a bound view T is never compared with the given type.`
6. **Traps:**
   - Fact: Core | A new refusal in check_*.nika is also run on std and tools by the next `lower-std`, so `Expr`/`String` views pushed in compiler code surface as false refusals only after a build; scan for them first.
   - Fact: Lowering | The checker spells a text view as both Named{"str", view} (TEXT_VIEW) and Named{"String", view}; a test for "text view" must accept both.
7. **Work area (checker, kept views):**
   - Fact: Checker views | The kept-argument check is `check_core_call_on_own_kept_as_a_view` in crates/nikaia-std/src/compiler/check_core_call_on.nika (commit e4b07bad, 2026-12-05). A lent parameter is exempt only when keep inference leaves it a view, so `fn f(s: String) { v.push(s) }` into a `Vec[ref String]` is still a false NK1102.
