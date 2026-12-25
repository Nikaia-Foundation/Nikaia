1. **What cost the most:** following the issue's named cause (`view_of_type`) before one typed probe (`let n: bool = ws.first() ?? return`) showed the value was already `Seq`. After that, it took several reads to find where `CheckLocal.lent` gets set, across `check_core_stmt_let` and `check_core_stmt_for`. One build cycle was lost to NK2105: I used `name` after passing it to `CheckLocal::free`.
2. **What I looked up:** where a `for` binding is marked lent (`check_core_stmt.nika` around line 5026, and the `let` site around line 2864), and the NK2702 helpers in `check_takes.nika`. I also learned from the citation check that ADR-094 is archived and now lives in ADR-views-v5 (D4→D5). The issue cited ADR-094 D4, and I copied it.
3. **Checks:**
   - Run: the probe matrix on `$NIKAIA_OLD` and on the new binary, two `lower-std`/build cycles, the new test in both settings plus a fails-before run, the `fmt` scan on a copy, clippy on `nikaia-compiler`, and pre-push (the expectations step, then `fmt`, citations and `version`).
   - Wasted: the first cycle, which `lower-std` refused (NK2105), and the full pre-push run, whose `tail -15` cut off the citation-check result, so I ran that step again on its own.
4. **One change:** builder.md could say: "a checker NK refusal of a binding: print the binding's type with a typed `let` probe before you trust a traced cause." That would have saved about 8 turns.
5. **What the issue lacked:**
   - `wrong I7`: `view_of_type` turns a `Seq` into `Unknown`. It does not: the binding is typed `Seq`, and the missing piece is the `lent` flag in `check_core_stmt_let` and `check_core_stmt_for`.
   - `wrong I5`: it cites ADR-094 D4, which is archived. The live record is ADR-views-v5 D5.
   - `knowledge: Core | pre-push's adr-refs step refuses citations of archived ADRs; docs/history/adr/README.md maps each to its live record.`
6. **Traps for the next builder:**
   - Fact: Core | Piping pre-push into `tail` hides the result of each step; grep its output for `green|red` instead.
   - Fact: Lowering and lower-std | In a tools `.nika`, a value read after it was passed to a call that keeps it (`CheckLocal::free(name, ..)`) is NK2105 at `lower-std`; compute everything that reads it before that call.
   - Fact: Probes | `nikaia test --bless` does not create a missing `.stderr` for a new test program; `touch` the file first, then bless.
   - Fact: Core | On 2026-12-20, at e6ce298a5, `a_moving_field_taken_out_of_a_parameter_still_keeps_it` and `let_moved_read_again` were red on `develop`, so expectation runs show them failing.
7. **Work area:** I worked in the checker's lending rules; the brief named no topic section.
   - Fact: Checker lending (new) | A binding is marked lent by `CheckLocal.lent`, set in `check_core_stmt_let` (from `got` / `got_by_a_match` / `read_through_a_jump`) and in `check_core_stmt_for` (from `lent_by_a_call`, `walk_lent`, `lent_walks`); NK2702 for a lent sequence is `a_sequence_is_taken` in `check_takes.nika`.
