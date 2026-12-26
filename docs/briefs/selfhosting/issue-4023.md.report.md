Result: done
Files: crates/nikaia/src/one_variant.rs
Commit: one_variant.rs: the adapter only, ov_expand decides the short form and its NK1252
Body: Step 1 (commit "one_variant: the one-variant short form (ADR-347) rewritten in Nikaia") adds crates/nikaia-compiler/src/one_variant.nika: ov_expand with Enums::of (one map keyed `own NAME` for the file's enums and the qualified name for std's), read, rewrite, pattern, widen translated one for one, and a walk of its own (ov_item/ov_block/ov_stmt/ov_expr, children before the parent, the `for` handler included as visit_block_mut does; not shared with type_rules.nika, which stays untouched). Step 2 leaves one_variant.rs as the adapter: it hands items, aliases, std_ledger() and expr_spans to ov_expand and raises the OvRefusal as NK1252, as type_rules.rs does. A call and a struct literal are rebuilt whole (read first, then taken apart, as tr_leaving does) because assigning a match binding of a `mut` value is NK1343 today (Found below). No new Rust; Rust removed: Enums, Reading, read, texts, rewrite, pattern, widen.
Fixes: #4023
Tests: one_variant_short_forms and one_variant_several_is_nk1252 pass (target/fast/nikaia test --filter one_variant_); both pass on $NIKAIA_OLD too, as a move must (same output); cargo test --test it -- process_exit 26 passed, anonymous_constructors:: error_sums:: 15 passed; lower-std fixpoint stable (second lower-std changed no lowered file); clippy -D warnings clean; pre-push green (expectations 930 tests)
Gate: green
Deviation: one_variant_short_forms uses the `use std::process as proc` alias only at the value (`proc::Exit(3)`), not in a pattern or a throw: both fail on the long form too (Found lines)
Found: a pattern through a `use ... as` alias lowers the alias into Rust: `use std::process\nuse std::process as proc\nfn main() throws {\n\tlet x = process::Exit::Code(4)\n\tlet n = match x { proc::Exit::Code(c) => c }\n\tprintln(f"{n}")\n}` gives NK1343 "Rustc output: cannot find module or crate `proc` in this scope" on $NIKAIA_OLD (3a7b40486); it should print 4 as `process::Exit::Code(c)` does (the value `proc::Exit::Code(4)` works); suspected the emitter's pattern path (emit_core_match.nika) not unaliasing as the value path does, unchecked
Found: a function that throws through a `use ... as` alias is not matched exhaustively by its catch: `use std::process\nuse std::process as proc\nfn leave(code: i64) -> i64 throws {\n\tthrow proc::Exit::Code(code)\n}\nfn main() throws {\n\tlet v = leave(3) catch {\n\t\tmatch error {\n\t\t\tprocess::Exit::Code(c) => c + 20\n\t\t}\n\t}\n\tprintln(f"{v}")\n}` gives NK1151 "This `match` doesn't handle `else`" on $NIKAIA_OLD (3a7b40486); with `throw process::Exit::Code(code)` it prints 23; suspected the thrown-type inference keeping the unresolved `proc::Exit` name, cause unknown
Found: assigning a binding of a `mut` match value is accepted and then refused by rustc: `enum Tree { Leaf(i64), Node { left: Tree, right: Tree } }\nfn grow(mut t: Tree) {\n\tmatch t {\n\t\tTree::Node { left, .. } => left = Tree::Leaf(9),\n\t\telse => {},\n\t}\n}` gives NK1343 "mismatched types ... Consider dereferencing here" on $NIKAIA_OLD; Part I 3.4 says an arm that changes a part takes it, which a lent value cannot give, so whether this writes through or is refused has no decision yet; a copied number binding (`name = intern(..)` on a Symbol) is a silent local copy by design (changed_copies)
Needs: none
Changelog: The one-variant short form (`Exit(c)` for `Exit::Code(c)`, ADR-347) is rewritten in Nikaia (one_variant.nika); NK1252 unchanged.
Issue: complete
Friction: none
Disk freed: target/nikaia-project-tests 136K, / 52G free; no cache entry over 100 MB
Reviewed: d37f13cb297db908315e426a9e3d1c3a8cd0880e721c05379433857e6c5f3059
Pushed: local 4d198d3616e508da7be2e37f816d5b42da682beb
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
Supervisor: 2026-12-18: auto-accepted (Result/Deviation as written)
