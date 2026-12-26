1. **Cost:** waiting on two full build cycles (old `lower-std`, build, new `lower-std`, fixpoint), about 10 to 15 minutes each. The second was needed only because the run was killed mid-clippy and HEAD moved by a merge. The cause itself took about 8 turns: diffing the lowered `ref String` and `String` probes led to the missing `let mut v = v;` rebind.
2. **Looked up:** how the `#490` view-list rebind works (`check_core_view_lists_end`, `view_list_rebinds`) and that a block `List` has no `may_dangle` drop. No facts line says that drop-order NK1343s come from there.
3. **Checks:** the probes on old and new binaries, the new test in both settings, four related `--filter` runs, the fixpoint, fmt, clippy and pre-push were all useful. Wasted: the first clippy (killed) and the first fixpoint (redone after the merge). Waiting in long `until grep` calls also hit the 600 s tool limit once.
4. **Change:** a facts line: "rustc `X does not live long enough` at a call that fills a caller's list is the view-list rebind of `check_core_stmt.nika` (`check_core_view_lists_end`); diff the lowered code against a variant that works first."
5. **The issue:**
   - `wrong I7`: it suspected the ledger records a written `ref String` as lent. The real cause was that `check_core_ty_holds_a_list_of_text` took only `Vec[String]`, so the caller's tuple list was never bound again after `n`.
   - `knowledge: Lowering and lower-std | A block List of views has no may_dangle drop, so a list declared before the text it views must be bound again after it (view_list_rebinds), or rustc gives NK1343.`
6. Fact lines:
   - `Fact: Lowering and lower-std | A widened view_list_rebinds rule rewrites many lowered tool files (26 in #2756) with "let mut x = x;" lines only; check the diff holds nothing else, then build once more for the fixpoint.`
   - `Fact: Probes | A list declared with view elements (Vec[ref String], Vec[(u32, ref String)]) given an owned local by push is NK1343 "mismatched types" on develop (2026-11-30, 8f82c0ee4); avoid it in probes until fixed.`
7. `Fact: none`
