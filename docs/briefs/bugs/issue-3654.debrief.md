1. **Most time:** the one build cycle, `lower-std`, then the build, then `lower-std` again, about 10 minutes, and an idle `sleep 1` while I waited. Its output file came back empty, so I checked `git status` by hand to confirm the lowered file had changed.
2. **Looked up:** where `[v; n]` is lowered. Grepping `from_elem` first led me to the `resize`-folding path in `emit_stmt.nika`, which was the wrong place. The real site is `emit_core_list_repeat` in `emit_core_places.nika`. I also checked the AST variant name (`Expr::LitNull`), the array type syntax (`Array[T, N]`, not `[T; N]`), and that `List::from_iter_in` and `place::Outside` exist.
3. **Checks:** the issue's probe and the array twin, both run on `$NIKAIA_OLD` (useful). The cycle, the new test with `--both-settings`, `pre-push`, and the commit dry run were all needed. Wasted: the `sleep 1`, and the probe that used `[T; N]` and failed to parse.
4. **One change:** name the emitter function in the issue's *Locations* (`emit_core_list_repeat`). It would have saved about 4 turns of grepping.
5. **Issue:**
   - `broke I7`: no file or function was named for the lowering site, and no cause was marked traced or suspected.
   - `rules-gap`: the issue didn't mention the array twin, `Array[K?, N] = [null; N]` (rustc `K: Copy`), which fails for the same reason. I7 asks to run other forms only for a traced cause, and here no cause was traced.
6. Facts:
   - `Fact: Lowering | A repeated literal `[v; n]` is lowered in `emit_core_list_repeat` (`emit_core_places.nika`): `[v; _]` for an array, `vec![v; n]` (`List::from_elem`, `T: Clone`) for a list; the `let mut x = []; x.resize(n, v)` fold is a separate path in `emit_stmt.nika`.`
   - `Fact: Probes | A fixed-size array type is written `Array[T, N]`; `[T; N]` in a type position fails with "Expected type here".`
7. `Fact: none`
