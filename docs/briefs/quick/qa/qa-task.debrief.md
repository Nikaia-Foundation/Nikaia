**(1) Most time:** ruling the cache mechanism in or out. It took three cold-cache experiments of several minutes each, and the NK1343 never reproduced.

**(2) Lookups:** where the run-plain-bundle record is trusted (`comptime_bundle.nika`, `comptime_bundle_read_record`), and that the user cache holds one shared `rlib/<hash>` tree. I also learned late that `drive_watch.nika` already keeps `CARGO_HOME` and `RUSTUP_HOME`; a grep for `"HOME"` at the start would have shown it.

**(3) Checks:** `drive_cleanup` warm, cold and after the edit, plus pre-push and the dry-run. The cold-cache run passed and told me little, and my first fake-`HOME` probe used a wrong `comptime` form. I did not rerun the solver tests.

**(4) One change:** the QA input should give each failed test's start time and say whether the user cache was empty when the suite began.

**(5) The issue (QA brief and input):**
- `rules-gap`: no start time per failed test and no note of what else was building in the user cache.
- `knowledge: Core | A test that fakes HOME but keeps the real user cache must also keep CARGO_HOME and RUSTUP_HOME, as drive_watch.nika does.`

**(6)**
Fact: Core | A test that sets HOME for a `nikaia run` child and keeps the real XDG_CACHE_HOME also passes the real CARGO_HOME and RUSTUP_HOME, or Cargo rewrites the shared cache's dependency rlibs (commit 1fef4d80).
Fact: Core | A build-time constant is written `comptime A = sq(3)` at top level; `let a = comptime sq(3)` does not parse.

**(7)**
Fact: none
