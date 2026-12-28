1. **Most time:** four `lower-std`/build cycles. The first `lower-std` passed the 10-minute foreground limit; the later cycles took up to about 20 minutes each. Two were avoidable: I first built nested taking out of `mut` places and dropped it, then found three false refusals in tuples only after a build.
2. **Looked up:** how NK1131 is split between `check_takes.nika` (given to a keeper) and `check_core_leaves.nika` (handed back), ADR-views-v5 D18/D20/D33, and the known-defect steps in `tests/compiler/tests/known/README.md`.
3. **Checks:** probes on old and new binary, six `nikaia test --filter` runs, clippy, fmt, `unproved`, warnings, full pre-push. Wasted: `--only expectations` with nothing staged (skipped), one `element` run that raced my missing `.stderr`, and the test and lint round before the tuple fix.
4. **One change:** `builder.md` should say that a new refusal's probe matrix includes programs that must stay accepted (view slots in tuples, lists, fields, `match`, returned views), run on the old binary before the first build.
5. **Issue lacked:**
   - `rules-gap`: no neighbouring shapes that must stay accepted, such as `let t: (i64, ref String) = (1, b[0][0])`.
   - `knowledge: Core | NK1131 for an element is decided in an_element_refused (check_takes.nika) when a keeper gets it and in check_core_a_lent_place_given_away (check_core_leaves.nika) when it is handed back.`
   - The cause was honestly marked unknown, so that is no breach.
6. **Traps:**
   - `Fact: Core | nikaia test --bless writes no .stderr for a new refusal test until an empty NAME.stderr exists.`
   - `Fact: Core | nikaia test can rewrite the toolchain line of tests/compiler/nikaia.lock and three packages/*/nikaia.lock files; restore those lines before the commit.`
   - `Fact: Lowering and lower-std | dotted_path returns null for any place with an index or a call in it, so a check that returns on null silently accepts nested elements.`
   - `Fact: Probes | A new refusal is also probed in a tuple's view slot, since element_parts_in_tuples defers it there until the slot is known.`
7. `Fact: none` (no topic section was named, and I measured no figure for one).
