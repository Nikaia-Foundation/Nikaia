1. **Cost:** waiting on about seven `lower-std` runs of 3 to 4 minutes each. A new binary lowers all files again, and one run only reported two `NK2605`. The performance count also ran three times, because I first misread its output.
2. **Looked up:** how `lower_package_in_book` lowers a file with `test` blocks from a second parse; which stores in the user cache a run touches; why each file has two `ledger` walks; how `perfgate.nika --running` picks its binary.
3. **Checks:** build, `lower-std` to its fixpoint, clippy, `lower_std_walk` with its fails-before run, 12 programs under both settings, 81 `it` tests, pre-push (1093 expectations), and the whole document parsed. Wasted: a `lower-std` on a binary older than HEAD, direct callgrind counts skewed by the user cache, and a pre-push that was red because my flag stood in `bounds.rs`. The performance rows were not counted again after I moved that flag.
4. **One change:** `builder.md` should give the before/after perf command with its full output, and say which line belongs to the running binary.
5. **Issue:**
   - `wrong I7`: the command line has no `--terminates` switch.
   - `wrong I7`: `nikaia check` does not visit `test` bodies, so their nodes have no counterpart to compare.
   - `knowledge: Core | The ledger pass checks every unit a second time where the package has a catch and its error sets are named, so a file has two ledger walks.`
6. **Traps:**
   - `Fact: Scripts | perfgate.nika --running recounts a row near its limit with a release build of the working tree, so an old binary's own figure is only on the line "counted again with the release build".`
   - `Fact: Ledger and bounds proofs | Any change to crates/nikaia/src/bounds.rs turns pre-push's walk-version red, so code that changes no proof belongs in another file.`
   - `Fact: Checker and views | A view of text taken out of a String? and given to a name declared outside the block is NK1343 (2026-12-24, 692967589f).`
7. **Next builder:**
   - `Fact: Check walk | lower-std --walk is walk_std in sysroot.rs, and CheckWalks::written in check_steps.nika prints the files.`
   - `Fact: Check walk | lower-std --walk gives 501,053,976 bytes, 297 files and 2,022,758 steps in 137 to 258 s, peak 3,515 to 3,683 MiB against 3,015 MiB without it (2026-12-24, tree of 692967589f before its last small edits, fast build, 4 cores).`
   - `Fact: Check walk | perfgate.nika --running --only check.gate,check.chain gave check.gate 1122521513 and check.chain 481853443 (2026-12-24, same tree, fast build, callgrind).`
