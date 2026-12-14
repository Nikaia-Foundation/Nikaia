1. **Most cost:** the build cycles. My `emit_stmt.nika` edit landed while a cycle was already running, so I needed a second fixpoint cycle (build, `lower-std`, build, `lower-std`). Next were the waits on background tasks and the probe child program that drew NK1201, which I re-ran three times.
2. **Looked up:**
   - The AST shapes: `Stmt::Let { names }`, `Spanned.node`, `Expr::Variable(sym, id)`.
   - That `method_callees` is keyed by the receiver's node id.
   - That a generic `T` parameter lowers to `&T`.
   - That a `Vec[u8]` parameter lowers to `&[u8]`.
   - Where `emit_stmt_for` emits its `for` head.
   The brief could have named `emit_stmt_for` and `emit_core_argument` as the places to change for step 3.
3. **Checks run:** the two new tests (both run on the old binary first), `--filter for` (89 tests), clippy, `pre-push`, the commit dry run. The only wasted run was the old-binary probe, three times, because of my own f-string quoting (NK1201, then a nested `\"` slip).
4. **One change:** builder.md should say that the cycle reads the `.nika` once, at its first `lower-std`. Edit only before starting a cycle, or plan a second one.
5. **What the issue lacked:**
   - `rules-gap`: no measured counts per pattern; 335 push-loop sites made "warn plus fix the sources" impractical, and the issue gave no hint of that.
   - `knowledge: Lowering | a ref or lent Vec[u8] parameter lowers to &[u8], so s.as_bytes() can stand in for s.bytes().collect() as its argument.`
   - `wrong I2`: the driver's comment "waits for #2382" still marks this issue as waiting although #2382's step 1 is done.
6. **Traps for the next builder:**
   - `Fact: Core | an edit to a compiler .nika made while a lower-std/build cycle runs reaches the binary only through another full build-and-lower-std round.`
   - `Fact: Lowering | a generic fn g[T](x: T) lowers x to &T, so an argument rewrite keyed on the declared parameter type must leave type-variable parameters out.`
   - `Fact: Core | a test program that writes a child .nika from a list of plain strings must keep f-string holes in the child free of list values (NK1201) and must escape every quote inside a hole.`
