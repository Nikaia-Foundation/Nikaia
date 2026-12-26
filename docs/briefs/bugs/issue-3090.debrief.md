**(1) What cost the most.** Writing the test. I tried a `Shared` handed to a lent `i64`, and every form failed:
- `c.get()` on a `Shared[i64]` parameter drew NK1210.
- Comparing that parameter directly drew a rustc NK1343.
- `Shared(k)` passed to a lent `i64` parameter drew NK1343.

That was several turns before I settled on `SharedMut(k)`.

**(2) Looked up.** Where a bare number literal gets its type (it is `Ty::Unknown`, so `SharedMut(0)` is `SharedMut[?]`), and that `check_core_crosses_freely` refuses `?`. The issue suspected the cause correctly but did not name `number_shaped` or `binding_type_if` as the place to hook in.

**(3) Checks.** All were useful:
- the issue's probe before and after the fix;
- the new test against `$NIKAIA_OLD`, where it failed as expected;
- the three neighbouring `rt_pool` tests;
- the lower-std fixpoint;
- clippy and pre-push.

The wasted runs were the variants of the test that drew NK1343 and NK1210.

**(4) One change.** Make builder.md say: a test variant that fails in rustc is a separate defect. Note it as a `Found:` line at once and drop the variant, rather than trying more forms.

**(5) Issue.** `knowledge: Core | a bare integer literal is Ty::Unknown in the checker, so a wrapper made of one is typed X[?] and fails every check that refuses ?`.

**(6)** `Fact: Core | a let whose value wraps a bare number literal (Shared(7), SharedMut(0)) is typed X[?]; probe its type with "let x: bool = c", whose NK1103 names it.`
`Fact: Core | a Shared made of a number literal handed to a lent i64 passes the checker and fails in rustc with NK1343; use SharedMut and .get()/.set() in tests.`

**(7)** `Fact: none`
