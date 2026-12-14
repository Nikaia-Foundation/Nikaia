1. **Most time:** the ADR version step. The rename touched 120 files and needed a `lower-std` cycle, a k-nucleotide ledger rebuild and a second `pre-push` round, because `adr-rename` missed one link in the guide and two on the website. Second most: waiting for background builds. A stale source hash in `nikaia.derived` also cost one test round, because I recorded it before `cargo fmt` and a later edit.
2. **Looked up:** how #3714 made the v2 record (from its commit), ADR-decision-records-v2 D3, the hash scheme in `nikaia.derived` (plain sha256 of `lib.rs`), which std API reaches `validate` (`fs::map(...).text()`), and the existing D9 test `a_program_with_no_task_links_no_thread_start` that I modelled the new test on.
3. **Checks run:** the crate's tests, clippy and Miri; the `it shipped_ledger::` tests; the new test in both settings and against HEAD's std; `pre-push` twice; the spec drift diff. Wasted: the first `shipped_ledger` run (stale hash) and the first `pre-push` of the ADR commit (the guide link). The build against HEAD's std was not wasted: it gave the exact before/after symbol diff.
4. **One change:** in the brief or builder.md, a checklist for an ADR version step: the history row, the index row, `adr-rename`, a grep of `guide/` and `website/` for `.html` links, `lower-std`, and the example ledgers.
5. **What the issue lacked:**
   - `rules-gap`: the decision's *To build* did not say that a change to a std dependency's features makes every committed `nikaia.lock` that lists the crate stale.
   - `knowledge: Core | A change to an unsafe crate's src/lib.rs needs its nikaia.derived source hash re-recorded (sha256sum of the file after cargo fmt), or it::shipped_ledger goes red.`
6. Facts for the next builder:
   - `Fact: Core | scripts/adr-rename.nika misses website `.html` links (adr-X.html) and some guide links; grep guide/ and website/ for the old name before pre-push.`
   - `Fact: Core | Changing a dependency or feature of nikaia-std leaves about 20 committed nikaia.lock files (examples/, tests/*, packages/logic/rod) stale; update them in the same change.`
   - `Fact: Probes | LD_DEBUG=bindings BIN 2>&1 | grep "symbol .NAME" shows whether a program binds or looks up a function at run time, which nm alone cannot show.`
7. Facts for the yaml work area:
   - `Fact: yaml | yaml load built with the bench settings: 84 undefined dynamic symbols at HEAD before bd2c92ca, 78 after (2026-12-13), counted with nm -D --undefined-only on a scratch copy of benches/yaml/load.`
   - `Fact: yaml | The thread path of the text check is crates/unsafe/checked-text/src/lib.rs lazy_threads (feature threads); std turns it on in crates/nikaia-std/Cargo.toml.`
