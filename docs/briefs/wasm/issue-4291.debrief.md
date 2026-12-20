1. **Most turns.** Adding a new std fn costs a bootstrap round, because the binary embeds `std.contracts` and the old binary rejected `time::host_wall` with NK1171. After that, the lowered `time.rs` needed one fix per rustc error: missing `panic`, `Ordering`, `micros` and `in_micros` imports in the `mod lowered` wrapper. The inherent `since` hiding the `InstantSince` trait method also cost turns.
2. **Looked up.** How Instant operators lower:
   - `±Duration` → `SpanPlus`/`SpanMinus`
   - `Instant - Instant` → `Sub`
   - `<` → `PartialOrd`
   - `.since` → `InstantSince`

   I also had to find that `impl Ord` needs an explicit `impl Eq` with `eq` (NK1249, NK1130), that lowered std lints are allowed per module, and the `host-random` crate's layout to copy.
3. **Checks run:**
   - touched tests (19): useful
   - the new test, plus the fails-before run on the old binary
   - clippy: caught two lowering lints
   - fmt, `check-unsafe-crates`, pre-push

   **Wasted:**
   - `cargo check -p nikaia-std --target wasm32-unknown-unknown` fails on getrandom whatever my change does.
   - `nikaia fmt` on `check_extern.nika` reformatted lines that were not mine, and I had to undo them.
   - Pre-push's expectations step was red on two tests already red at HEAD.
4. **Biggest saver:** a brief line saying "a new `std.contracts` fn needs a bootstrap round: build without its callers, run `lower-std`, then add them", plus the list of Instant operator traits to bridge on wasm.
5. **What the issue lacked:**
   - `wrong I5`: the expected sum 499500 is wrong; Nikaia's `0..1000` is inclusive, so the sum is 500500.
   - `knowledge: Lowering | std's lowered modules (time.rs in time_platform.rs) need the names they use imported in the mod lowered wrapper and their lowering lints allowed on it.`
   - `rules-gap`: the issue didn't say that Rust operator-trait bridges count as acceptable glue beyond "one platform call".
6. Traps the next builder will meet:

   `Fact: Core | A new fn in std.contracts is unknown to the running binary until it is rebuilt: land the contract and the Rust first, lower-std, rebuild, then call it from .nika.`

   `Fact: Lowering | nikaia fmt on a compiler .nika rewrites lines other than yours; diff against a copy and keep only your hunks.`

   `Fact: Core | cargo check -p nikaia-std --target wasm32-unknown-unknown fails on getrandom 0.2; check wasm through a nikaia build test instead.`
7. For the next builder in the wasm area:

   `Fact: WebAssembly | Host imports: crates/unsafe/host-{random,clock}, the $IMPORTS line in cexport_wasm_js.nika, NK1404 rows in ext_outside_memory (check_extern.nika); test pattern tests/compiler/tests/wasm_library_*.nika under node (2026-12-20, 3e6dc51a).`
