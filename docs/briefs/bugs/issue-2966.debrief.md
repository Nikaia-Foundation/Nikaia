1. **Most time:** the two build-and-lower cycles, about 10 minutes each. The second cycle was only needed because I noticed late that two fields sharing one type parameter need to share one open number. A probe matrix written before the first build would have saved that cycle.
2. **Lookups:** where open-number tracking lives and how it works: `open_list_of` in `check_numbers4.nika`, the `let` hull block in `check_core_stmt.nika`, and `open_literal_lists`. I also had to find out that a struct parameter appears in `FieldContract.ty` as `Ty::Var`, and where `struct_parameters` and `fields_of` are. The #2689 hull fix was the template, and the brief could have pointed to it.
3. **Checks:** I ran the probe matrix on old and new binaries, the new test plus its fails-before run, five related open-number tests, `lower-std` and its fixpoint, clippy on `nikaia-std --features compiler`, `cargo fmt` and pre-push. None was wasted.
4. **One change:** builder.md could tell a builder to list every probe shape before the first build, including fields or parts that share one type parameter.
5. **The issue:**
   - `knowledge: Core | An open-number gap of one value shape is usually fixed by copying the nearest recent template (#2689's hull block in the let); the issue could name it.`
   - Otherwise `complete`: the issue had the probe, the ADR and a suspected cause, and the cause was correct.
6. **Traps:**
   - `Fact: Lowering and lower-std | lower-std rewrites crates/nikaia-std/src/compiler/nikaia.proofs (hundreds of lines) after any checker .nika change; it is your file and goes into the commit.`
   - `Fact: Probes | A new open number keyed per sub-value (a field, a part) must be shared across positions of one type parameter, or two uses that type them differently reach rustc as a mismatch instead of an NK refusal.`
7. **Work area:** open numbers, ADR-285.
   - `Fact: Open numbers (ADR-285) | Key files: check_numbers4.nika open_list_of (what an expression hands on), check_core_stmt.nika let (where an open number is made: lists, hulls, generic fields since 9a8b9f76, 2026-12-05), check_flow.nika open_* maps, check_numbers3.nika (writes types: number_lets, or literal suffixes for open_literal_lists).`
