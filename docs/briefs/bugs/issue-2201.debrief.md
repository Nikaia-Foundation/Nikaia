1. **Most turns:** finding the commit that fixed it. No binary in `target/bins` was older than 2026-11-22, so I couldn't bisect. Grepping `git log` by topic found nothing; `-G 'Seen|SharedMut'` over the checker sources found 6b074f347 (#2208). That took about 6 turns.
2. **Looked up:** where NK1245 is raised (`check_arith.nika` `a_value_of_no_known_type`) and how open numbers are tracked (`check_numbers4.nika`, `check_crossings.nika`). I only needed these to size the open-number neighbour defect. A duplicate check against closed issues (#2208) would have saved the hunt.
3. **Checks run:** the issue's probes (needed), shape variants (useful: they found two neighbour defects), every binary in `target/bins` (wasted, since all were newer than the fix), and a settling probe for the second Found (useful). No build and no test run, because nothing changed.
4. **One change:** the driver could list the closed issues whose title or Found shares the issue's probe, or note "possible duplicate of #N". Failing that, builder-facts could say: find a fixing commit with `git log -G '<type or function in the probe>' -- crates/nikaia-std/src/compiler`, not by subject words.
5. **What the issue lacked:**
   - rules-gap: no rule asks the driver to check a Found against issues filed or fixed since; #2208 was the same defect, fixed first.
   - My report's `Issue: broke I13` may be the wrong rule number. I didn't recheck `docs/issues.md`, so rules-gap may be the right kind.
   - knowledge: Probes | an issue's probe with a written type (`SharedMut[Vec[i64]]`) can pass while the same program with plain number literals fails for a different cause.
6. **Traps:**
   - `Fact: Core | target/bins holds only the last few HEAD binaries (about 3 hours), so a fix older than that is found with git log -G on the probe's type or function name, not by bisecting binaries.`
   - `Fact: Probes | std generic constructors (SharedMut, Shared) of number literals with no type written keep an unknown type argument (SharedMut[Vec[?]]); write the type on the let in a probe unless that is what you test.`
7. **Work area:**
   - `Fact: none`
