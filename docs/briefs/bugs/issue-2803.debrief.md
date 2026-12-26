1. **Most cost:** not much. The longest stretch was tracing from `started_paused` to `BoxedTask` and `Carried`, which needed a second lowering at `--user-parallelism yes`. Also a name clash: `error::Site` already existed, which cost one extra `cargo check`.
2. **Looked up:** that `nikaia lower --user-parallelism yes` shows the lowering of the `yes` setting. Also that ADR-async-5 is archived and ADR-async-v7 D23 replaced it. A brief could have given both.
3. **Checks:** the probe test at both settings, before and after the fix; ten error-site tests; build, fmt, clippy and pre-push. Wasted: `cargo test -p nikaia-std --lib error::` and `task::` ran 0 tests (that module has no unit tests), and the first pre-push run, which failed only on the archived citation.
4. **Change that would have saved the most:** have the driver map archived ADR names in a `Found:` to their live replacement before filing (as `docs/history/adr/README.md` does), so issues and the tests built from them cite live ADRs.
5. **Issue:**
   - `wrong I7`: it suspected `FailingTask`/`started_paused`; at `yes` the task lowers to `BoxedTask`, and `Carried::from_box` drops the crossings.
   - `rules-gap`: the issue cited the archived ADR-async-5.
   - `knowledge: Probes | nikaia lower --user-parallelism yes F.nika shows the lowering of the yes setting, which can differ (BoxedTask vs FailingTask).`
6. Traps for the next builder:
   - `Fact: Probes | A tests/compiler program with no .stdout passes --both-settings when the two settings agree; bless it to pin the output.`
   - `Fact: Core | A test run (nikaia test --filter) rewrites tests/compiler/nikaia.proofs; leave that change out of your Files:.`
   - `Fact: Core | A std runtime change (crates/nikaia-std/src/*.rs) reaches nikaia test from $NIKAIA_OLD without a rebuild, so the fails-before run is putting HEAD's copies of the files back, with no build.`
7. Work area (std task runtime and error sites):
   - `Fact: Lowering and lower-std | At user-parallelism yes a detached task in the opaque channel is task::BoxedTask, whose error crosses threads as Carried (task.rs), carrying origin, trace and crossings through error::raised_site/raised_at (since ce6f84fb, 2026-12-01); errors that joined it (secondary, others) are not Send and are dropped.`
