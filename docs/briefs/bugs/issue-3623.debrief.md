1. **What cost the most:** formatting. `fmt` (with both binaries) rewrote all of `check_core_call_on.nika` at HEAD. I had to restore the file, reapply my change and commit the format alone first, which took about 6 turns. Finding where an argument's type is known (`found`) took about 8 more turns of reading.
2. **What I looked up:** the open-number machinery: `open_numbers_in`, `number_asked` and `open_numbers_joined` in `check_numbers4.nika`, and the "method of an open number" branch in `check_core_call_on`. I also checked that the ledger writes `Self` as the integer's own name, e.g. `(self, i64) -> i64`. A pointer to that branch and to how binary operations ask (`check_core_ops.nika` ~843) would have saved the search.
3. **Checks:**
   - Useful:
     - the probe matrix on `$NIKAIA_OLD`
     - one build cycle plus a second build for the fixpoint
     - the new test in both settings
     - four `--filter` runs
     - pre-push with the expectations step
     - `cargo fmt --check`
   - Wasted: none, really. The `u8`/`u64` probes only fed the Found line.
4. **Change that would have saved the most:** builder.md should say to run `fmt` on a scratch copy of HEAD's file before editing. A whole-file diff then shows up before your change is mixed into it.
5. **What the issue lacked:**
   - `broke I7` (traced cause): it named no file or function. The cause was the `i64` stand-in in `check_core_call_on`'s open-number branch.
   - `rules-gap`: it didn't say whether other argument types (`u8`, `u64`) are in scope.
6. **Traps the next builder will meet:**
   - Fact: Core | Some `crates/nikaia-compiler/src/*.nika` files at HEAD are not in `fmt`'s style (`check_core_ops.nika` differs by 257 lines): run `fmt` on a scratch copy before editing, and commit a format-only change first.
   - Fact: Core | `scripts/commit.nika` refuses a report outside the repository (`Error: Outside`): write reports under `docs/briefs/`.
7. **For the next builder in this area:**
   - Fact: Checker numbers | A method on an open number is checked as `i64`'s in `check_core_call_on` ("A method of an open number is the method of an integer"); its argument types are first known in `check_core_call_on_described` (`found`), where `check_core_call_on_open_self_args` asks the receiver for them (819a6824, 2026-12-19).
   - Fact: Checker numbers | An open receiver given a `u8` argument is lowered as `sum.wrapping_add(i64::from(x))` (NK1343), and one given a `u64` is refused with NK1102: the type is fixed as `i64` before the argument's type is known (819a6824, 2026-12-19).
