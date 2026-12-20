1. **What cost the most.** First, finding the cause: the issue pointed to `expect_kept_asked`, but the real cause was `tier_hand_back` in text_tiers.nika, and I only found it by tracing with a temporary `eprintln` in views.nika. Second, three build cycles of about 10 minutes each. One was lost to NK2105 (returning sets from inside a loop). Another was lost to a regression in ledger.nika: `a_bound`/`a_param` hand a whole parameter back in a tuple, so the parts became views.
2. **What I looked up.** I had to find out that a tuple type keeps its parts in `Type.generics`, the fields of `Stmt::Let`, that `rebinds` also counts the `let` itself, and that test programs only run through `nikaia test` and not `nikaia run`. A pointer to text_tiers.nika `hb_fn`/`hb_root`, the code that decides when a non-text result is a view, would have saved the tracing.
3. **Checks.**
   - Useful: the old-binary probes, the trace, three build cycles, the probes n1–n4, `test --known`, the filters tuple (111), hands_back (34) and through_a_let (3), the fixpoint check, and pre-push.
   - Wasted: a wait loop that matched its own `pgrep` and ran for 10 minutes; running `fmt` with HEAD's binary, which reflowed about 470 lines of other code that I then had to undo; and the NK2105 cycle, which a quick check of the file before the build would have caught.
   - Also: the report has 20 lines, over the brief's limit of 15.
4. **One change that would save the most.** builder.md should say: "never run `nikaia fmt` in place on a shared file; format a scratch copy and take only your own hunks", and it should name which binary's `fmt` matches the committed style.
5. **What the issue lacked.**
   - `wrong I7`: the suspected `check_arm_leaves.nika expect_kept_asked` only reports the refusal; the cause is in text_tiers.nika `hb_root`/`hb_fn`.
   - `broke I7`: the cause carried no settling check.
   - `knowledge: Lowering | a whole parameter handed back inside a tuple is a move that std's ledger.nika relies on (a_bound, a_param), so only places inside a parameter may become views`.
6. **Traps for the next builder.**
   - Fact: Core | `pgrep -f PATTERN` inside a `bash -c` wait loop matches the loop's own command line, so it never ends; wait with `run_in_background` instead.
   - Fact: Core | `nikaia fmt` from target/bins/<HEAD> reflows multi-line `if` conditions in files it did not change, so format a scratch copy and apply only your own hunks.
   - Fact: Lowering | a `return (a, b)` inside a `for` loop, where `a` and `b` are declared outside it, draws NK2105; move the test into a helper or into `.any()`.
7. **Work area: views inference.**
   - Fact: Views | Whether a non-text result is a view (D12, D16) is decided in text_tiers.nika `hb_fn` → `hb_roots`/`hb_root_within`/`hb_tuple_views` (as of f29f4750, 2026-12-19); views.nika `rsrc_seed` infers borrows only for results this pass has marked.
