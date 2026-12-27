1. **What cost the most:** almost nothing. The probe gave NK1250 on its first run, so the defect was already gone. Most of the time went to checking whether a `Map(K, V)` arm can be written yet, so the test could run instead of only pinning a refusal.
2. **What I looked up that the brief could have handed me:** that the map kind and its arm already exist (#2599, `tests/compiler/tests/grammar_kind_map.nika`). The issue says "once the map's kind is built", but it already was.
3. **Checks:** the issue's probe, plus two variants (`Vec[String]` and a plain `collections::HashMap`). Then the new test with `--bless`, a second plain run, `pre-push`, and the commit dry run. The second test run and the `Vec` variant were not needed. A `git log --grep` for the fixing commit found nothing and was wasted.
4. **One change that would save the most:** before planning, the driver should run the issue's probe on HEAD and put the output in the brief. A probe that already passes then shows up at turn 0.
5. **What the issue lacked:**
   - `wrong I7`: the actual result ("Didn't expect `]`") no longer happens on `develop` `fc47029d3`. The probe parses and reaches NK1250.
   - `rules-gap`: no rule asks an issue to record that a dependency it names conditionally ("once the map's kind is built") has since closed. Here that was #2599.
6. **Traps:**
   - `Fact: Core | An issue's probe may already pass on HEAD; run it before anything else, and if it does, the commit is just the test with Fixes, and there is no fails-before run.`
   - `Fact: Tests and the gate | A grammar test for the map kind can reuse the Map(K, V) arm from tests/compiler/tests/grammar_kind_map.nika (it builds the map with collections::HashMap() and inserts with .clone()).`
7. **Work area:** `Fact: none`. I worked in no topic section.
