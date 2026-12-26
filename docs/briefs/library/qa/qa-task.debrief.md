**(1) Cost:** reading `qa-input.txt` and `suite.log`, where two huge `rustc` command lines buried the one fact, `signal: 9`. The most time was the 4m55 clippy rerun with `-j 1`.

**(2) Looked up:** the memory cgroup limit (`memory.limit_in_bytes`, cgroup v1), the `dmesg` OOM table, and which steps `drive.nika` runs beside clippy.

**(3) Checks:** clippy with `-j 1` showed the tree is lint-clean. The second run of the driver's exact command took 0.3 s and showed that its rerun can reuse the artifacts. No check was wasted.

**(4) One change:** have the driver mark a red step ended by SIGKILL as "out of memory", with the `dmesg` lines, instead of pasting the full `rustc` command.

**(5) Missing from the brief:**
- `rules-gap`: the QA template does not say what to report when a red step is environmental and there is nothing to commit (`Gate:`, `Result:`, the final line's sha).
- `knowledge: Core | A check that ends in "signal: 9, SIGKILL" is the memory cgroup's OOM killer, confirmed in dmesg, not a lint.`

**(6) Traps:**
Fact: Core | The short checks' clippy runs beside the unproved, perf and ledger steps, and two 4.4 GB clippy-drivers can exceed the 13.4 GiB memory cgroup, so rerun it with `-j 1` before looking for a code cause.

**(7) Work area:**
Fact: CI and caches | On 2026-12-26 at d7fad38c9d, the driver's short-check clippy was OOM-killed after 1898 s (two clippy-drivers at about 4.4 GB each, `nikaia` at 3.3 GB, limit 14338224128 bytes); alone with `-j 1` it passed in 4m55 (`scripts/drive.nika:2658`).
