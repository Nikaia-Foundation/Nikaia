1. **Cost:** the two compiler defects the move uncovered (now `6b77a2f7`): a field read through a loan, and a package checked without the ledgers beneath it. After that, probing which `String?` shapes are accepted, and the rebuild after the driver's mid-run merge. I kept no turn count, and the early part I know only from my summary.
2. **Looked up:** which tests lower `packages/http` as a single file (`it/text_tiers.rs`), where a dependency's ledger table is handed through (`crates/nikaia/src/{modules,text_tiers,sysroot,migrate}.rs`), and what ADR-286 D21 says about transitive packages.
3. **Checks:** `lower-std` cycle and fixpoint, clippy, fmt, both packages' tests, the `tests/compiler` filters, about a dozen `it` modules and pre-push. Partly wasted: the cycle before the merge, and the first `text_tiers` run, whose two failures a grep for `packages/http` would have predicted. The last pre-push outran the 120 s foreground limit because I set no timeout.
4. **One change:** have the brief order a probe first: a package using a package using a package, with accessors returning views. Both compiler defects would have shown before the move.
5. **Issue lacked:**
   - `rules-gap`: the tests outside `std` that use `std::http1` or lower `packages/http` alone.
   - `rules-gap`: `std.contracts` promises (`ensures` ranges, untrusted provenance) that a package cannot state, so one test had to go and one had to change.
   - `knowledge: Core | A package's checked ledger cannot state an ensures range on a field-returning method, which std.contracts states by hand.`
6. **Traps:**
   - Fact: Core | Build a package both alone and as a dependency of a dependency, since the two can answer differently (NK1104 alone, ICE NK1343 beneath another).
   - Fact: Core | Run pre-push with `timeout: 600000`, since with many staged files it can pass the 120 s default.
   - Fact: Core | Deleting a test program means deleting its `.stdout`, `.stderr` and `.bounds` too, since an orphan `.stdout` fails the run.
7. **Next builder (new topic, HTTP packages):**
   - Fact: HTTP packages | Key files are `packages/http1/src/main.nika` (framing), `packages/http/src/main.nika` (server) and `examples/hello-http` (consumer).
   - Fact: HTTP packages | Check with `nikaia test --both-settings --project packages/http1` and the same for `packages/http`: 4 and 1 passed (2026-12-24, tree of `b19ebeb6`).
   - Fact: HTTP packages | Untrusted provenance comes from `http::Request`'s accessors, not from `http1`; the `packages/http` ledger holds 7 such entries (2026-12-24, tree of `b19ebeb6`).
