1. **What cost the most.** The lowering cycle on the trust slice. My first `lower-std` (6.5 min) died on one parse error (`args!`). It took several check rounds to find the view-`Array` NK1245 defect. Then crates/nikaia could not build while the old checker refused trust.nika. To get a binary I put a temporary `for` loop in trust.nika and hand-patched two lowered lines. Neither was committed, but both were bootstrap workarounds of the kind the rules frown on. Tracing the cross-crate `join` lending through check_arguments.nika and lends.nika took about 10 turns.

2. **What I looked up that the brief could have handed me.**
   - `nikaia check FILE` checks one crates/nikaia file in about 1 minute, against 6.5 minutes for `lower-std`.
   - A library method's inferred lending is left unanswered on purpose (lends.nika, ADR-288), so a cross-crate call to a compiler method with a lent parameter gets no `&`.
   - `by_value` is not spelled in a ledger.
   - panics.rs lives at `contracts/panics.rs`, not `src/panics.rs`.

3. **Checks.**
   - Useful: `nikaia check` on trust.nika, the probes (single-file `nikaia lower` showed the `&one` difference at once), the new test against the unfixed binary, the fixpoint `lower-std`, `cargo fmt`, pre-push.
   - Wasted: the first full `lower-std` before any `nikaia check`; `nikaia fmt` on check_core_method.nika (it rewrote 249 lines and I reapplied my edit on HEAD's text); typing the closure parameter, which still drew NK1245.

4. **One change that would have saved the most.** builder.md: "a moved .nika in crates/nikaia: `nikaia check` it, then lower it once with `nikaia lower` and rustc-check the output before any `lower-std`; a cross-crate call is lowered differently from an in-crate one".

5. **What the issue lacked.**
   - knowledge: Lowering | A call from crates/nikaia to a compiler method whose parameter that crate lowers as `&T` gets no `&` (lends.nika `lends_with`, ADR-288), so a move that calls such methods (`Provenance::join`) does not build.
   - broke I7: the draft on wip/4183-trust was handed over as nearly done, with no probe of its lowering; two rustc faults and one checker fault surfaced only on building it.

6. **Traps the next builder will meet.**
   - Fact: Core | `nikaia fmt` is not stable on HEAD's compiler .nika (it re-indents bodies under multi-line `if` conditions), so format a scratch copy or reapply the edit on HEAD's text, because pre-push checks only `cargo fmt`.
   - Fact: Lowering | `let f: String? = ys.first()` (and `xs.first() ?? null` on `Vec[String?]`) lowers to `Option<String> = …Option<&Text>` and draws NK1343; the unannotated `let` works.
   - Fact: Lowering | While a new crates/nikaia .nika is refused, the crate cannot build, so a checker fix it needs cannot be bootstrapped without a temporary form; fix the checker first, from a clean tree.

7. **Topic section.**
   - Fact: Self-hosting moves | The trust.nika draft is on local ref wip/4183-trust-run6 (d18700bb1, 2026-12-21). Its callers are switched, `nikaia check` is clean, and only lowered trust.rs:66 and :114 fail rustc.
   - Fact: Self-hosting moves | panics.rs needs contracts for bounds::{Proven, Found, Across, LedgerHashed, …}, proofs::in_parallel (a generic closure sent to workers), OnceLock and ptr::eq. Probe `in_parallel` from Nikaia before writing a line.
