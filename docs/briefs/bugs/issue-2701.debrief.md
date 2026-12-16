1. **Most cost:** four build cycles of about 8 minutes each, all spent finding which held type a cut binds. I had to find out three things:
   - ADR-views-v4 D5 infers `Vec[String]` as `Vec[ref String]`.
   - `text_tiers.nika` lawfully extends a `Vec[ref Expr]` from a lent list.
   - The text view is named `str` (TEXT_VIEW) inside the checker, so `is_a_view_of_a_string` (which matches "String") misses it.

   One cleanup also deleted a parameter by accident, which cost a fix round.
2. **Looked up:**
   - The issue cites ADR-collections-v3, but the record is now v4.
   - Where `extend` is checked: `check_core_call_on_extended`.
   - The NK1131 element give-away check in `check_core_leaves.nika`.
   - `unviewed_type` and `TEXT_VIEW` in `check_types.nika`.
   - That a cut parses to `Expr::Index{index: Expr::Range}`.
3. **Checks run:**
   - the shape matrix (14 shapes) on each build
   - the lower-std fixpoint by md5
   - both new tests, plus the old binary for fails-before
   - `--filter extend --filter lent --both-settings` (192 tests)
   - pre-push and `--only expectations`

   Wasted: the build whose `is_a_view_of_a_string` exemption was blind to `str`, which only a trace could show. The trace finding with `eprintln` drew NK2605 and needed another round.
4. **One change that would have saved the most:** the facts should say that the text view's internal name is `str`, and that `unviewed_type(ty).text() == "String"` is the test for "a view of text".
5. **What the issue lacked:**
   - `wrong I5`: it cites ADR-collections-v3 D3, but the record is adr-collections-v4.md.
   - `knowledge: Lowering | a list declared Vec[String] and filled only from views is inferred Vec[ref String] (ADR-views-v4 D5), so a check on the bound T sees a text view.`
   - `rules-gap`: no rule asks the issue to name the legitimate shapes in std that a new refusal must keep allowed (`reads.extend(given)` in `text_tiers.nika`).
6. **Traps the next builder meets:**
   - Fact: Core | A checker trace that pushes an NK finding refuses all of std, so the first `lower-std` of the next cycle must run on the HEAD binary in `target/bins/<sha>/nikaia`.
   - Fact: Lowering | The text view's name inside the checker is `str` (TEXT_VIEW): test a text view with `unviewed_type(ty).text() == "String"`, never `is_a_view_of_a_string`.
   - Fact: Lowering | `eprintln` in a `sync` compiler function draws NK2605; trace with a temporary `check_refusal` finding instead.
7. Fact: none
