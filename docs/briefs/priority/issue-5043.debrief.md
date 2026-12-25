1. **Time:** checks, not the fix, which was one `match` arm in `keeps.nika`. Pre-push ran twice: the first run shared one call with the yaml tests, hit the 600 s tool limit and was stopped. In turns, the most went on a refusal in my own test (`return text` with a literal argument), a separate defect that took two rounds of probes.
2. **Looked up:** ADR-views-v5 D2 and D12, the NK2302 transition rule (Part III code table), and `hand_over` / `keeps_expression` in `keeps.nika`.
3. **Checks:** one build cycle, 427 test programs, ledgers, packages json/toml/yaml, `test --std`, `it` with filter `keep`, clippy, fmt, pre-push. Wasted: the stopped pre-push, the second clippy run, and the full yaml run repeated to find the failing test's name. Pre-push's 1092 expectations probably overlap my 427 programs.
4. **One change:** `builder.md` should say to run `pre-push.nika` in its own background call with `timeout: 3600000` when a compiler `.nika` is staged, because `expectations` can pass 10 minutes.
5. **Issue lacked:**
   - `wrong I6`: it says `return failed` keeps its parameter; D12 says one handed back whole is lent. NK2302 for `throw` follows from D2.
   - `broke I6`: it expects NK2302 without `keep`, but not that this holds only in a file that writes `keep` somewhere; its own probe without `keep` now runs and prints `bad 2`.
   - `knowledge: Lowering and lower-std | In keeps.nika, hand_over marks what leaves the call as kept, while keeps_expression only classifies uses inside an expression.`
6. **Traps:**
   - Fact: Probes | NK2302 for an unmarked kept parameter is raised only in a file that writes `keep` at least once, so a probe of it needs a second function with a `keep` parameter.
   - Fact: Probes | In a file that writes `keep`, `fn pick(a: String) -> String { return a }` called only with a literal is wrongly NK2302 (seen 2026-12-24), so pass an f-string or an owned struct's field.
   - Fact: Scripts | `pre-push.nika` with a compiler `.nika` staged runs 1092 expectations (2026-12-24, run of #5043) and can pass 10 minutes, so give it its own background call with a long timeout.
7. **Work area:**
   - Fact: Keep inference | Key files are `keeps.nika` (what a body keeps) and `check_keep_marks.nika` (NK2302, NK1334); `cargo test --profile fast -p nikaia --test it -- keep` ran 153 tests in 15.4 s (2026-12-24, 4b960535).
   - Fact: Ledger and bounds proofs | `packages/yaml` test `bounds` is red on ef94dfeb9b too: it prints 109 operations, 84 proved, where 107 and 83 are recorded (2026-12-24).
