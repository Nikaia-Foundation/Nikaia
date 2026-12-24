1. **Most turns:** finding out that the TOML reader the issue relies on exists only in the compiler package, and that nothing outside its file can call it. That took most of the run's roughly eight tool rounds.
2. **Looked up:** ADR-registry-1 (D1, D14, D15, D17), ADR-338 D2-D5, ADR-toolchain-package-reach-v1, `toml.nika`, `manifest.nika`'s header, and issues #539, #2505, #2602, #2603, #3583. The brief could have handed me #3583, #2505 and the path of `toml.nika`.
3. **Checks:** seven probe programs. Two were first run with `nikaia check` without a FILE and had to be repeated with `nikaia run`; the `compiler` path probes hit a path error (`src/src`), so they say little about reach itself. No build, test or lint ran, as nothing was changed.
4. **One change:** have the issue check run a probe of every "`std` already has X" claim before queueing; a three-line `Toml::read` program would have stopped this one.
5. **What the issue lacked:**
   - `wrong I11`: `std` has no TOML reader, and `manifest.nika` does not read TOML; the Rust `toml` crate does.
   - `broke I4`: it does not name #3583 and #2505, on which it depends.
   - `broke I5`: no probe of the reader it builds on.
   - `knowledge: Core | The Nikaia TOML reader is the grammar Toml in crates/nikaia-compiler/src/toml.nika, not a std module or a package.`
6. **Traps:**
   - Fact: Core | A typed grammar entry `G::read[T]` runs only in the file that declares `G`; from another file or package it draws NK1230 on `T` (#3583, seen at aa614e9ba, 2026-12-22).
   - Fact: Core | `nikaia check` needs a FILE; to probe a whole package, run `nikaia run` in its directory.
7. **Same work area:**
   - Fact: Registry | The index reader (#4609) waits for #3583 and a `packages/toml` (#2505), as of 2026-12-22 at aa614e9ba.
   - Fact: Registry | `Toml` reads `[[name]]` tables, optional fields and inline tables in lists, but no escape in a quoted string (read in `toml.nika`, not run on an index file, aa614e9ba, 2026-12-22).
