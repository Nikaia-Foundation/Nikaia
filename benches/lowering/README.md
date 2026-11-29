# Lowering

What it costs the compiler to lower a package (#727).

`benches/lowering/` is a project (`nikaia.toml`, #2871): `src/main.nika` is a
copy of `packages/yaml/src/main.nika`, the yaml package, 21 454 tokens
(`nikaia run scripts/tokens.nika -- benches/lowering/src/main.nika`). It is
the largest real Nikaia program in the repository that checks clean on its own
and quickly: `packages/logic` is larger (130 184 tokens) but its ledger alone
costs hundreds of G instructions, too slow for a bench CI runs; the compiler's
`tools/*.nika` check only as the toolchain package. The copy needs no Rust
dependency: `packages/yaml`'s serde side lives in its `rust/`, not in
`main.nika`. The project's lock and ledgers (`nikaia.proofs` among them) are
committed and checked by `scripts/ledgers.nika`, so a check or a lower of it
reads its proofs book instead of proving again.

To refresh the copy after `packages/yaml` changed:

```
cp packages/yaml/src/main.nika benches/lowering/src/main.nika
nikaia build --project benches/lowering
```

and commit `src/main.nika` with the ledgers the build wrote, and a new figure
below.

`lower.sh` builds `target/release/nikaia` (`PROFILE=fast`: `target/fast/nikaia`), then

* **(a)** lowers the tools package cold (`nikaia lower-std` with an empty
  `NIKAIA_CACHE_DIR`), prints the phases `NIKAIA_LOWER_TIMES` reports and
  checks that `crates/nikaia-std/src/compiler/lowered/*.rs` comes out byte for
  byte as committed (`git diff --exit-code`): a change that moves the output
  is not a speed-up. The phases are a clock and only say *where* the time
  goes; they are not quoted as a result.
* **(b)** counts the instructions (callgrind's `Ir`) of a cold
  `nikaia lower --no-cache` of `benches/lowering/src/main.nika`, as a file of
  this project, with its committed book. This count is the result.

```
benches/lowering/lower.sh          both
benches/lowering/lower.sh std      only (a)
benches/lowering/lower.sh count    only (b)
```

| Lowered | Instructions (Ir) |
| :--- | ---: |
| `src/main.nika` (yaml, 21 454 tokens), cold, with the book; 2026-11-29, `PROFILE=fast`, on f96af94ae | 6 510 965 831 |

`nikaia check src/main.nika` on the same binary, a copy without `target/`:
8 308 305 557 Ir without `nikaia.proofs`, 6 514 120 427 with it: the
prover's search (`lg_search`) is gone from the second; the bounds walk that
asks the book stays.

The former figure, 3 097 302 032 Ir for `source.nika` (the deleted rs2nika
converter), is retired: that file no longer checked (about 1 000 errors), so
it could have no book, and nothing compares the two corpora.
