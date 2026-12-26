1. **Most time:** two cold `lower-std` runs of a HEAD copy (7–8 min each), and building and reading a hand-made miss trace. To get that trace I patched a lowered `.rs` file, then copied the original back and rebuilt. Sorting misses by round and category took about 15 turns. One wrong lead also cost time: I read the repeated fields/returns rounds as two `bp_pre_walks` passes, but `--locked` showed the book-alone walk is adopted.
2. **Looked up:** where the checked and held caches live (`rules_check_once`, `rules_checked_key`, `rules_held_clear`/`rules_held_drop` and their callers in bounds_walk/bounds_proven), the round structure of `bounds_fields` and `bounds_returns`, and how `bp_pre_walks` adopts its trace (proofs_answers.nika `proofs_trace_adopted`). The brief named none of these.
3. **Checks:** the timing probe (needed); the instrumented run (it gave the cause split); the `--locked` run (it ruled out the double pass, but a cheaper check would have done). The lowered-file instrumentation is effort the next builder should not have to repeat.
4. **Change:** an issue with a cost target should come with a ready miss-trace switch, or a note that none exists. Ideally that is an env-gated counter in `rules_check_once` (Nikaia, not a hand-patched lowered file).
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause (held sets cleared each round) is not where the time goes. The misses come from summaries that truly changed between rounds and from new keys made by batch halving.
   - `broke I5`: the 19.0 s figure is from c7b8cec8b; packages/logic has grown by about 36k lines since then, so the target no longer measures the same work.
   - `rules-gap`: the issue does not split the cost between the cache-miss part and the rest. It also does not say that std's 14 s is not rule walks.
6. **Traps:**
   - `Fact: Ledger and bounds proofs | lower-std --locked on a HEAD copy passing shows every bp_pre_walks book-alone walk was adopted, so repeated fields/returns rounds in a trace are not a second searching pass.`
   - `Fact: Core | a cold lower-std --sysroot run on a git archive of HEAD costs 7-8 minutes, so plan at most two per run.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | the rule-search cache key and freshness are rules_checked_key/rules_checked_fresh in crates/nikaia-compiler/src/bounds_rules.nika (3122-3170), and batches are halved in rules_holding_why (2833-2973).`
   - `Fact: Ledger and bounds proofs | measure with NIKAIA_LOWER_TIMES=1, a fresh NIKAIA_LOWER_CACHE_SALT and lower-std --sysroot COPY/crates on a git archive of HEAD, reading the 'ledger panics' lines.`
   - `Fact: Ledger and bounds proofs | 2026-12-14 at 3c8c8b249, ledger panics took 76.6 s for packages/logic and 14.1 s for std (85.3 s / 15.0 s with --locked); about 75 s of logic's time is checked-cache misses, 38 s from changed summaries (SvSimplex) and 37 s from new keys made by batch halving.`
