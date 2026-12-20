1. **Cost:** reading `qa-input.txt` and finding the cause of the wasm failure. The log tail was mostly NK1343 noise. The real cause was a unix-only crate, `sockets`, that `net_raw` uses in every build. Two of the six failures were timeouts that I only noted and did not re-run.
2. **Look-ups the brief could have handed me:**
   - That `crates/unsafe/sockets` is `cfg(unix)` only.
   - What ADR-net-syscalls-v1 D7 says about targets without the call list.
   - Which commit (c7d898cea) added the `opened-*` rules.
   - That `nikaia test --bless` has to run from `tests/compiler`.
3. **Checks:** I ran the wasm test, the a_types_found_rules test, `cargo build --target wasm32` for `sockets`, `cargo fmt --all` and the commit dry-runs. Nothing was wasted. I skipped clippy, `pre-push` and the timed-out tests. That is a gap, not savings.
4. **One change:** have the driver sort the failures in `qa-input.txt` before QA starts. Each would be marked as real output, a timeout, or environment-dependent (disk, CPU level), with the suspect commit for each real failure. That would have spared me the timeout lines and the long NK1343 tail.
5. **Issue lacked:** `complete`. The QA brief is a template, so I1–I13 do not apply. This is a `rules-gap`: nothing says the driver should re-run timed-out tests alone to tell load from a defect.
6. **Traps:**
   - Fact: Core | `crates/unsafe/sockets` is `cfg(unix)` only; the runtime's Nikaia names `net::raw` in every build, so wasm needs a backend, and I gave it one that returns `Unsupported`.
   - Fact: Core | `nikaia test --bless` needs `tests/compiler` as the working directory; `--project tests/compiler` does not bless.
   - Fact: Core | "timed out after 300 s" in the suite log is not a wrong output. Re-run that test alone before judging it.
7. **Topic section:** I did not work in one. Fact: none.
