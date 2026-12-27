1. **Most turns:** first, analysing the wrong file. I fixed `maps.nika` and rebuilt before tracing that a `let` map's hasher is decided in `trust.nika`. Second, a slice slip: I wrote `args[..keys]`, which in Nikaia is inclusive. The binary built from it panicked inside every `lower-std`, so the corrected source could not be lowered until I fixed the lowered `.rs` by hand. Together that was about three wasted build cycles.
2. **Looked up:** ADR-010 D9 and ADR-316 D1/D4, which say the hasher is chosen per map; that `emit_contracts.nika` takes its plan from `trust.nika` `trusted_maps`; and that the issue's probe needed `use std::cli` and `use std::collections`.
3. **Checks run:**
   - Run: the probe matrix on each build, the new test in both settings and on the old binary, 10 trust/escape program tests, `--lib trust::`, pre-push with expectations, and clippy on the compiler crate.
   - Wasted: `--lib trust::` runs 0 tests. Also one whole cycle on the `maps.nika` change.
4. **One change:** the brief should name the file that decides a `let` map's hasher (`trust.nika` `tm_walk_expr`, the `else => unread` arm), not just "the hasher choice".
5. **What the issue lacked:**
   - `wrong I5`: its probe, given the missing `use` lines, passes on develop; the failing shapes were a closure or a range in the same function.
   - `broke I7`: it marks no cause and names no file.
   - `knowledge: Core | `trust.nika` decides each `let` map's hasher; `maps.nika` only handles maps in function signatures.`
6. **Traps:**
   - Fact: Core | In Nikaia `a..b` is inclusive and `a..<b` half-open, so `args[..n]` lowers to `0..=n` and panics at `n == len`.
   - Fact: Lowering | A lowered compiler file that panics inside `lower-std` can never re-lower its own fix: correct that lowered `.rs` by hand (your own file only), build, then run `lower-std`.
   - Fact: Core | `cargo test -p nikaia-compiler --lib trust::` runs 0 tests; the program tests are what cover `trust.nika`.
7. **For the next builder in this area:**
   - Fact: Map hashing (new) | Probe a map's hasher with `nikaia lower p.nika; grep -o 'collections::[A-Za-z]*Map<' p.rs`; with `cli::args` read, `trust.nika` `tm_walk_expr` and `tm_call_deps` decide it.
   - Fact: Map hashing | 2026-12-19, commit 6b11e610: the benches/map knuc and churn maps stay keyed because `tm_call_deps` treats every result of the program's own functions as untrusted (`env.own`).
