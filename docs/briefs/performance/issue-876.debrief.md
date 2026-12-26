1. **Most turns:** Nikaia surface syntax, one refusal at a time, about 8 check rounds. Top-level `const` is spelled `comptime`. `2u64` suffixes are refused. The catch-all `match` arm is `else`. Mutated parameters need `mut`. `as u32` aborts on overflow, so truncation is `truncating_u32()`. `costs[i]` drew NK1302 and needed a `for (row, cost)` loop. A standalone `.nika` can't be built with `nikaia build FILE`: it needs a project directory.
2. **Looked up that the brief could have handed me:** the `comptime` spelling (ADR-287); the `truncating_*` names (Part I, about line 535); the build layout (`nikaia.toml` with `opt-level`, binary under `target/nikaia/bin/NAME`, as in `benches/overlap/lowered.nika`); and that a bench script should be `.nika`, not a `.sh` like `brc.sh`, which the issue names as the pattern.
3. **Checks run:** `nikaia check`, the full bench (15 s), clippy on the bench crate only, `cargo fmt --all`, `nikaia fmt`, `pre-push`. None were wasted. My own `grep -v '^ *|'` output filter hid the result table once.
4. **One change that would save the most:** a builder-facts *Scripts* line saying a bench is a project built like `benches/overlap/lowered.nika` (the script, project layout, `NIKAIA` must be an absolute path).
5. **What the issue lacked:**
   - `rules-gap`: the issue names `brc.sh` (shell) as the pattern, which CLAUDE.md now forbids; no rule checks that a named pattern is still allowed.
   - `broke I9`: the decision-proposal and relabel step needs GitHub.
   - `knowledge: Measuring | callgrind counts DIV r64 as one instruction, so a latency-bound choice (DIV vs Montgomery) needs a cycle note.`
6. **Traps the next builder will meet:**
   - `Fact: Core | Nikaia has no top-level const and no integer-literal suffixes: write comptime NAME: T = v, and a typed let instead of 2u64.`
   - `Fact: Core | x as u32 aborts when the value does not fit; keep the low bits with x.truncating_u32().`
   - `Fact: Scripts | A script's sh -c runs from another directory, so NIKAIA=target/fast/nikaia must be an absolute path ($PWD/target/fast/nikaia).`
   - `Fact: Probes | nikaia build takes no file argument; build a project directory (nikaia.toml + src/main.nika), and the binary lands in target/nikaia/bin/NAME.`
