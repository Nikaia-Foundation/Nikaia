1. Nothing cost much: about 6 tool calls. The largest waste was mine: I read the ADR, the spec and seven compiler sources in the same call as the first probe, before I knew whether the issue was blocked. `builder.md` says to probe and check dependencies first.
2. I had to look up where #4654's fix lives. The prompt said only `#4654: open`; `git log --all --grep` and `git branch -a --contains` found it on `origin/queue/http`.
3. Checks: the Found's probe on `$NIKAIA_OLD` (NK1135) and `git merge-base --is-ancestor` for both commits against HEAD and `origin/develop`; these settled it. Wasted: my first three `probe.nika` calls, refused for absolute `/tmp` paths, and probe `b`, where I wrote `_` instead of `else`. No build, `lower-std` or test suite ran.
4. Best change: before starting a run, the driver checks whether the origin issue's commits (`Part of #N`, `Fixes #N`) are on the lane's HEAD. If they are not, it holds the issue or sends it to the lane that has them. The state list could also print `#4654: open, fix on queue/http, not on HEAD`.
5. What the issue lacked:
   - `rules-gap`: no `Needs #4654` line, though the form it extends exists only in that issue's unlanded commits.
   - `rules-gap`: the Found does not name the commit or branch its probe ran on, so its NK1245 could not be reproduced here (NK1135 instead).
6. Traps:
   - Fact: Probes | `scripts/probe.nika -- --file` takes only a relative path below the working directory, so copy a scratchpad probe under `target/` first.
   - Fact: Core | For an issue filed from another run's `Found:`, run `git log --all --grep='#ORIGIN'` and `git branch -a --contains SHA` first, since the feature it extends may exist only on another lane's queue.
7. For the next builder in this area:
   - Fact: Function reflection | `[F: Fn]`, `F::params` and `F::result` come from 4f3e77f8a7 and b28ebe1750, which on 2026-12-24 were only on `origin/queue/http` and its drive-backup, not on `develop` (db97a4f627).
   - Fact: Function reflection | For `F::result::fields`, start at `check_core_expr_shape_element` (`check_core_expr.nika`), `unrolls_here` (`emit_misc.nika`) and #4654's `check_reflect_fn`; these are suspected from reading, not traced.
