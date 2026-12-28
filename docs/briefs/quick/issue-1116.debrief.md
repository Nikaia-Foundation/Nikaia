1. **Most cost:** two defects off the issue's own list (text inside a tuple element, text as a lookup key), which took two build cycles. Next came reapplying my hunks after `nikaia fmt` reformatted old code in three files, and one round of wider tests that never ran because of `--skip`.
2. **Looked up:** ADR-319 D2 and D9, how a path is made today (`let p: fs::Path = "a"`), that a refusal test needs an empty `.stderr` before `--bless`, and where a lookup key's form is decided and written.
3. **Checks:** old-binary probes, both new tests, name filters over `tests/compiler`, clippy, the `lower-std` fixpoint, and pre-push three times. Wasted: two filter rounds with `--skip` (the first printed nothing and I dropped the flag without looking why), and one pre-push that went red on a redundant `ref` (NK1261) in my test.
4. **One change:** remove `--skip nikaia_test::the_compiler_test_package` from builder.md, or build the flag; `nikaia test` refuses it, and a grep on the output hides that.
5. **Issue lacked:**
   - `broke I5`: the probe no longer checks (`fs::Path::from` is NK1245, `main` lacks `throws`); its state note admits only the first.
   - `rules-gap`: nothing asked whether a key can also be looked up, only inserted; one `contains("a")` in the probe would have shown the larger defect.
   - `knowledge: Core | A path is made from text by a typed place (let p: fs::Path = "a"); fs::Path::from is NK1245.`
6. **Traps:**
   - `Fact: Core | nikaia test has no --skip flag; it stops with "unexpected argument", which a grep for FAILED or "test result" hides.`
   - `Fact: Core | --bless records a refusal only once an empty NAME.stderr exists beside the test; without it the run just fails.`
   - `Fact: Core | Try nikaia fmt on a scratch copy of a compiler .nika first: check_core_method.nika came back with about 240 changed lines (2026-12-22).`
7. **Same area (new topic, Collections and keys):**
   - `Fact: Collections and keys | How a lookup key is written is a FactKeyForm in facts.map_keys, set in check_reads.nika (methods) and a_map_key in check_arm_leaves.nika (brackets), and written by emit_core_key in emit_core_leaves.nika.`
   - `Fact: Collections and keys | Whether an element, key or value fits a collection method is check_core_call_on_may_fit in check_core_call_on.nika; it lets any two numbers fit, inside a tuple too.`
   - `Fact: Collections and keys | Measure with nikaia test --project tests/compiler --filter for key, map_, set_, contains and lookup: 62, 148, 43, 11 and 15 passed at 422acdcb (2026-12-22).`
