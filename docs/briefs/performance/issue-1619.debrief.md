1. **Most cost:** the internal error (NK1343) from `io::read()` handed to a `mut Vec[u8]` parameter. It looked like an emitter bug, and it took about 8 turns to find the `Vec` = block `List` alias in the generated Rust. Second was reading which instruction is hot: `callgrind_annotate` only shows `block_on`, because everything is inlined into it, so I had to write my own script to map instruction counts onto the disassembly.
2. **Looked up:** Bytes is read-only (Part I 2.6); the `.stdin` expectation for test programs; `io::read` returns `Vec[u8]`, not `Bytes`; which Rust entry is fastest (fetched from the game's site); a run-time shuffle is undecided (ADR-377 §4); `else =>` rather than `_ =>` in a `match`.
3. **Checks:** build, the std `fs::`/`io::` unit tests, fmt, clippy, the `it` tests `pausing::`/`assume::`, the touched program tests, the fails-before run, pre-push, and the harness twice. The first harness run was partly wasted: `check --bounds` on `speed.nika` should have come before counting it, as the facts line from #1835 says.
4. **Change that would have saved most:** a builder.md line saying a speed program in `benches/game` runs `check --bounds` until every index proves before the harness, and that the instruction-level hot loop comes from `--dump-instr=yes` plus objdump, since `callgrind_annotate` shows only `block_on`.
5. **Issue:**
   - broke I4: it names no input size or unit, and doesn't say Rust entry 1 assumes 60-column fasta input.
   - rules-gap: its claim that bytes on stdout are blocked (ADR-019 D6) was outdated; D7 and #1859 had since built it. Nothing marks a comment that a later fix made stale.
6. **Traps:**

Fact: Core | In a built program `Vec` is `nikaia_std::block::List`, so a std runtime function whose contract says `Vec[...]` must return `crate::block::List` (`List::from(vec)`, no copy), or its result fails in rustc (NK1343) once it is handed to a `mut v: Vec[...]` parameter.
Fact: Core | `callgrind_annotate` shows a whole inlined Nikaia program as `block_on`; find its hot loop with `--dump-instr=yes --compress-pos=no`, adding up the self cost per address (skipping the line after each `calls=`) and matching it against `objdump -d`.
Fact: Core | A `Vec[u8]` cannot be passed where `Bytes` is expected (NK1102) and has no `find`, so an in-place byte program scans by hand; `Bytes(v)` takes the list over and leaves it read-only.
