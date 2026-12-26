1. **Most cost:** three `lower-std`/build cycles of about 7-9 minutes each, partly because my own `grep` hid the `Error: error[...]` refusals. After that, the false NK2305 in my own test, and the last test run: the `trait`, `keep`, `lend` and `impl_` filters plus an over-10-minute pre-push.
2. **Looked up:** where a trait, impl and bound get their lifetimes (`emit_item.nika`, `emit_tables.nika`), the ledger's `stores` column, who raises NK1264 (`check_keep_marks.nika`), and that Part I has no trait values.
3. **Checks:** six new tests on the old and new compilers, the four filters on both settings, `text_tiers`, unit and `it` tests, clippy, fmt, warnings and pre-push. Wasted: clippy run twice because `head` cut its result, and the first bless, which recorded a stray NK2305. In the project, the old-compiler failures proved little, since the new `src` file alone breaks that build. I reran four tests standalone; the two foreign-trait tests have no such standalone run.
4. **One change:** builder.md should say that a new file in `tests/compiler/src/` breaks every test on the old compiler, so "failed before the fix" needs a standalone run.
5. **Issue lacked:**
   - `wrong I7`: it says an owned value is already refused; in the same package it is accepted.
   - `wrong I5`: step 3 asks for a trait value, which the language does not have.
   - `knowledge: Lowering | A trait's lifetime must be written alike on the trait, each impl, each bound and each projection, all in emit_item.nika.`
6. **Traps:**
   - `Fact: Core | A new file in tests/compiler/src that the old compiler cannot build fails every test there, so show a test's old failure with a standalone copy.`
   - `Fact: Core | Read a .stderr after --bless-stderr, since it records unrelated findings too.`
   - `Fact: Core | lower-std prints refusals as "Error: error[...]" as well, which a grep for ^error misses.`
7. **Same area** (no topic section named; I worked in views and keep):
   - `Fact: Views | view_changes.nika's vc_method_keeps matches by method name over the whole ledger, so an unrelated method of the same name can cause a false NK2305 (2026-12-26, 7623b174).`
   - `Fact: Views | Start in check_keep_marks.nika (NK1264), views.nika (rsrc_kept_by_bound) and emit_tables.nika (emit_tables_keeping_traits); measure with nikaia test --both-settings --project tests/compiler --filter keep: 349 passed (2026-12-26, tree of 7623b174).`
