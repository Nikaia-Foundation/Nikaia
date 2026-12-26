1. **Cost:** two full build cycles, the second only because an option through a function field was reported twice. `nikaia fmt` also re-indented old `if` hunks, and I took those out by hand in two passes.
2. **Looked up:** where a lent `n: String` becomes a view (`check_function.nika`), who asks for `mut` (`lent_to_a_mut_parameter`), and how to record a known defect's `.stderr`.
3. **Checks:** 25 or so probes, `lower-std` and its fixpoint, clippy, `cargo fmt`, pre-push (1157 expectations), 36 Rust `it` tests, and 43 program tests at both settings. Wasted: `nikaia-compiler --lib` (it has 0 tests), one `--bless` without a `.stderr`, and `run`/`check` on a file in `tests/known/`. After the last whitespace restore I ran only `lower-std` (lowered files the same) and `cargo check`, not pre-push again.
4. **One change:** `builder.md` should give a command that formats only the changed hunks until #4100 lands.
5. **Issue:**
   - `wrong I5`: the probe no longer gives NK1343. Since the fix for #5154 it gives NK1102 with a false note. My report says `Issue: complete`, which missed this.
   - `broke I7`: it named no other forms. A named function, a method and `String?` failed too.
   - `knowledge: Core | The checker types a lent plain String parameter as a view, so a rule that refuses views must first ask whether the author wrote one.`
6. **Traps:**
   - `Fact: Probes | To record a known defect's .stderr, copy the .nika into tests/, create an empty .stderr beside it, run nikaia test --filter NAME --bless, then move the .stderr to tests/known/ and delete the copy.`
   - `Fact: Core | git diff -w does not show which hunks nikaia fmt only re-indented when a brace moved, so read git diff -U0 for removed lines you did not write before committing.`
   - `Fact: Lowering and lower-std | cargo test -p nikaia-compiler --lib runs 0 tests (2026-12-25, 8c34edba), so it checks nothing about a checker change.`
7. **Work area (function values):**
   - `Fact: Function values | Arguments of a call of code are typed in check_core_arguments_to_code (check_core_args.nika), then lent or kept in check_core_call_lent (check_core_call.nika), so a refusal in both is reported twice.`
   - `Fact: Function values | nikaia test --project tests/compiler --both-settings --filter function_field --filter function_value --filter text_parameter runs 43 tests, all green (2026-12-25, 8c34edba's work).`
