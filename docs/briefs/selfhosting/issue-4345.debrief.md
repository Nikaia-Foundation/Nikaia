1. **What cost the most:** the source formatter. `nikaia fmt` on `emit_core_calls.nika` and `text_tiers.nika` reformatted about 1,900 lines of old `if`-head shapes (#4100). I had to restore both files from HEAD and graft back only my own hunks, and one of my emitter hunks had merged with an unrelated drain hunk. Second: guessing emitter APIs (`self.names`, `args.get`) before I read how the enclosing method resolves a name (`emit_text(world, method)`).
2. **What I looked up that the brief could have given:** how `Hand::Items` reaches the AST (`text_tiers_write.nika` wraps the node in an `either_items` call with its own id), and that `container_of` (`tiers.nika`) returns null for view types.
3. **Checks:** issue probe on `$NIKAIA_OLD`; one cycle plus a fixpoint build; neighbour-shape probe on old and new binaries; `test --known`; `it` `text_tiers::`; `tests/compiler` `--filter extend` and `--filter either`; clippy; pre-push. None was wasted. Only the `sleep 1` no-op call was useless.
4. **One change:** builder.md should say that to format a `.nika`, you run `fmt` on a scratch copy and diff only your own region, never on the tree file. That one line would have saved the whole restore-and-graft detour.
5. **What the issue lacked:**
   - `wrong I7`: the issue said `extends_linked` links `out` to the lent parameter. It returns false for a `ref` container, so nothing is linked; the gap was that `extend` wrapped only walks.
   - `rules-gap`: the issue named only the list shape. The set copy and the local-list copy failed the same way, and no rule asks an issue to try a `std` container's sibling types.
6. **Traps:**
   - Fact: Checker and views | The tier pass wraps a handed-over value in an `either_items()` method call with its own id, so an emitter case keyed on `node_key(args[0])` (e.g. `collection_clones`) must look through that wrapper.
   - Fact: Core | `nikaia fmt` on a pre-#2976 compiler file rewrites hundreds of lines; run it on a scratchpad copy and diff it, so only your hunks change the tree file.
7. Fact: none
