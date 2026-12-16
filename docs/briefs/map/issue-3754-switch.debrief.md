1. **Most time:** the bootstrap. The table's rules made a proved slice copy lower to Rust that didn't compile, which broke the shared std. Fixing the emitter then needed a two-stage cycle with HEAD's `table.nika` swapped in. After that, the measuring rounds took about 40 minutes of wall time. One round was lost because `1brc.nika` refused an absolute input path.
2. **Looked up:**
   - ADR-369 D2/D3 and `tr_changed_outside`: a field write on a value other than `self` drops the rules at every entry.
   - The bench inputs (`target/brc-bench`, `target/game-bench/out`) and the project manifest from `brc.nika`.
   - The lint allowances on the runtime module in `lib.rs`.
3. **Checks:**
   - Useful: `check --bounds`/`--asserts`, the scratch bisect probe, the filtered tests (221), pre-push `expectations` (it caught the `mapTable` warning), and callgrind with line tables.
   - Wasted: my first bisect script (it cut closing braces) and the first 1brc run.
4. **Change:** builder.md or the facts should give a ready measuring script for map, brc and game. It would set the workload in the source, use relative input paths and a HEAD sysroot, and print before/after Ir side by side.
5. **What the issue lacked:**
   - `wrong I7`: the issue implied the rules would bring the switch near +4.4 %. Measured with them it is +7.6 % knuc, +11.9 % churn, +12.9 % naive.
   - `rules-gap`: no rule asks an issue that re-applies a stored patch to say which commit its "before" figure is measured at.
   - `knowledge: Measuring | examples/1brc.nika only opens an input given as a relative path under its working directory.`
6. **Traps:**
   - `Fact: Lowering | A proved copy into a \`mut\` cut of a raw run (\`to[a..<b] = from\`) lowered to \`&mut to\` (rustc E0596) before dd57b861; a fix to the emitter that std itself needs means lowering with the old .nika first, then building, then lowering again.`
   - `Fact: Ledger and bounds proofs | Any write to a field of a ruled type through a value other than \`self\`, even inside its own method, takes the type's rules out of every method's entry facts (\`tr_changed_outside\`), so build the value as one literal.`
   - `Fact: Lowering | A checked literal of a ruled two-word type is bound as \`camelCase\` (\`mapTable\`), so std's lowered runtime needs \`non_snake_case\` allowed, or every program build shows a rustc warning.`
7. **Map table:**
   - `Fact: Map table | 2026-12-14, da406960: table.nika --asserts proves 222/222; --bounds proves 18 of 24 indexes and 184 of 205 operations.`
   - `Fact: Map table | 2026-12-14, bbee7646 + dd57b861, switch from wip/3754-map-on-table vs hashbrown: knuc 149,979,621 → 161,337,306 (+7.6 %), churn 16,149,978 → 18,067,301 (+11.9 %), naive 372,153,485 → 419,980,969 (+12.9 %), 1brc 149,500,018 → 155,562,680 (+4.1 %).`
   - `Fact: Map table | The next costs to cut are fixed's unproved ctrl[index], insert_at's guard and insert_index running as a separate call.`
