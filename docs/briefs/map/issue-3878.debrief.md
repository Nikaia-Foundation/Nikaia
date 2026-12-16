1. **What cost the most:** waiting for the background build plus clippy, and then the `map` test run. The edit itself took four turns. I also wasted one turn on a `sleep 1`.
2. **What I had to look up:** only that `crates/unsafe/tether` is its own workspace with its own `Cargo.lock`. That means two lock files to regenerate, and tether's tests and clippy run from that directory. The issue's "regenerate `Cargo.lock`" names only one, and the brief could have said there are two.
3. **Checks run:**
   - `cargo build --profile fast -p nikaia`
   - root `cargo clippy --all-targets -- -D warnings`
   - tether's own `cargo test` and clippy
   - `cargo tree -p nikaia-std -i hashbrown@0.17.1`
   - `tests/compiler` with filter `map`: 151 passed
   - `pre-push.nika`
   
   The `map` tests were mostly wasted. This change cannot alter any lowered output or `std` code, so they could only have confirmed what the build already showed. I ran them because *Done when* asks for them.
4. **One change that would save the most:** in builder.md, a line saying that a dependency-only change in an `unsafe/*` crate needs only the build, both clippy runs and that crate's own `cargo test`, not program tests.
5. **What the issue lacked:**
   - `knowledge: Core | crates/unsafe/tether has its own workspace and Cargo.lock, so a dependency change there regenerates both lock files (cargo update -p tether at the root and inside the crate).`
   - Otherwise complete: the probe, the file and line, and *Done when* were all exact.
6. Fact: Core | `cargo tree -i hashbrown@0.17.1` can find nothing in nikaia-std's graph while the root `Cargo.lock` still lists hashbrown 0.17.1 for other crates; the issue's check is the `cargo tree` call, not a grep of the lock.
7. Fact: none
