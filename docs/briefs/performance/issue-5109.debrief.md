1. **Most time:** two full cycles (`lower-std`, build, `lower-std`) of about 8 minutes each. The second was needed because my first draft asked a method's unbound type variable, which broke `Vec[ref S]` pushes. Pre-push took 10 minutes 23 seconds, nearly all of it `expectations`.
2. **Looked up:** which function judges a kept read (`a_map_read_kept`, `a_map_read_assigned` in `check_reads.nika`), its call sites, and how #5108 had solved the same case for text.
3. **Checks:** 264 probes before and after, 8 test filters at both settings, clippy, `unproved`, warnings, units, `check` over scripts and examples, pre-push, fixpoint. Wasted: `--filter _`, which matches all 5087 tests (I stopped it), one `lower-std` started on a wrong function name, one cycle restarted for a slip. I restarted it with `pkill` by name pattern, which was too broad on a shared machine; I found no other agent's run hit.
4. **One change:** `builder.md` should say to run each shape first as the direct read and then in arms, on the old binary: the direct form gives the expected result for free.
5. **Issue lacked:**
   - `broke I7`: the cause's other forms (`match`, block, `??` chain, typed `let`, assignment, unnamed push) were not run or named; they failed too.
   - `knowledge: Core | #5108's commit 4a605933e7 made the same change for text in check_core_stmt_let.`
6. **Traps:**
   - Fact: Core | `nikaia test --bless` writes no `.stderr` for a test that has none; create a non-empty one first, then bless.
   - Fact: Core | `nikaia test --filter _` matches every test, so it is the full suite.
   - Fact: Core | Stop your own background cycle by pid after checking its cwd and parent, never with `pkill -f`: other worktrees run the same commands.
   - Fact: Lowering and lower-std | A method's arguments are checked first against the unbound signature (`check_arguments`, want is `Ty::Var`) and again with bound types (`check_core_call_on_given`), so a rule on the wanted type must skip `holds_unknown()`.
7. **Next builder, element reads past a jump:**
   - Fact: Views of elements | Key functions: `check_core_stmt_elements_read` and `check_core_stmt_let` (`check_core_stmt.nika`), `a_jump_read_kept` (`check_reads.nika`), `check_core_a_lent_place_given_away` (`check_core_leaves.nika`).
   - Fact: Views of elements | Measure with `nikaia test --both-settings --filter past_a_jump` in `tests/compiler`: 30 tests, all green (2026-12-27, e4fd211ab8).
   - Fact: Views of elements | 13 neighbouring shapes still fail, each a `Found:` with its probe in the #5109 report (2026-12-27, e4fd211ab8).
