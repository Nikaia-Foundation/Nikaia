1. **Most turns**: about ten were spent working out which "per-function entry" #1982 meant. Its text was not in the prompt, and grepping `git log` for 1982 found nothing. In the end ADR-100 D7 (commit 7937d12a4) explained it, and showed that no pass has such an entry yet.
2. **Looked up**: ADR-403 D3 and its amendment; ADR-100 D7; that the compiler's test blocks already run under `nikaia test --std`; that `Ledger::blank()` and `FnContract::empty()` build test values; and that `--filter NAME` is how one std test is chosen.
3. **Checks**: the Found's probe (useful: still NK1337), the old binary's `lower-std`, the build, the new binary's `lower-std` with a digest compare, `test --std --filter locks`, clippy on `nikaia-std --features compiler`, `fmt --check` and pre-push. One wasted call: `test --std locks`, a positional argument, which clap refused.
4. **Change**: when a brief's issue says "Filed from the run of issue-N", inline issue N's title and *To build* items, or at least the ADR it rests on.
5. **What the issue lacked**:
   - `broke I5`: it never names #1982's pass or the per-function entry, so the test it asks for has nothing to compare.
   - `wrong I7`: "the compiler .nika is no package" is outdated; `compiler/nikaia.toml` exists, and the actual reason is ADR-403 D3.
   - `rules-gap`: no rule makes a decided issue say whether what its test needs (here ADR-100 D7's per-function entries) is already built.
6. **Traps**:
   - Fact: Core | `nikaia test --std` takes one test by `--filter NAME` (named `FILE::test_name`); a positional argument is refused.
   - Fact: Lowering and lower-std | A compiler `test` block builds its values with `Ledger::blank()` and `FnContract::empty()`; a literal passes straight to a `String` parameter, and a helper function in the same file avoids lists of literals, which lower as `Vec<&str>`.
7. **For the next builder here**:
   - Fact: Ledger and bounds proofs | No contract pass has ADR-100 D7's per-function entry yet (checked 2026-11-21 at 7c1fe6a4); `locks.nika`'s test block (commit 75eff6d4) is where the per-function vs whole-package comparison goes once one exists.
