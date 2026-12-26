1. **Most time:** waiting on runs, not searching. The `lower-std`, build and `lower-std` cycle took about 10 minutes, and the 182 Rust `it` tests took 610 s. Finding the cause took about 6 turns. Two extra test turns went to things I could have known: a missing `keep` on `make_short`, and `--bless` not writing the `.stderr` for a refusal test.
2. **Looked up:** where the error text is raised (`rsrc_report` in `views.nika`), the struct literal walk `rsrc_struct_fields`, and the helper `rsrc_type_holds_view`. I also had to find that ADR-353 has no file and that the field rule is ADR-views-v4 D5. Finally, the three tests named in *Done when* exist nowhere.
3. **Checks:** issue probe plus 3 variants on the old binary; the build cycle; the new programs under both settings; fails-before on the old binary; `--filter field` (188) and `--filter keep` (121); the Rust `it` view modules (182); `pre-push`. The `it` run was the costliest and found nothing, since the program filters cover the same ground. The first `--bless` was wasted.
4. **One change:** the brief should give the function behind each NK message (NK2302 "hands back a view of" → `views.nika` `rsrc_report` / `rsrc_struct_fields`). Also, builder.md should say a refusal test's `.stderr` is written by hand: `--bless` does not create it.
5. **What the issue lacked:**
   - `wrong I7`: it names the place as "`views.nika` / `check_walked.nika`" without marking it `suspected`. The defect is only in `views.nika` `rsrc_struct_fields`, which treats only text and scalar fields as owning.
   - `broke I5`: *Done when* names three tests that do not exist in the tree or its history.
   - `wrong I5`: it cites ADR-353 D1, which has no file in `docs/specification/adr/`.
   - `knowledge: Checker and views | NK2302's "hands back a view of a by-value parameter" comes from views.nika rsrc_report, and a struct literal's sources per field are decided in rsrc_struct_fields.`
6. **Traps:**
   - `Fact: Core | nikaia test --bless does not create a missing .stderr for a refusal test; write it from the run's output, from the error[...] line to the "N type error" line.`
   - `Fact: Checker and views | A test program carrying one keep function needs keep on every parameter its other functions keep, or NK2302 "is not marked keep" fails it.`
7. **Same work area:**
   - `Fact: Checker and views | rsrc_struct_fields (views.nika) drops a by-value parameter's !/= sources for a field whose type holds no view (rsrc_type_holds_view false, not either) when given whole (#1637, commit 41876da6, 2026-11-21).`
   - `Fact: Checker and views | cargo test --profile fast -p nikaia --test it -- views_handed_back:: views_kept:: stored_views:: tethers:: tether_keep:: keeps:: text_tiers:: element_views:: field_paths:: runs 182 tests in 610 s (2026-11-21, 41876da6).`
