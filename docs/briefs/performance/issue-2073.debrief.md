1. **Most turns:** the fails-before run. Swapping in the whole pre-fix `text.rs` broke the build (NK1343, because later methods were missing), so I had to splice back only the old `push` body. Then the test failed from the `git archive` copy because `git rev-parse` returned an empty repo path. Nested string escaping in the test program cost two more tries.
2. **Looked up:** how `game.nika` builds a package bench (its manifest, `--cpu`, the path dependency), and how to run one test program (`--filter`, where the facts line was in the lookup file, not Core). The brief could have named the earlier #1864 fix and its test `text_push_is_inlined_into_a_loop`, which I could have used as the template.
3. **Checks:** compiler build (needed, the binary was stale), the json build with `nm` on HEAD and on the old `push`, the test with `--bless` and `--both-settings`, the fails-before test run, and pre-push. Wasted: the build against the whole old `text.rs`, the test run from the archive copy, and two `nikaia run` attempts of the test outside `nikaia test`.
4. **One change:** when a performance Found names a function, the driver could attach `git log -- <file>` since the Found's date to the issue. That shows "fixed the same day" in turn one.
5. **What the issue lacked:**
   - `broke I5`: no probe a run could repeat (no command, settings or input for json-large, only figures) and no expected output.
   - `broke I7`: the cause was marked unknown, though the same-day fix for #1864 had already traced it.
   - `knowledge: Probes` | A runtime-crate change (`crates/unsafe/*`) can be tested before and after without rebuilding the compiler, by pointing `NIKAIA_SYSROOT` at a copy that changes only that function.
6. **Facts for the next builder:**
   - `Fact: Probes` | A `tests/compiler` program that calls `git rev-parse --show-toplevel` gets an empty repo path when its project is a `git archive` copy; run the fails-before from the checkout with only `NIKAIA_SYSROOT` pointing at the copy.
   - `Fact: Probes` | For a fails-before of a runtime-crate fix, put back only the changed function's old body; the whole old file lacks methods added since and fails as NK1343.
