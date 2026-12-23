# The programs the perf gate checks

`benches/perf.baseline`'s `check.*` rows count what `nikaia check --bounds`
costs on these files (`scripts/perfgate.nika`). They are **fixed**: input to a
measurement, not programs anyone runs. A living file as input measures its own
growth, not the compiler's (owner, 2026-12-23): `check.drive` counted
`scripts/drive.nika`, which grew from 282 to 401 KB in a month, and was red in
62 of the 129 red CI runs on `develop` from 12-14 to 12-22. `check.game` was
taken out for the same reason on 2026-12-13.

| File | Row | What it stands for | Taken from |
|---|---|---|---|
| `drive.nika` | `check.drive` | size: one file of 390 KB, where a cost that grows faster than the file shows | `scripts/drive.nika` at 3fb16d010, the commit its ARM count was measured on |
| `gate.nika` | `check.gate` | a script: processes, files, arguments | `scripts/gate.nika` at 896775832e |
| `json.nika` | `check.json` | an application: its types, matches and a grammar | `examples/json/src/main.nika` at 896775832e |
| `text.nika` | `check.text` | text: splits, searches, views | `tools/spec-coverage.nika` at 896775832e |
| `loops.nika` | `check.loops` | the bounds prover: loops over lists and indexes | `tools/strategy-search.nika` at 896775832e |
| `forms.nika` | `check.forms` | the forms the others do not use: generic traits, recursive enums, list patterns, a grammar, channels, parallel walks | written for this |

`check.chain` reads `benches/sum-chain.nika`, which is as fixed.

## Rules

* A file here changes only where the language no longer accepts it, in a
  commit of its own that says so and re-records its rows; never to follow the
  file it was taken from.
* `drive.nika` is replaced by a newer copy on purpose, every few months, as a
  new row beside the old one, so the old count is not raised.
* `scripts/warnings.nika` does not count this directory: the files keep the
  warnings they had when they were taken, and the files they were taken from
  are counted.
