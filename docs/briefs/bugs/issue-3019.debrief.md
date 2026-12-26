1. **Most cost:** two wasted build cycles. My new recursive functions had no `sync`, so lower-std refused them with NK2202. Then a redundant `?? continue` inside a `match … found =>` arm got through lower-std as warning NK1216 only, and rustc failed with E0308 in the build. After that, finding out why the "use before a change" control also ICEd: the task-block `List` has no `#[may_dangle]`.
2. **Looked up:** where NK2305 comes from (`view_changes.nika`, `vc_block_from`); that `lent_fields` (check_facts) is the checker's record of what the lowering lends into a field; `check_visit_stmt_blocks`; `view_list_drops` in check_core_stmt; that a missing `.stderr` must exist (empty) before `--bless` writes it.
3. **Checks run:** probes on HEAD and on my build; the fails-before check on the unfixed binary; `tests/compiler` filtered by view, lent, field and struct; clippy; fmt; pre-push; and `--lib view_changes::`, which was wasted because it holds 0 tests.
4. **One change:** builder.md should say that every recursive helper called from a `sync` caller needs `sync` written out, and that NK1216 in `std` code breaks the lowered Rust. Each cost a full cycle.
5. **What the issue lacked:**
   - `rules-gap`: it did not name the probe's other shapes (a direct `ns[0].raw` push, `ns.push` as the change, a `let` holder). I had to find all six NK1343 shapes myself.
   - `knowledge: Lowering | a String field of a struct can become a borrowed str field (`E<'a>`), and `facts.lent_fields` is the record of where.`
   - The suspected cause was right in substance, so no `wrong I7`.
6. Traps the next builder will meet:
   - `Fact: Core | a vc_*/check_* function that recurses and is called from a sync caller must be marked `sync`, or lower-std reports NK2202 at the topmost caller.`
   - `Fact: Lowering | `nikaia test --bless` writes no `.stderr` for a new test until an empty `NAME.stderr` exists.`
   - `Fact: Lowering | a list (block List, no #[may_dangle]) of structs with a borrowed field keeps its source borrowed until the list is dropped; view_list_drops covers only Vec[view].`
7. Work area (view changes, NK2305):
   - `Fact: View changes | NK2305 is view_changes.nika (vc_block_from, vc_stored_views); the checker facts it needs come in through VcAsk, filled in emit_contracts.nika and check_walked.nika plus three Rust plumbing files (view_changes.rs, check/host.rs, contracts/keep.rs).`
   - No figure was measured.
