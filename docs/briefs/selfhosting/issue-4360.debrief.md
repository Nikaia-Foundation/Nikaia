1. **What cost the most:** `nikaia fix --only NK1350`. It re-checks each file's import cone, about 5 minutes and 3 GB per compiler file. Four runs in parallel ran out of memory and lost 43 files. The other costs were the 8-minute `lower-std --findings` census, run twice, and the per-file census of the other trees, which never finished.
2. **What I looked up:**
   - NK1261 carries no edit: `Finding` has no `edit` field and `finding_of` sets it to null.
   - The `[allow]` keys of adr-raw-sinks-1 D15/D17, and where the compiler's manifest lives.
   - That `lower-std --findings` gives the census and that its LINE is the function's first line.
   - How copy enums are lowered (`&T` parameters).
3. **Checks:**
   - Useful: lower-std, build, fixpoint, the raw_sink/clone/ref program tests, `cargo test --lib`, clippy, the census after the change.
   - Wasted: `fix --only NK1261` (nothing to apply), the per-file census (unfinished), `fmt --check` (the same output at HEAD), the p3 chain probe (did not reproduce).
4. **Change to the brief:** for a warning-sweep issue, say which codes carry a `fix` edit and the measured cost per file, and run `fix` one file list at a time.
5. **What the issue lacked:**
   - `wrong I7`: *To build* 2 says `nikaia fix` removes NK1261, but NK1261 carries no edit.
   - `rules-gap`: no time or memory figure for `fix` on a tree, which would have shown up front that a tree-wide run takes hours.
   - `knowledge: Core | lower-std --findings is the census of the compiler package, about 8 minutes, one line per finding at the enclosing function's first line.`
6. **Traps:**
   - `Fact: Core | nikaia fix checks each file's whole import cone again, about 3 GB and up to 5 min per compiler file, so never run more than one at a time.`
   - `Fact: Lowering | NK1350 on the .clone() of a copy-type enum parameter used as an if/match arm is wrong: the parameter is lowered &T, and without the clone rustc refuses (NK1343).`
   - `Fact: Lowering | NK1261 warnings along one call chain are not independent: dropping ref on a function and its callee together can turn the parameter into a take (NK2105 at the callers).`
7. **For the next builder in this area:**
   - `Fact: Warnings sweep (#4360) | the compiler census (lower-std --findings) at adc41111, 2026-12-20, is 871: NK1308 429, NK1350 301, NK1261 101, NK1216 18, NK1111 15, NK1385 4, NK1217 3.`
   - `Fact: Warnings sweep (#4360) | NK1350 is still to run on the 43 files from check_types.nika to view_changes.nika (list /tmp/s4360/rest.03, gone after the run).`
   - `Fact: Warnings sweep (#4360) | per-file census of the other trees, 2026-12-20 at 23f6fc696, incomplete: tests 4140, scripts 76, tools 8, packages at least 1520; std runtime, benches and crates/nikaia/src not reached.`
