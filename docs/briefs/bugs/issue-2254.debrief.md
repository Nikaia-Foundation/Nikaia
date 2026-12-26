1. **What cost the most:** the single `lower-std` and build cycle, about 10 minutes of waiting. I also spent about three turns finding where the winnow-grammar crate is checked out (`~/.cargo/git/checkouts/...`), and one more on `probe.nika`, which refused my probe because the file was in the scratchpad and not below the working directory.
2. **What I looked up that the brief could have given me:** where the winnow-grammar macro source is, the fact that every codegen path binds `_state` before the action (not only `fixed.rs:583`), and the `covered`/`matched` helpers in `crates/nikaia-std/src/grammar.rs`.
3. **Checks run:**
   - The issue's probe, run with `nikaia run` in the scratchpad.
   - `nikaia lower` to read the generated action.
   - The new test on the old binary (it failed, as it should).
   - One cycle, then the test filters `grammar_`, `stream` and `bytes`, then `pre-push`.

   Only the `probe.nika` call was wasted. No clippy, because no Rust changed.
4. **One change that would have saved the most:** in `builder.md`, say that `probe.nika --file` needs a path below the repository, or let it take a scratchpad path.
5. **What the issue lacked:**
   - `knowledge: Lowering and lower-std | winnow-grammar-macros binds `let _state = &mut input.state;` before every grammar action (fixed.rs, and variants.rs twice), so any action prelude that reads `input` conflicts with a later use of `_state`.`
   - `rules-gap: the Found named only text(p); the same defect hits span(p) with inner names (grammar::matched), and only a sibling-shape check found it.`

   Its cause was traced and correct; apart from those two points, the issue was complete.
6. Fact: Core | `scripts/probe.nika --file F` refuses a file outside the working directory, so run a scratchpad probe with `cd $S && target/fast/nikaia run F.nika` instead.
   Fact: Lowering and lower-std | The winnow-grammar source is in `~/.cargo/git/checkouts/winnow-grammar-*/<rev>/` (the rev is pinned in the root `Cargo.toml`); it is external, so a grammar codegen defect is fixed in `emit_grammar.nika`.
7. Fact: none
