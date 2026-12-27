1. **Cost:** deciding what counts as a copy. My first `keep_marks_a_copy` read only `library`, so it falsely refused a dependency's type and cost another build cycle of about 5 minutes. Before that, the breakage scan over 524 files showed that code parameters are pinned by ADR-277 D17.
2. **Looked up:** ADR-277 D17 against ADR-views-v5 D2, the rule that a copy is never asked for `keep` (#1254), the transition rule for `NK2302`, and which ledger holds a dependency's types.
3. **Checks:** ran `lower-std` and its fixpoint, the fast build, touched tests, `it keeps::`, clippy, fmt, warnings, unproved, and pre-push with expectations. Wasted: clippy (no hand-written Rust changed), the separate expectations run (pre-push had already run it), and two probes calling `time::ms` and `time::millis`, which do not exist.
4. **One change:** have the brief run the issue's probe on HEAD and list every ADR that names the expected code. That would have shown both the copy and the D17 conflict at the start.
5. **Issue lacked:**
   - `wrong I5`: the expected `NK1264` is false for the probe as written, since `E { n: i64 }` copies.
   - `rules-gap`: no mention that ADR-277 D17 contradicts ADR-views-v5 D2.
   - `knowledge: Core | A dependency's types and functions are in the package's `own` ledger under its prefix (`lib::Item`), while `library` holds std and the described Rust crates.`
6. **Traps:**
   - Fact: Core | A check that asks a ledger about a type must read both `own` and `library`, or it misjudges types of a dependency.
   - Fact: Core | A probe about `keep` or moves needs a value that moves (a struct with a `String`), because a struct of numbers copies and is never asked for `keep`.
   - Fact: Core | `nikaia test --bless` does not create a missing `.stderr`; `--bless-stderr` does.
7. **Next builder, same area:**
   - Fact: Keep marks | `check_keep_marks.nika` holds `NK1264` (`keep_marks_past_trait`) and `NK2302` (`keep_marks_of_body`, `keep_marks_fed_without_from`), and all three ask `keep_marks_a_copy` what copies.
   - Fact: Keep marks | Code parameters are skipped in `keep_marks_past_trait` because tests pin ADR-277 D17's union; changing that needs a decision first.
   - Fact: Keep marks | Check a change with `nikaia test --filter an_impl_` (22 tests) and `--filter a_trait_` (24 tests) in `tests/compiler`, plus `it keeps::` (33 tests), counts of 2026-12-26 at 4f841f2cac.
