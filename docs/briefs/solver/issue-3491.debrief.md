1. **Most cost:** the lower-std cycles, about 10 minutes each because a `bounds_*.nika` change re-proves std. Two of them went on NK1105 view-vs-owned refusals (`rule_method: ""`, `tail.to_string()`). Next was finding why no rows arrived: each batch notes into a fresh `RulesWhy` (`noted` in `rules_holding_why`). I found that with env-free `eprintln!`s in the lowered `.rs` and a fast build, which took minutes.
2. **Looked up:** how the trace walk works (`bounding_traced`, `bounding_trace_row`), the one Rust consumer of `proven.trace`, the per-batch `RulesWhy`, the existing `bounds_report_line`, and what makes a `pair` candidate get proposed (`rules_candidates`, `rules_pair_shape`). The issue could have named the batch `noted` and the candidate's conditions.
3. **Checks:** the probe on the old binary (useful), the first lower-std run (useful, it refused at once), `--asserts` on the probe (showed there was no pair candidate), the lowered debug build (decisive), the trace tests, clippy, unit tests and pre-push. Wasted: the polling waiter command I started, and the unit-test filter `bounds_report::`, which matched 0 tests.
4. **One change:** builder.md should say "a field or local that ends up holding a String starts as `String()`, never `""`". Saying that in Core would have saved a 10-minute cycle.
5. **What the issue lacked:**
   - `wrong I5`: the probe's traced line is 13, not 9.
   - `wrong I5`: the expected pair-rule row cannot appear in the issue's probe, because `place: [-1, -1]` blocks the pair candidate (ADR-prover-array-terms-v1 D3).
   - `broke I7`: the issue does not say that the `rules_holding_why` batches use a fresh `RulesWhy`.
   - `knowledge: Prover | a found rule is checked in batches, each into a fresh RulesWhy (noted), so anything collected per walk must be merged in rules_holding_why`.
6. Traps the next builder will meet:
   - Fact: Core | A struct field initialized with `""` in its constructor is a view, so assigning an owned String later is NK1105; initialize it with `String()`.
   - Fact: Prover | `rules_settle` takes the held rules from `context.around.held` when cached, so a trace-time feature that needs the check walks must bypass that cache for the traced body (`rules_traced_body`).
   - Fact: Prover | A `pair` candidate is proposed only when every literal builds both lists empty and a method writes `self.a[i] = u; self.b[u] = i`; `check --asserts` lists the candidates.
7. Work-area facts:
   - Fact: Ledger and bounds proofs | Lost-rule rows: `rules_lost` (bounds_rules.nika) writes them, `bounding_traced` (bounds_walk.nika) shows them, and `bounds_report_trace_rows(source, …)` turns `@byte:N;` into a line; the test is `tests/compiler/tests/bounds_trace_shows_a_lost_rule` (2026-12-07, e7c0e94c).
   - Fact: Ledger and bounds proofs | A lower-std cycle after a `bounds_*.nika` change took about 10 minutes per run (2026-12-07, e7c0e94c).
