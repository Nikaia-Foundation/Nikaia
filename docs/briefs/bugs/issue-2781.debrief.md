1. **Most cost:** the time went to proving which commit fixed it, not to finding that it was fixed. That took two uncached `lower-std` runs on the archive copy (about 5 min each), plus a build without the fix and a rebuild in the shared tree. I also spent about 6 turns grepping for where `CheckFlow` is reset per function, and never found it.
2. **Looked up:** dating the Found by the Variable arm's line number over `check_core_places.nika`'s history (line 1327 means 2026-11-21/22). Then the list of commits after that date touching `check_core_flow.nika`. A filing date on the issue would have given me that window directly.
3. **Checks:** the Found probe uncached with HEAD's binary and again with the unfixed one (both needed); probes p1/p2/p3 (p1 wasted: a cross-function shape whose `return` was not inside a match arm passed even without the fix); the test in both settings; pre-push. Wasted: the grep for where the flow is reset.
4. **Change:** builder.md could say: "to show that an older commit fixed it, take its hunk out of the tree, run `$NIKAIA_OLD lower-std`, build once, copy the binary to the scratchpad, then put the hunk back." That is the only way to get a pre-fix binary here, since `target/bins` holds only the last few heads.
5. **Issue:**
   - `rules-gap`: the Found carried neither the commit nor the date of the binary that ran it, so I had to date the run from line numbers.
   - `wrong I7`: the suspected `lent_bindings` / `std_gets` id collision was false; the real cause was `read_a_map` leaking out of a `return`.
   - `knowledge: Lowering and lower-std | a whole-std lower-std with a fresh NIKAIA_LOWER_CACHE_SALT takes about 5 minutes wall (11.6 min user, 2026-11-30, 9e63f6de3), not the 40 s Core quotes for a cold run.`
6. **Facts (traps):**
   - Fact: Lowering and lower-std | `state.flow.read_a_map` is reset only by a `let` and by a match subject (since the fix for #2938), so a map `get` in a `return` once leaked into a later `match`'s arms and made them bind by value; suspect this flag first when lowered output flips between `ref` and by-value bindings.
   - Fact: Core | `target/bins` holds only the last three heads, so a binary from before an older fix has to be built in the tree with the fix's hunk taken out, then copied to the scratchpad before the tree is restored.
7. **Work area:**
   - Fact: Lowering and lower-std | `NIKAIA_LOWER_CACHE_SALT=x lower-std --sysroot COPY/crates` re-lowers all 276 compiler files plus 19 runtime files in 5m13s wall (2026-11-30, 9e63f6de3).
