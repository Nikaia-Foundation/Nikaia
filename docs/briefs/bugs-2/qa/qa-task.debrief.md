**(1) Most cost:** waiting on the cycles: the `unproved --check` of the compiler package (about 5 minutes a try), pre-push (over 10 minutes) and `ledgers --check`.

**(2) Lookups:** which of the flagged sites were new (`git blame` against the ledger's last commit), the guard style for list-of-lists, and why `length - step` stayed unproved.

**(3) Checks:** unproved check, clippy, fmt, the five test filters, pre-push and `ledgers --check`; all passed and none was clearly wasted. The first cycle's full unproved check could have been avoided for `step` by probing it first.

**(4) One change:** have the driver list, under an unproved-checks red, only the sites whose lines are newer than the ledger's last commit, as `file:line` with each reason.

**(5) Issue:** complete (a QA run, with no issue).

**(6)**
Fact: Ledger and bounds proofs | A `let x = match …` value is unread by the walk (#1053), so a guard on it proves nothing; `let x: i64 = match …` proved in my probe.
Fact: Ledger and bounds proofs | `grid[a][b]` stays unproved under any guard (#385); hand `grid[a]` to a helper taking `mut row: Vec[T]` and guard `b` there.
Fact: Ledger and bounds proofs | A small single-file probe with `nikaia check p.nika --unproved-checks=error` answers in under a second, against about 5 minutes for the compiler package.

**(7)**
Fact: Ledger and bounds proofs | Red `compiler/src: grew`: list the sites with `nikaia check crates/nikaia-compiler/src/assets.nika --unproved-checks=error` (4 min 30 s, 2026-12-22, 1a77fa00c) and `git blame` them against the last commit of `nikaia.unproved`.
Fact: Ledger and bounds proofs | The ratchet is checked with `nikaia run scripts/unproved.nika -- --check` and lowered with `--refresh`; after 4624297c1 (2026-12-22) the compiler stands at index 998, overflow 1006, division 3.
