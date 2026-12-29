Result: done
Tests: `cargo test --profile fast -p nikaia --test it -- specification:: contracts::` gave 63 passed, 0 failed; `nikaia test --both-settings --project tests/compiler` with filters bigint, admission, strategy, supervis, bound and method_of all passed; the full `it` suite was not rerun
Gate: green
Deviation: after committing, I rewrote the messages of my two unpushed commits with `git commit-tree` and `git update-ref` to add the attribution lines; the trees are unchanged
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: #6223, the shipped `std.contracts` had not been updated for trait `mut self`: `task::Admission::decide` and `supervisor::Restart::decide` still said `ref self`, fixed in 467e1b90d7
Friction: `contracts::the_shipped_std_ledger_agrees_with_its_nikaia_sources` stops at the first mismatching entry, so finding all of them took repeated test runs
Pushed: local 035c899c2916b6defe2ee9e7e2b0b778138b9ca1
Commit: The specification's recorded verdicts take its two new blocks (#6262)
Files: crates/nikaia-std/std.contracts tests/specification/COMPILES.txt tests/specification/EXPECTED.txt

> The three failing tests now pass. I ran the `contracts::` and `specification::` tests (63 passed, 0 failed) and the `tests/compiler` programs matching `bigint`, `admission`, `strategy`, `supervis`, `bound` and `method_of` (all passed). I didn't rerun the full `it` suite; the driver's checks will.
> 
> There were two causes, each with its own local commit (not pushed):
> 
> - **`std.contracts` was out of date** (`467e1b90d7`):
>   - `task::Admission::decide` and `supervisor::Restart::decide` change their receiver, but the ledger still said `ref self`.
>   - `BigInt::add_own`, `sub_own`, `neg_own` and `abs_own` take `self`, and now say `keeps = ["self"]`.
>   - The changes to how these are inferred come from the fixes for trait `mut self` (#6223) and, going by its message, "a `keep self` call takes its receiver" (`d789f45327`). The test stops at the first mismatch, so it had only named one.
> - **The recorded specification results weren't regenerated** (`b3f96036f8`): the spec gained two examples, `enum Either[A, B]` and `trait Named`. This shifted the numbering in `EXPECTED.txt` and `COMPILES.txt`; apart from that, the only change is the two new entries, and both compile.
> 
> `commit.nika` left out the attribution lines, so I rewrote the messages of my two commits to add them; the files in them are unchanged.
