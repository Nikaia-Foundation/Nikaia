1. **Most turns:** finding where the warm program's 40.9 M went. Callgrind only showed `_dl_relocate_object`, and it took `readelf -r` to see the 25,691 GLOB_DAT slots and try `-Bsymbolic-functions`. Second was a rustc E0308 in the lowered `comptime_bundle.rs`, caused by a String moved into a `let` list and then used again; the checker accepted it. The full bench runs (callgrind on rustc, about 1.5 min each) also added up.
2. **Looked up:** where the bundle's `cargo rustc` call is built (`comptime_bundle_bundle_of`); how `[build.<target>]` in nikaia.toml maps to Cargo `[profile.dev]` (`project.rs` `cargo_workspace`); ADR-327 D14 (the pre-main budget probe) to explain scenario 1's 22k.
3. **Checks run:** `lower-std` and its fixpoint, `cargo build --profile fast`, `nikaia check` of `bench.nika`, the whole bench, `cargo fmt`, pre-push. Wasted: one build cycle on the lowering that broke rustc. A cheap `nikaia run` probe of the list-move shape before the first cycle would have caught it.
4. **Change that saves the most:** name the ld.so relocation cost of a prefer-dynamic Rust `dylib` (it exports every function, GLOB_DAT per own call) as the suspected cause of the warm program's start, together with the `readelf -r | grep -c GLOB_DAT` check that settles it.
5. **What the issue lacked:**
   - `broke I7`: it gave scenario 2's 40.9 M program cost without a suspected cause or a settling check.
   - `broke I9`: *To build* item 2 orders filing issues, which needs GitHub.
   - `knowledge: Core | the bench's README figures are as of the last bench run; rerun benches/hello/bench.nika before quoting them`.
6. **Traps for the next builder:**
   - Fact: Lowering | A String put into a `let`-bound list literal and used again is not refused (NK2105) and lowers to `List<EitherText>`, which rustc rejects; compute what you need from it before the list.
   - Fact: Core | Changing the bundle's cargo args (`comptime_bundle_bundle_of`) makes every older compiler binary in the shared checkout relink `libnikaia_run_bundle.so` back each time it runs.
7. **For the next builder in this area:**
   - Fact: Performance | Measure Hello World with `NIKAIA=target/fast/nikaia nikaia run benches/hello/bench.nika` (about 1.5 min); results in `benches/hello/README.md`.
   - Fact: Performance | 2026-11-21, fbdea3925 + f9614d2ef: Python 40.19 M, C puts 0.24 M, built dev 0.51 M, release 0.44 M, warm run 11.83 M (program 2.52 M, nikaia 9.31 M), 3a 271 M, 3b 660 M, 4 712 M.
   - Fact: Performance | 2026-11-21, fbdea3925: in 3a, `bounds::proven_taken` takes 116 M of nikaia's 269 M; `prove::condition` parses each of its 86 conditions as a whole program (`parse_to_ast` → `text_tiers::refine_with`).
   - Fact: Performance | 2026-11-21, fbdea3925: 67 % of the warm nikaia run (6.24 M) is `comptime_run::run_bundle`'s fingerprint walk over std's source tree.
