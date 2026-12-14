1. **Most time:** the first package test run. Fixing the `mut n` parameter (NK1139 and the "part taken out" error) and rerunning took about 5 minutes per `nikaia test` of the whole yaml package. Building four bench binaries for callgrind cost another ~6 minutes.
2. **Looked up:** that the events bench now uses `Yaml::events` and not `documents` + `events`. I also had to find that #3196 had moved plain-scalar resolution into `tags_fit`, how `bench.nika` builds `load.off` (its toml and RUSTFLAGS), and the ADR-yaml-1 D5–D7 contracts of `documents` and `load`.
3. **Checks run:** the yaml package test (twice: once red, once green), `error_kinds` with `--bless`, the same test against HEAD's package (it failed there, as it should), `pre-push`, and callgrind on `load` and `events` for 4 inputs, before and after. Wasted: the events measurement. The code showed beforehand that that path was untouched, but the *Done when* asked for the figures.
4. **One change:** the driver could re-check an issue's *Today* against commits that landed after it was filed and name them in the brief (here #3196 and bc18107c7). The plan would have been clear in 2 turns, not 10.
5. **What the issue lacked:**
   - `wrong I7`: "the walk does nothing but visit" stopped being true when #3196 landed; the walk now resolves every plain scalar.
   - `wrong I5`: `events.off` no longer goes through `documents`, so "events fewer" could not move.
   - `knowledge: Core | an issue older than a later fix in its own package can have its measured path rerouted; check git log on the files of its Today first.`
6. **Traps the next builder will meet:**
   - Fact: Core | When `target/fast/nikaia` predates HEAD, package builds and tests run on `$NIKAIA_OLD` with no rebuild needed for a package-only change.
   - Fact: Measuring | A "before" figure for a package change is built by pointing a scratch project's `[dependencies]` path at `git archive HEAD packages/X`; std stays the same.
   - Fact: Core | A package `fn` that needs to change a by-value parameter writes `let mut n = n`, since a `mut` parameter makes callers' `for` bindings need `mut` (NK1139).
7. **For the next builder in the yaml bench area:**
   - Fact: Measuring | The yaml bench's `load.off` is built from a scratch project with `benches/yaml/load/load.nika` as `src/main.nika`, the toml of `bench.nika`'s `nikaia_toml` and `RUSTFLAGS='-C overflow-checks=off' nikaia build`, about 1 minute; callgrind it on `target/yaml-bench/inputs/large.yaml`.
   - Fact: Measuring | load large 3,809.2 M, deep 85.82 M, scalars 95.84 M, small 0.745 M; events large 2,225.66 M (2026-12-12, ec779962f, checks off, opt 3 + LTO).
   - Fact: Measuring | `load` still walks every node twice: `nodes_in(d.root)` for the alias limit, then `Loader::resolved`; folding the count into the second walk is the next walk to remove (ec779962f).
