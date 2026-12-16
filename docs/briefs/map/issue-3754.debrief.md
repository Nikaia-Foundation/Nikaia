1. **Most turns and time:** my draft `map.rs` sat in the shared tree, which broke every program build and one compiler build, and cost a rebuild. After that, the type rules of the table: about 15 turns of narrowing before I found the hasher-call cause. The measurement runs cost wall time, about 1 h.
2. **What I looked up that the brief could have handed me:**
   - the `raw::alloc` header layout (`raw.rs`), which ADR-327 D9's exact weight depends on;
   - that `raw::alloc` uses the global allocator, as `place::Outside` did;
   - the slice-copy form `xs[a..<b] = src`;
   - that Nikaia's map has no `capacity()` or `shrink_to_fit()`;
   - the build settings for one codegen unit, and how to run `brc.nika` and `game.nika`.
3. **Checks run:**
   - Useful: `nikaia check` probes in a scratch package; `cargo check -p nikaia-std`; the 271 map/block/budget programs; callgrind on `benches/map`, `brc` and `game`; clippy on `nikaia-std`; pre-push three times; `--bounds` and `--asserts`.
   - Wasted: the first `brc` run (it refused a `/tmp` path), the build broken by my draft, and the map figures of the first table form, which the restructure replaced.
4. **Change that would have saved the most:** builder.md should say that an edit to `crates/nikaia-std/src/*.rs` is tried in a sysroot copy (`NIKAIA_SYSROOT`) until it compiles, never in the shared tree. It should also say: measure a stop threshold on the smallest working switch first.
5. **What the issue lacked:**
   - wrong I7 | the +4.4 % rests on the reference's type rules, which a table generic over its hasher cannot prove today.
   - broke I4b | test item 3 asks for a map's `capacity()` and `shrink_to_fit()`, which Nikaia's map lacks (NK1171).
   - rules-gap | no rule asks an issue whose stop is a measured threshold to say where the "before" figure comes from: HEAD's std, measured before the tree changes.
   - knowledge: Measuring | `brc.nika --rust-from` needs a file below the repository root.
6. **Traps the next builder will meet:**
   - Fact: Core | A change to `crates/nikaia-std/src/*.rs` breaks every agent's program builds and the compiler build until it compiles, so draft it in a `git archive` copy run with `NIKAIA_SYSROOT=copy/crates`.
   - Fact: Lowering | A `raw::PointerMut::write(v)` of a parameter drew NK2302, NK1334 and NK1102 before 850ed821.
   - Fact: Lowering | Rules in a `mut self` method are lost after any call that reaches a function parameter, even through a free function; write through locals `slots`/`control` handed to helpers, as `benches/map/reference.nika` does.
   - Fact: Lowering | The lowered runtime module needs lint allowances in `lib.rs` (`unused_unsafe`, `clippy::precedence` and others).
7. **What the next builder in this area needs first:**
   - Fact: Map table | Files are `crates/nikaia-std/src/runtime/table.nika` (the table, unwired), `map.rs`, and the switch on the local branch `wip/3754-map-on-table`.
   - Fact: Map table | To measure, build `benches/map/std_map.nika` with main calling one workload, `opt-level = 3`, `codegen-units = 1`, `io-method = "blocking"`, under `valgrind --tool=callgrind --branch-sim=yes`.
   - Fact: Map table | 2026-12-13, hashbrown at 4561532e: knuc 149,989,474 Ir, churn 16,159,864, brc 294,671,715.
   - Fact: Map table | 2026-12-13, on the table at f93cdfc1: knuc 194,941,318 (+30 %), churn 21,085,819, brc 320,692,645.
   - Fact: Map table | 2026-12-13, one unit, first table form: `1brc.nika` 149.6 M → 172.4 M; `naive.nika` 372.2 M → 416.8 M; game k-nucleotide 278.2 → 354.9 Ir per letter.
   - Fact: Map table | 2026-12-13, f93cdfc1: `--bounds` of `table.nika` proves 9 of 21 indexes and 12 of 90 operations, against the reference's 15 of 21.
