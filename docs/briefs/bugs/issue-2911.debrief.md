1. **Most cost:** the build cycles. Each `lower-std` plus build took 10+ minutes. On top of that, the run was interrupted, and I tried a `scalars`/`graphemes` fix that I later dropped, which wasted a whole cycle: their `?.` method calls produced Rust code that rustc refused (NK1343).
2. **Looked up:** ADR-279 D13 (`?.` does not short-circuit a chain), which shows the issue's own expected program is wrong. I also looked up the named-option syntax (`fn f(x; label: String? = null)`), where the keeps analysis records parameter types (`keeps_uses_of`), and how the checker types `s.bytes` (`check_core_places_a_named_field` and `text_bytes`).
3. **Checks:** the new test with both settings, the fails-before run on the old binary, the filters `safe_field`, `option`, `bytes` and `keep`, the lower-std fixpoint, `cargo fmt` and `pre-push`. The wasted one was the build that included the `scalars`/`graphemes` typing, because its emitter output failed rustc.
4. **One change:** builder.md should say: "after removing one refusal, re-run the probe at once; a second refusal it was hiding is part of the same defect". NK2105 hid an NK1245 here.
5. **What the issue lacked:**
   - `wrong I5`: the expected program `label?.bytes.len() ?? 0` is refused with NK1125 by ADR-279 D13. The right form is `label?.bytes?.len()`.
   - `broke I7`: the issue did not see that the checker gives NK1245 for `label?.bytes` once NK2105 is gone. Its probe was not run past the first error.
   - `knowledge: Lowering | the keeps body's \`types\` map held only positional parameters; named options were missing until #2911.`
6. Traps the next builder will meet too:
   - Fact: Core | Removing a borrow refusal (NK2105) can uncover a type refusal (NK1245) it was hiding, so re-run the probe after each fix before writing the test.
   - Fact: Lowering | `?.scalars` and `?.graphemes` on a `String?` have no type yet. Typing them as `Seq?` makes `emit_core_safe_method` write `count()` on a `&Chars` with no `as i64`, which rustc refuses (NK1343).
7. Fact: none
