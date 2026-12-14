1. **Most turns:** finding how a `std` text method is wired end to end (a `std.contracts` entry, a trait in the prelude, or a special case in `emit_core_calls.nika`). The measurement came second: `nikaia build FILE` does not exist, so I copied a project template out of `brc.sh`.
2. **Looked up:**
   - `text::Match` already exists, from regex.
   - A method with no Rust `str` twin works through a trait in the prelude (as `TextNormalized` does).
   - A `std` constructor is a `[fn."mod::Type"]` entry.
   - A test file needs `use std::text`.
   - How a Nikaia program is built for callgrind.
3. **Checks:** the old-binary probes, one cycle, the fixpoint, the touched test filters, fmt, clippy, pre-push and callgrind. Wasted: the first try at `--bless` (it creates no `.stderr` for a new test), and three wrong `nikaia build` invocations.
4. **Change that would save the most:** a brief for an issue this large should name the slice for the run (for example "Pos, cuts and Cursor; no migration"). Sizing the 420 `find` sites and the tracking work cost about 15 turns.
5. **What the issue lacked:**
   - `broke I8`: no order of slices for a 9-item issue.
   - `rules-gap`: the dependency of moves (item 3) on tracking (item 4) is hidden. A `Pos` is one word, so a move needs its text from the tracking.
   - `knowledge: Core | regex's text::Match already exists in regex.rs; Pos and Cursor belong beside it in text_pos.rs.`
6. **Traps:**
   - Fact: Probes | `nikaia test --bless` records no `.stderr` for a new refusal test; write the file from the test's own output.
   - Fact: Measuring | A Nikaia program for callgrind is built as a project (`nikaia.toml`, `src/main.nika`, then `nikaia build` in that directory); `nikaia build FILE` is refused.
   - Fact: Core | A `std` text method with no Rust `str` twin needs a trait imported in the prelude (`lib.rs`, next to `TextNormalized`), plus its `std.contracts` entry.
