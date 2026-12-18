# An unrolled automaton against a table loop (#2535)

ADR-specialization-1 lets a library unroll a loop over a build-time value
(`@unroll`) and decide its branches while building, so a regular expression's
automaton can become code instead of a table. This counts, before the
`@unroll` lowering is shaped, whether that code beats a table.

```sh
nikaia run benches/unroll-dfa/bench.nika            # the table below
nikaia run benches/unroll-dfa/bench.nika -- 5000    # the same at 5000 lines
```

## Method

One DFA, three programs in `src/main.rs`, each a `#[inline(never)]` function
called once per line:

| program | what it is |
|---|---|
| `chain` | the form the `@unroll` lowering would emit: a loop over the bytes with an `if s == k` chain, one arm per state, each arm's transitions written out as byte tests |
| `table` | the same DFA as a 256-wide table per state, `s = T[s][b]` |
| `automata` | `regex-automata` 0.4's dense DFA of the same pattern (`unicode(false)`, `utf8(false)`, unanchored start, `earliest(true)`, its default state acceleration) |

The pattern is `[0-9]{4}-[0-9]{2}-[0-9]{2}`, searched unanchored in each line
and stopped at the first match; its DFA has eleven states over three byte
classes. The input is 20000 lines of 64 to 191 bytes from splitmix64 (three
fifths digits, one in seven `-`, the rest letters), so about one line in
twenty-four holds a date. Every program prints `matched M scanned B` (the lines
with a date, the bytes read up to each line's first match) and the script
refuses to count until all three print the same line at N and 2N lines.

Counted with callgrind (`--branch-sim=yes`), never timed (docs/measuring.md),
collecting only inside each search function (`--toggle-collect`, with what it
calls), so the input's generation, the table's fill and the DFA's build are not
in the figure; it is divided by the bytes scanned. Mispredicted branches are
conditional plus indirect, by callgrind's predictor model (an indirect jump is
predicted to go where it went last), not a CPU's. Release build
(`cargo build --release`: opt-level 3, no LTO, baseline `x86-64`). The script
then reads `chain`'s machine code with `objdump` for an indirect jump.

## Result

Measured 2026-12-18 on `develop` (cdc04e62c), valgrind 3.22, rustc 1.97.0,
regex-automata 0.4.18:

Per byte scanned (callgrind, 20000 lines, `matched 829 scanned 2492164`):

| program | instr/byte | mispred/byte | vs table |
|---|--:|--:|--:|
| chain | 16.98 | 0.84 | 1.41× |
| table | 12.06 | 0.01 | 1.00× |
| automata | 8.88 | 0.01 | 0.74× |

The `if s == k` chain became a jump table: 1 indirect jump in `chain`, taken once per byte.

What it says:

* **LLVM turns the chain into a jump table**: a range check of `s`, a load of
  the arm's offset, an add and `jmp *reg` once per byte, then the arm (made
  branch-free with `setb`/`cmov`) and a jump back. A `match` over the state
  is what LLVM lowers to the same jump table, so `match` arms written from a
  list are no separate question for speed (ADR-specialization-1 §4); not
  built here.
* **The chain is slower than the table**: 41 % more instructions per byte,
  and its indirect jump changes target with the state: callgrind's
  last-target model misses it 0.84 times per byte against 0.01 for the table
  (a CPU's history-based indirect predictor may do better; not measured). The table loop's step is one dependent load
  (`T[s][b]`) and a compare.
* **`regex-automata` does less than the plain table** (0.74×): its search
  loop (`dfa/search.rs`, `find_fwd_imp`) takes four steps per round and
  checks match, dead and accelerated states with one range compare on the
  state id (`is_special_state`); the table loop here pays a bounds check of
  `s` per byte.
* So a state machine with a handful of byte classes per state gains nothing
  from being unrolled into code: the gain the ADR expects must come from
  elsewhere (a state whose arm is a long literal run, memchr for a first
  byte), or `@unroll` over an automaton lowers to a table.
