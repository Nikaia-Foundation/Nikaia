**(1) Cost:** Nearly the whole run was short. The most time went on rerunning the unproved check (92 s). The most context went on two dumps of `check.log`, whose one line naming several hundred tests printed in full.

**(2) Lookups:** That `unproved_walk` prints only stderr when a check dies (`scripts/unproved.nika`), and that the OOM evidence is in `dmesg` and `/proc/vmstat` `oom_kill`. The brief could have said that an empty reason means a killed process.

**(3) Checks:** `cargo build` (a 0.07 s no-op) and the unproved check of `crates/nikaia-compiler/src`, which was needed. Nothing was wasted, and no tests or pre-push ran because nothing changed.

**(4) One change:** `qa-task.md` should say: "A red step with no refusal text: check `dmesg` for an OOM kill, then rerun that step alone."

**(5) Issue/brief gaps:**
- The input cut off before any reason for the failure, and there was none to show (exit status or signal). `rules-gap`
- `knowledge: Core | A step that fails with an empty reason during the driver's parallel short checks may be a memory-cgroup OOM kill; dmesg names the killed process.`

**(6) Traps:**
- `Fact: Core | unproved.nika prints "nikaia check failed:" with nothing after it when its check process is killed (OOM at about 3 GB RSS, 2026-12-27, merge check of 87a9b6c3); rerun it alone with --package before looking for a code cause.`
- `Fact: Core | check.log holds a single line listing every selected test name, so filter it with cut -c1-300.`

**(7) Work area:**
- `Fact: CI and caches | nikaia run scripts/unproved.nika -- --check --package crates/nikaia-compiler/src took 92 s run alone and gave index 871, overflow 909, division 3, pub-field 0 (2026-12-27, c106d497).`
