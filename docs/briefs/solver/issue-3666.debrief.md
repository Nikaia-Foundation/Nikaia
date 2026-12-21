1. **Most cost:** finding where an expression's line comes from. `Expr` carries only a `NodeId`. Its span lives in `Parsed::expr_spans`, filled through `NodeId::at` and `ast::spanned` in the grammar. Arm block bodies were missing from that table, and patterns carry no span at all. Reading the grammar to find `match_arm_body` took about 8 turns. Two `lower-std` and build cycles took about 6 minutes.
2. **Looked up:** how `--bounds` travels: `Cli` → `Explain` → `project_check_explain_kinds` → `ExplainHost::explain_report`. Also that the lowered names are flattened as `nikaia_std::compiler::NAME`, and how a test program runs the compiler with a flag (`process::run` of `env::current_exe()`).
3. **Checks run:**
   - The probe, the new test (`--both-settings`, and once on `$NIKAIA_OLD`), clippy, `cargo fmt`, the `lower-std` fixpoint, and pre-push with `expectations`. The expectations step was needed because the parser span changed.
   - Wasted: `cargo test --lib parser::`, which matches no tests.
4. **One change:** the brief could name the explain-report path (`Explain` field → `project_check_explain_kinds` → the `explain_report` arm) as the place a new `check --X` report plugs in.
5. **What the issue lacked:**
   - `wrong I5`: *Done when* names `MatchPattern::Else`, but the variant is `MatchPattern::Otherwise`.
   - `broke I4`: it did not say that the "Only Rust" list misses a third piece: `explain_report` in `project.rs` needs an arm too, not just the flag and the field.
   - `knowledge: Core | Expressions have no span field; a line comes from Parsed::expr_spans by id_of(expr), and MatchPattern and MatchArm carry no span at all.`
6. Traps for the next builder:
   - `Fact: Core | A new check --X report needs a Cli flag, an Explain field, an argument of project_check_explain_kinds, and an arm in ExplainHost::explain_report (project.rs); a lowered pub fn is reachable as nikaia_std::compiler::NAME.`
   - `Fact: Core | grammar is a reserved word, so a match binding named grammar fails nikaia fmt and lower-std.`
   - `Fact: Core | The parser puts spans only where a rule calls ast::spanned (expr, primary_expr, unary_expr); a block arm body had none until #3666's match_arm_body change.`
7. `Fact: none`
