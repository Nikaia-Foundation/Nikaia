1. **What cost the most:** the defect turned out to be three defects in a row, each needing its own build cycle. The checker's NK1245 was fixed in `aliases_of`. Then `p::exit` became a silent no-op: the throws set had no alias, and `call_can_fail` gave no `?`. Then `c::BTreeMap()` failed in rustc. The time went into finding, one at a time, every site that resolves a call by the name as written.
2. **What I looked up:** ADR-286 D12 (an alias is resolved away) and ADR-140 D5 (a std module is a prefix like a package). I also had to find where aliases are made (`parsed_tree.nika` `aliases_of`) and where they are used (`unaliased_in` in `text_tiers.nika`, `world.aliases`). The brief could have named all of these.
3. **Checks:**
   - Useful: two lower-std/build cycles, probes a/b/c/d/g, the new test on the new and the old binary, the two other `use … as` tests, and pre-push.
   - Wasted: one probe loop piped into `tail`, so `$?` showed tail's exit code and I had to rerun it. One report heredoc without quotes, so the shell ate the backticks in `Changelog:`.
   - An alias test I didn't think to run (`a_package_tests_its_own_rust`) needed its expected output updated. Finding it took a grep for `use … as`.
4. **One change to builder.md:** "A name-resolution fix: grep every `unaliased_in` / written-name lookup site, and check its exit code and `?` with a throwing call, not only that it type-checks."
5. **What the issue lacked:**
   - `broke I7`: no cause was named or marked; it was `aliases_of` keeping only one-segment paths.
   - `rules-gap`: no rule asks a resolution bug to list the analysis passes (throws, emit `?`) that also read the name.
   - `knowledge: Lowering | after a fix that makes checking pass, run the probe for its exit code too, since a missing ? only shows as an "Unused Result" warning`.
6. **Traps for the next builder:**
   - Fact: Core | Never pipe a probe through `tail` when its exit code matters: `$?` is then tail's, not the program's.
   - Fact: Core | Write the report with a quoted heredoc (`<<'EOF'`), or the shell runs the backticked code in `Changelog:` and drops it.
   - Fact: Lowering | `call_can_fail` (emit_calls.nika) takes `world.aliases` now: a new call-name check unaliases before it looks anything up in a ledger.
7. Fact: none
