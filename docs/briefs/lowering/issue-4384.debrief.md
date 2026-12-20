1. **What cost the most:** waiting on builds. There were three builds and two cold `lower-std` runs. One extra build was only for the diagnostic that named which part of `beside` differs. I also lost a few turns finding that the issue's "parse lap" figure does not hold the tested-file block. That block sits in the `ledger` lap.
2. **What I looked up:** whether `BTreeMap` has an `entry` method in Nikaia. The lookup facts still say "no `BTreeMap::entry`" (gap #950), but `check_attributes.nika` uses `entry(..).and_modify(fn(n) { n += 1 }).or_insert(1)`. I also had to find which lap of `NIKAIA_LOWER_TIMES` holds the block.
3. **Checks:**
   - Useful: the temporary equality check of the two `beside` values (it decided item 1), the cold `lower-std` byte check through `git status`, the tier test filters, `test --std` with `--list` compared against the old binary, `lib sysroot::`, clippy and pre-push.
   - Wasted: the `parse` lap figures. They never contained the cost.
4. **Change that would have saved the most:** builder.md could name a measurement recipe for this kind of issue: temporary `Instant` timers in `sysroot.rs`, removed before the commit. The `NIKAIA_LOWER_TIMES` laps are too coarse for it.
5. **What the issue lacked:**
   - `wrong I7`: item 1 assumed the pre-refine `beside` could equal the post-refine one. They differ in `lists` for every tested file. The hoist gets the same 20-to-1 cut.
   - `wrong I5`: *Done when* offers the `parse` lap as the timing. The block is timed in the `ledger` lap.
   - `knowledge: Lowering and lower-std | refine changes what tier_beside_lists sees`: refine turns a private `-> Vec[String]` result into a view list, so `beside_fields` before and after `refine_with` differ.
6. **Traps for the next builder:**
   - `Fact: Core | The builder-facts-lookup line "no BTreeMap::entry" (gap #950) is stale: m.entry(k).and_modify(fn(n) { n += 1 }).or_insert(1) lowers and runs (check_attributes.nika, text_tiers.nika).`
   - `Fact: Lowering and lower-std | A running lower-std reads the .nika files you edit during the run, so a "before" timing run lowers your half-done edit; finish the edit or measure on a copy first.`
7. **For the next builder in this area:**
   - `Fact: Measuring | lower_package_in_book's tested-file block (sysroot.rs) runs inside the "ledger" lap of NIKAIA_LOWER_TIMES, not "parse"; time it with temporary Instant timers.`
   - `Fact: Measuring | The compiler package's (286 files) cold-lower-std ledger lap was 64.1 s at 0fbfe0c92 and 58.2 s after 60d00ca2 (NIKAIA_LOWER_TIMES=1 with a fresh NIKAIA_LOWER_CACHE_SALT, 2026-12-20).`
   - `Fact: Measuring | One beside_fields call on the compiler package takes 143 ms with the linear tier_beside_calls (60d00ca2, 2026-12-20).`
