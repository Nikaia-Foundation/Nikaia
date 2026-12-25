1. **Most turns:** sorting about 200 grep hits over some 40 column names in the `check_*.nika` files, one function at a time. Many of them were false hits on the syntax tree (`item.attributes`, `gram.rules`, `read.places`). The job also filled my context once, so the conversation had to be summarised and picked up again.
2. **Looked up:** the order inside `ledger_infer_package` (item loop, then walk 1, then the inference passes) and which columns `declared_function` writes. That list (declared, spelled only in ledger files, inferred) is the key to the whole inventory, and the brief could have handed it over in one paragraph. I also had to find the third walk in `contracts/panics.rs` myself.
3. **Checks:** `pre-push.nika` was green (index, fmt, adr-refs) and the commit dry run was clean. Nothing was wasted. No build or tests ran, since this is a doc-only change.
4. **Change that would save the most:** a research brief should name the scanner tool, or `scripts/where.nika -- --callers` across a set of column names, that prints each hit with its enclosing function. I wrote that script myself in the scratchpad (`scanall.sh`), and it cost about 10 turns.
5. **What the issue lacked:**
   - `knowledge: Ledger and bounds proofs | walk 1 runs against the own ledger with declared columns only, while library columns are already final.`
   - `rules-gap`: the issue asked for "every read" but gave no grain, so I grouped C rows by column. Per-site lines would have run to about 200 rows.
6. **Traps the next builder will meet:**
   - `Fact: Ledger and bounds proofs | The catch binding's error type is Unknown in walk 1 for own callees, because the thrown set is inferred later; walk 1 and the final check type it differently.`
   - `Fact: Core | target/nikaia-project-tests stood at 2.8G on 2026-12-08 even with NIKAIA_CACHE_LIMIT=2G set, so pruning may be lagging.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | The inventory of the check walk's ledger reads (A / A-blocking / C) is docs/phased-lowering-ledger-reads.md, 2026-12-08, commit 91454eca. Only two families are A-blocking: the catch thrown set (about 12 sites) and is_sync in Ty::Fn/Ty::Seq (2 sites).`
   - `Fact: Ledger and bounds proofs | The inference order is in ledger_items.nika:ledger_infer_package (~965-1060) and the declared columns are in declared.nika:declared_function (~296-470), as read 2026-12-08 at d553bc04d.`
