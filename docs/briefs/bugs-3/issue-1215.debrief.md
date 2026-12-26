1. **Cost:** four `lower-std` cycles of 15 to 29 minutes each. One was avoidable: my first #4497 version lost a keep that `a_list_literal_that_leaves_keeps_its_parameter` pins. Sorting six warnings that were already red also cost about 15 minutes, and the interrupted session cost a restart.
2. **Looked up:** which pass raises each refusal (`rsrc_*` in `views.nika`, `keep_receiver` in `keeps.nika`), that the marks and the ledger use two keeps walks, and how `warnings.nika --report` wants its path.
3. **Checks:** my new tests on the old and new binaries, two wide `tests/compiler` filters (1424 and 1363 programs), `it` modules, clippy, fmt, pre-push. Wasted: `nikaia check` on single compiler files (it checks the whole package and timed out), a `--findings` run on a copy without `packages/`, and `graph_place` in the foreground.
4. **One change:** `builder.md` should say to run the area's existing `keep`/`view` tests right after the first build, before the fixpoint `lower-std`.
5. **Issue** (judged from the rules as the brief quotes them; I did not open `docs/issues.md`):
   - `broke I7`: no cause named or marked unknown; `i64` passing where `int` failed would have pointed to it.
   - `knowledge: Checker and views | A written type name reaches the views and tier passes as "int", while a Ty from written_ty already says "i64".`
6. **Traps:**
   - `Fact: Checker and views | A list of scalar names compared with resolve(ty.name) must hold "int" and "scalar" beside "i64"; probe a scalar case with both int and i64.`
   - `Fact: Checker and views | Taking a text parameter out of keeps turns it into a str view in the checker, so String:: methods on it can draw NK1171.`
   - `Fact: Core | nikaia check on one crates/nikaia-compiler/src file checks the whole package and takes over 8 minutes; use lower-std for refusals.`
   - `Fact: Tests and the gate | scripts/warnings.nika --report takes only a path relative to and below the working directory, and a HEAD copy for lower-std --sysroot needs packages/ beside crates/.`
7. **Next builder, same area:**
   - `Fact: Checker and views | keeps.nika: keeps_by_position binds a destructured let per element, hand_back handles what leaves, keeps_a_refused_change exempts a change without mut (30e455c4, 2026-12-23).`
   - `Fact: Checker and views | The filters keep, view, tuple, lent, param and list run 1363 tests/compiler programs, all green on 2026-12-23 at 30e455c4.`
