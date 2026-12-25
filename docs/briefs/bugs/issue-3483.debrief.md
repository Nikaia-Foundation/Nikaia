1. **Most cost:** two extra build cycles of about 5 minutes each. My new NK1253 check refused the compiler's own `Expr::LitFloat { .. }`, and after I fixed that, the stale binary still held the stricter check, so I had to lower with `$NIKAIA_OLD`. Before that, a missed name clash (`a_library_struct` already exists in buffers.nika) cost one more cycle.
2. **Looked up:** where catch arms are split into a sum's halves (emit_core_match.nika, about lines 1529-1720), what `member_of` and `error_kind` do and that kind 2 covers std's module-less `ParseError`, Part I 3.4 on pattern shapes, and the format of the NK1253 row and its test.
3. **Checks:**
   - Useful:
     - the fails-before run on `$NIKAIA_OLD`;
     - the probe matrix of user structs and variants (u1/u6/u7/n1);
     - the `pattern` (23) and `catch` (67) filters;
     - clippy and pre-push, whose expectations check covers 897 tests.
   - Wasted:
     - the first cycle, lost to the name clash;
     - a test version in which `f("7")` never threw, so the io half went untested until I added an io error.
4. **One change to builder.md:** "A new or stricter check that `lower-std` refuses in the compiler's own `.nika`: lower with `$NIKAIA_OLD`, build, then run the fixpoint with the new binary; grep the compiler sources for the pattern before the first build."
5. **What the issue lacked:**
   - `rules-gap`: the issue showed only the `ParseError(error)` shape; the neighbouring `ParseError =>`, which silently caught the io error too, was unprobed.
   - `wrong I7` (soft): the cause was not left unknown as such; it is two `error_kind == 1` tests in emitters, which the issue did not point at.
   - `knowledge: Lowering | std's ParseError is keyed without a module, so error_kind gives 2 for the bare name.`
6. **Traps the next builder will meet:**
   - `Fact: Core | A check that refuses a shape the compiler's own .nika uses (e.g. Expr::LitFloat { .. }) blocks lower-std; grep crates/nikaia-compiler/src for the shape before building.`
   - `Fact: Core | A struct literal in a match head (match P { a: 3 } {) does not parse; bind it with let first.`
   - `Fact: Lowering | Top-level fn names share one namespace across the compiler package; check where.nika before naming a helper.`
7. `Fact: none`
