1. **Most time:** the one compile cycle (old binary's `lower-std`, build, new binary's `lower-std`) and its wait. Finding the cause took about 8 turns: the message text, then the `self` frame, then the parser's `is_ref`, then the existing `copied_views` rule.
2. **Looked up:** that a plain `self` parses as `Receiver { is_ref: true }`, so it is a view. Also ADR-387 D1 (`a_view_copied_out` in `check_expect.nika`), which already copies a lone name of a view of a copied value out. The brief could have named both.
3. **Checks run:** the issue's probe, six neighbour probes, the unfixed-binary run of the new test, the cycle, a fixpoint build, the new test (both settings), the `copied_out` and `tuple` filters, clippy, fmt and pre-push.
   - **Wasted:** the fixpoint build was a no-op, and the third test filter (`view_copied`) matched nothing.
4. **One change:** builder.md could say "a neighbour matrix finds the shared cause: run the same shape through a receiver, an inherent method, a free function and a `let` copy before reading code". That told me at once the defect was the plain receiver being a view, not traits.
5. **What the issue lacked:**
   - **broke I7:** "cause unknown"; one neighbour probe would have shown `self` is a `ref u64` and pointed to `a_view_copied_out`.
   - **knowledge: Probes | A plain `self` is a view (`ref T`), so a by-default `self` of a number behaves like a lent parameter, not like `v: u64`.**
6. **Traps the next builder will meet:**
   - Fact: Probes | A plain `self` parses as `is_ref: true`, so a probe comparing a method with a free function `fn f(v: T)` compares a view with a value; use `keep self` for the value form.
   - Fact: Lowering and lower-std | ADR-387 D1's copy-out (`a_view_copied_out`, fact `copied_views`, emitted as `*name`) covers only a bare name and, since aa1b5ff9, the named parts of a tuple literal; a struct literal, a list literal or a nested tuple still gets no copy-out.
7. **Work area:** Fact: none. The brief named no topic section, and I measured no figures.
