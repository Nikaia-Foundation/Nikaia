1. **What cost the most:** the lowering of `.first()`. Clippy's `get_first` made me switch from `get(0)` to `.first()`, which then drew NK1343 (a `ref` binding inside an implicitly borrowing pattern). That cost a full lower-std and build round before I went back to `get(0)` and allowed the lint on the module. Second was wiring `--environment` through all 5 `sinks` sites in `main.rs`, and learning that `std_ledger()` is a single shared ledger, so turning the setting off needed a global switch.
2. **What I looked up that the brief could have handed me:**
   - where trust is decided: three readers, `prover_calls` `from_outside`, `tm_call_deps` and `contracts/trust.rs`;
   - how a ledger key goes through `ty.nika`, `ledger.nika` and `ledger_text.nika`;
   - how a `[build]` key goes through `project_settings.nika`, `manifest.nika` `known()`, the cache key, `NIKAIA_*` and clap;
   - whether Nikaia can call C, which needed a probe of `extern fn`.
3. **Checks:**
   - Useful: the `tests/compiler` env filter with `--both-settings`, the new test run against the unfixed binary, `it contracts:: manifest::`, `--lib contracts:: project::`, clippy, fmt and pre-push.
   - Wasted: the build cycle spent on `.first()`.
   - Also wasted: the issue's own probe as written, which called `text::len` and drew NK1171.
4. **One change that would have saved the most:** a facts line in builder.md or the brief's *Locations* listing every site that reads `provenance`, plus the recipe for a new `[build]` key (all the files it touches).
5. **What the issue lacked:**
   - `wrong I5`: the probe uses `text::len` (NK1171), and its "after: builds" is false, since an unproved assert on an operator's value is NK1300.
   - `broke I6`: D3 needs a C call (getauxval/issetugid) that Nikaia lacks, and std has no libc. The issue did not mark this as an open decision, though it plainly needs one.
   - `knowledge: Lowering | lowered compiler code triggers clippy get_first on args.get(0), and .first() is no fix because it lowers a ref binding (NK1343); allow the lint on the module`.
   - `knowledge: Core | a [build] setting touches ProjectWords, manifest known(), the choices_key part, the NIKAIA_* env var, Settings in project.rs and the clap flag at each sinks call in main.rs`.
6. **Traps for the next builder:**
   - Fact: Core | `scripts/commit.nika` can leave stale staged entries in the shared index (index.lock); afterwards run `git restore --staged` on your own listed files, leaving out deleted paths, since one missing pathspec aborts the whole restore.
   - Fact: Lowering | `v.first() ?? return null` followed by a struct-variant `match` lowers `ref` bindings that rustc refuses (NK1343); use `get(0)`.
   - Fact: Core | `nikaia check` inside a project needs a file argument (`src/main.nika`).
