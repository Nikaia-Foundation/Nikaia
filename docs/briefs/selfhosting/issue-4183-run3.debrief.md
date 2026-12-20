1. **What cost the most.** Gaps in the lowering that showed up only after a move was translated:
   - In run 1 it was `?.position`/`?.enumerate` (fixed in 6379ce2b).
   - At the end it was a `null` handed to a declared contract fn's `ref T?` parameter. It lowers to `&None` where the Rust takes `Option<&T>`. I was tracing `lends_with` and `the_compiler_writes_the_reference` when the run ended. Step 3 (order/sharing/tether, `ledger_empty`, `finding_of`) is still **uncommitted** in the tree, and the final report was not written.
2. **What I had to look up:**
   - how a contract writes a parameter it takes by value (there is no `keeps` field in `crate.contracts`);
   - that there is no `Ledger::empty()` in Nikaia (NK1245);
   - how `ref T?` lowers for own fns versus declared fns;
   - the Rust callers and facade lines of each moved file, found by grep.
3. **Checks.**
   - Ran: `nikaia check` on `ledger_columns.nika`, `lower-std` (once per change), `cargo check`, and the touched `it`/`tests/compiler` filters, clippy and pre-push for steps 1 and 2.
   - Wasted: the pre-push runs, which repeated two red programs that were already red on HEAD (`let_moved_read_again`, `a_moving_field_taken_out_of_a_parameter_still_keeps_it`).
4. **One change that would have saved the most:** the brief lists, for each moved Rust file, its callers, its facade lines in `testing.rs`, and the Rust signatures that cross the boundary (owned versus lent, `Option<&T>`). That would have saved about a third of the turns.
5. **What the issue lacked:**
   - `rules-gap`: no rule asks a move issue to list each file's call sites and facade exports.
   - `knowledge: Lowering | a declared contract fn's parameter is lent at the call unless the contract shows it is kept; there is no field for that, so an owned Rust parameter needs the conversion written in Nikaia`.
   - `knowledge: Lowering | a null for a declared fn's ref T? parameter lowers to &None, not None (suspected: lends_with in lends.nika answers true because moves(Nullable) is moves(inner))`.
6. **Traps the next builder will meet:**
   - `Fact: Lowering | crate.contracts has no Ledger::empty; use ledger_columns.nika's ledger_empty() (contracts_headed with contracts::toolchain(), declared as a platform value).`
   - `Fact: Lowering | traits::from_nikaia takes a Finding by value, so Nikaia code calls ledger_columns.nika's finding_of rather than the declared Rust fn.`
   - `Fact: Core | pre-push shows let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it red on HEAD 02d8a69a and before, not caused by this move.`
7. **For the next builder in this area:**
   - `Fact: Self-hosting moves | moved code goes in crates/nikaia/src/ledger_columns.nika (lowered/ledger_columns.rs); Rust items it calls are declared in crates/nikaia/contracts/crate.contracts; measure with nikaia run tools/self-hosting.nika.`
   - `Fact: Self-hosting moves | 2026-12-20, commits 6379ce2b and 02d8a69a: throws.rs moved; order/sharing/tether are done in the tree but uncommitted, blocked on the &None lowering for buffer_plans' beside parameter.`
