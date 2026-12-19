1. **What cost the most:** two build cycles. The first build's NK1106 named the lowered type ("a view of a `String`") instead of the declared `String`, so I needed a second cycle. Writing the lent-option test also cost turns, because its first body, `label ?? "-"`, drew a false NK2105 (a separate defect, filed under `Found:`).
2. **What I looked up:**
   - How parameters already refuse an integer literal (`an_integer_literal` and `no_integer_is`, #471).
   - Where a method's options pass to the check: `method_passed` in check_core_method and check_core_call_on.
   - Why `lends_option` skipped methods, and `by_value` in `keeps_by_value`.
3. **Checks:** two build cycles with `lower-std` to a stable fixpoint, the 3 new tests on the old and new binaries, 370 touched tests, `cargo fmt --check` and pre-push, all useful. Wasted: one pre-push run with my files staged, after which I had to unstage them for commit.nika.
4. **One change:** builder.md should say that commit.nika refuses files that are already staged, so the files are unstaged again after pre-push.
5. **What the issue lacked:**
   - `wrong I5`: item 2's symptom had changed since #1446, from a rustc error to a false NK2105. The issue still said it "reaches rustc".
   - `knowledge: Core | an integer literal is typed Ty::Unknown and fits any type unless the caller checks an_integer_literal plus no_integer_is, as parameters already do (#471)`.
6. Traps for the next builder:
   - `Fact: Core | an NK message built from an option's or parameter's type must use the declared type from signature.config, not the contract's lowered type, which names a lent String as a view.`
   - `Fact: Lowering | a String? option read with ?? or ?. counts as kept today, so a test body that only reads it should use `if x == null` until that defect is fixed.`
