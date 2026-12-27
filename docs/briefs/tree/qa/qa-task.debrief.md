**(1) Biggest cost**
- The input and log tails were huge: `qa-input.txt` is 38.8 KB, and one test-filter line alone filled thousands of tokens.
- Finding why the check failed took most of the run: a direct `check` (129 s, 2 MB of expected NK1313 refusals), a rerun of the script, a memory measurement, then `drive.log`.

**(2) Lookups the brief could have handed me**
- The red step's duration against earlier green ones (298 s; 576 s and 685 s).
- The failing package and the empty stderr.
- That the check runs in `target/check-tree`, with the binary in `target/bins/<sha>/`.

**(3) Checks**
- Useful: `unproved.nika -- --check --package crates/nikaia-compiler/src` at c89acd81 (green, 85 s) and the peak-memory run (3.2 GB, 74 s).
- Wasted: the direct `nikaia check --unproved-checks=error`, since those refusals are what the script counts.
- My `cd` into `check-tree` also switched the session's working directory to that worktree for a while.

**(4) One change**
- `unproved.nika` should print `Output.code` when a check fails without a refusal (-1 means a signal). The driver should also put each step's duration and exit code at the top of `qa-input.txt`.

**(5) Missing from the input**
- rules-gap: no exit code or signal for the failed check, so the memory-kill cause remains a suspicion, not a finding.

**(6) Traps**
- Fact: Core | `nikaia check FILE --unproved-checks=error` on the compiler's sources prints over a thousand NK1313 refusals that the ledger expects, so judge it only through `scripts/unproved.nika -- --check` (c89acd81, 2026-12-27).
- Fact: Core | "nikaia check failed:" with nothing after it means the check ended without output, so rerun that package alone before suspecting a commit (c89acd81, 2026-12-27).

**(7) Work area**
- Fact: Ledger and bounds proofs | `scripts/unproved.nika -- --check --package crates/nikaia-compiler/src` read index 871, overflow 908, division 3, pub-field 0 in 85 s run alone, and a direct check peaked at 3.2 GB RSS (c89acd81, 2026-12-27).
