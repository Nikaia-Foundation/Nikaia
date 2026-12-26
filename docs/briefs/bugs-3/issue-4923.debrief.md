1. **Cost:** the most time went on an optional sweep, `nikaia check` on 39 files that call `extend`. It hit the one-hour limit and was killed before pre-push started. Next were two build cycles; the second was needed because I found the `get` shape (`w[0].extend(w.get(1) ?? return)`) only after the first build.
2. **Looked up:** how `view_changes.nika` decides an argument is lent (`receiver_read`, `made`, `vc_handed`, `vc_lent_args`), where the checker handles `extend` (`check_core_call_on_extended`), and how the emitter binds arguments ahead (`hoisted_args`, `hoisted_lets`).
3. **Checks:** about 45 probes, `lower-std` fixpoint, 1130 compiler tests, 147 `it` tests, clippy, `cargo fmt` and pre-push (about 15 minutes). The sweep was wasted: `lower-std` already checks `packages/logic`. The filtered compiler tests largely overlapped pre-push's 1126 expectations.
4. **One change:** say in `builder.md` that a new refusal needs no sweep of `packages/logic`, since `lower-std` covers it, and that any other sweep gets a limit per file.
5. **Issue lacked:**
   - `wrong I7`: it traced the cause to the emitter's `slice_extends`; the missing refusal was in `vc_receiver_lent`, as the later comment said.
   - `broke I7`: the cause's other forms were not listed (a bound cut, `if`/`match`, a call's view, `get`, `w.extend(w)`).
   - `rules-gap`: the program the decision's help names was not probed for every item type; for `Bytes` in an element (`rs[i].v.extend(rs[0].b.clone())`) it gave NK1343.
   - `knowledge: Checker and views | A cut of a list of owned items handed to extend is already NK1102, so an NK2305 there would report one mistake twice.`
6. **Traps:**
   - `Fact: Core | nikaia check on one file of packages/logic checks the whole package and ran past 60 s for every file tried (2026-12-25), so give each file of a sweep its own timeout.`
   - `Fact: Checker and views | The result of w.get(i) ?? return has an owned type in the checker although it is a view, so ask the change walk (view_changes.nika), not Ty::is_a_view.`
   - `Fact: Lowering and lower-std | An emitter branch that writes a method's arguments itself must handle walk.hoisted_args and fill walk.hoisted_lets, or the argument is not bound ahead and rustc refuses the borrow.`
7. **Same area next:**
   - `Fact: Checker and views | NK2305 for an argument of the changing call is decided in vc_receiver_lent (view_changes.nika); a checker fact added to vc_lent_args reaches it without touching the Rust adapters (3ca32939, 2026-12-25).`
   - `Fact: Checker and views | vc_path_in drops indices, so ps[0].a and ps[0].b count as apart while the lowering borrows all of ps, which gives NK1343 (open, 3ca32939, 2026-12-25).`
