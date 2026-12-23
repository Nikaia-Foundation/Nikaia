**(1) Most time:** nothing stood out; the run was short (about $0.20). The longest steps were the single test and `pre-push.nika`.

**(2) Lookups:** NK1111's meaning (the spec row's output was 78 KB for one code) and how other tests write a child program with braces.

**(3) Checks:** the filtered test, `warnings.nika` on the file, `pre-push.nika` and the commit dry run were all needed. My first `warnings.nika` run was wasted: with no path and nothing staged it counted 0 files and said green. `fmt --check` printed nothing.

**(4) Change:** have `qa-input.txt` name the commit that added each new warning, with the warning's line quoted.

**(5) Issue:** complete

**(6)**
Fact: Core | `nikaia run scripts/warnings.nika` with no path on an unstaged change can report "green: 0 in 0 files counted", so pass the changed file (`-- PATH`).
Fact: Core | A child program held in a plain string with `{…}` holes draws NK1111, which turns the warnings census red; write it as `f"…"` with every brace doubled.

**(7)** Fact: none
