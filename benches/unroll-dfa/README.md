# An unrolled automaton against a table loop (#2535, #4077)

ADR-specialization-1 lets a library unroll a loop over a build-time value
(`@unroll`) and decide its branches while building, so a regular expression's
automaton can become code instead of a table. #2535 counted one pattern and
found the code slower than a table; this counts why, and where code per
pattern wins: over the number of states, the pattern's shape and the input.

```sh
nikaia run benches/unroll-dfa/bench.nika            # the tables below
nikaia run benches/unroll-dfa/bench.nika -- 5000    # the same at 5000 lines
```

## Method

`build.rs` builds each pattern of `src/patterns.rs` with `regex-automata` 0.4
(dense, minimised, unanchored, `unicode(false)`, `utf8(false)`), walks it from
the start state, merges every matching state into one `MATCH` state, minimises
again and writes, per pattern, the programs below as Rust. Each is a
`#[inline(never)]` function called once per line that stops at the first
match:

| program | what it is |
|---|---|
| `chain` | the form the `@unroll` lowering would emit: a loop over the bytes with an `if s == k` chain, one arm per state, each arm's transitions written out as byte tests |
| `matched` | the same arms under one `match s` |
| `branch` | `chain` built with `-C llvm-args=-min-jump-table-entries=100000`: a compare-and-branch chain, no jump table |
| `loops` | re2c's shape: a loop per state that stays while the byte keeps it there, and leaves to the next state's loop |
| `skip` | `loops`, but a state that keeps 128 bytes or more finds its exit with `memchr` (up to three exit bytes) or a 16-byte SSE2 range scan (up to three ranges), as a code generator that knows the pattern would |
| `table` | the same DFA as a 256-wide table per state, `s = T[s][b]` |
| `automata` | `regex-automata`'s dense DFA, `earliest(true)`, its state acceleration on |
| `noaccel` | the same with `accelerate(false)` |

Patterns (states after merging the matches): `s3` `[0-9]-[0-9]` (4), `date`
`[0-9]{4}-[0-9]{2}-[0-9]{2}` (11), `s30` `[0-9]{2}(-[0-9]{2}){9}` (30), `s100`
`[0-9]{2}(-[0-9]{2}){32}` (99), `literal` `hello world` (12), `byteset`
`[a-z]+@` (3), `alt` `foo|bar|baz` (6).

Inputs, lines of 64 to 191 bytes: `mix` is #2535's splitmix64 text (three
fifths digits, one in seven `-`, the rest letters, so the date pattern's start
bytes are most bytes); `rare` is letters, spaces and punctuation without the
bytes that leave the pattern's start state, with the pattern's sample planted
in one line in twenty-four; `near` is `rare` with a proper prefix of the sample
and a `.` before about every sixth byte. Every program prints `matched M
scanned B`, and the script counts nothing until all eight print the same line
per pattern and input at N and 2N lines.

Counted with callgrind (`--branch-sim=yes`), never timed (docs/measuring.md),
collecting only inside the search function (`--toggle-collect`; for the code
programs the pattern's module, since rustc merges two equal functions under one
name), divided by the bytes scanned. Mispredicts are conditional plus indirect
by callgrind's model, which predicts an indirect jump to go where it went last;
a CPU's history-based predictor may do better (not measured). Item 1 splits
each instruction address of the code programs (`--dump-instr=yes`) into the
dispatch (the block that ends in `jmp *`), the loop (an address run at least
once per byte) and the arms (the rest), and reads its shape with `objdump`.
Release build (opt-level 3, no LTO, baseline `x86-64`).

## Result

Measured 2026-12-19 on `develop` (1dfcf6910), valgrind 3.22, rustc 1.97.0,
regex-automata 0.4.18, per byte scanned:

## Item 1: the date pattern on `mix` (20000 lines, `matched 829 scanned 2492164`), per byte scanned

| program | instr | cond. mispred | indirect mispred | vs table | dispatch instr / mispred | loop instr / mispred | arms instr / mispred | machine code |
|---|--:|--:|--:|--:|--:|--:|--:|---|
| chain | 16.98 | 0.07 | 0.77 | 1.41× | 5.00 / 0.77 | 7.00 / 0.01 | 4.99 / 0.06 | 100 instr, 6 jcc, 1 jmp*, 9 set/cmov |
| matched | 16.98 | 0.07 | 0.77 | 1.41× | 5.00 / 0.77 | 7.00 / 0.01 | 4.99 / 0.06 | 100 instr, 6 jcc, 1 jmp*, 9 set/cmov |
| branch | 19.12 | 0.59 | 0.00 | 1.58× | 0.00 / 0.00 | 9.00 / 0.05 | 10.12 / 0.54 | 112 instr, 18 jcc, 0 jmp*, 9 set/cmov |
| loops | 15.45 | 0.25 | 0.78 | 1.28× | 3.11 / 0.78 | 0.00 / 0.00 | 12.34 / 0.25 | 177 instr, 25 jcc, 1 jmp*, 10 set/cmov |
| skip | 16.26 | 0.12 | 0.78 | 1.35× | 3.11 / 0.78 | 0.00 / 0.00 | 13.15 / 0.12 | 202 instr, 28 jcc, 1 jmp*, 9 set/cmov |
| table | 12.07 | 0.01 | 0.00 | 1.00× | 0.00 / 0.00 | 12.02 / 0.01 | 0.06 / 0.00 | 26 instr, 3 jcc, 0 jmp*, 0 set/cmov |
| automata | 8.88 | 0.01 | 0.00 | 0.74× |  | | | in regex-automata |
| noaccel | 8.88 | 0.01 | 0.00 | 0.74× |  | | | in regex-automata |

## Item 2: instructions / mispredicts per byte scanned (20000 lines)

| pattern | states | input | matched | chain | matched | branch | loops | skip | table | automata | noaccel | winner, best other way ÷ it | best code ÷ automata |
|---|--:|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|---|---|
| s3 | 4 | mix | 19899 | 14.59 / 0.55 | 14.59 / 0.55 | 14.59 / 0.55 | 12.98 / 0.72 | 13.81 / 0.39 | 12.38 / 0.05 | 14.78 / 0.05 | 14.78 / 0.05 | table, 1.05× | loops 0.88× |
| s3 | 4 | rare | 810 | 11.07 / 0.01 | 11.07 / 0.01 | 11.07 / 0.01 | 8.10 / 0.01 | 1.24 / 0.02 | 12.07 / 0.01 | 8.88 / 0.01 | 8.88 / 0.01 | skip, 7.14× | skip 0.14× |
| s3 | 4 | near | 818 | 12.29 / 0.20 | 12.29 / 0.20 | 12.29 / 0.20 | 10.67 / 0.26 | 6.49 / 0.10 | 12.07 / 0.01 | 8.88 / 0.01 | 8.88 / 0.01 | skip, 1.37× | skip 0.73× |
| date | 11 | mix | 829 | 16.98 / 0.84 | 16.98 / 0.84 | 19.12 / 0.59 | 15.45 / 1.02 | 16.26 / 0.89 | 12.07 / 0.01 | 8.88 / 0.01 | 8.88 / 0.01 | automata, 1.36× | loops 1.74× |
| date | 11 | rare | 810 | 16.11 / 0.01 | 16.11 / 0.01 | 17.09 / 0.01 | 8.19 / 0.01 | 1.34 / 0.02 | 12.07 / 0.01 | 8.88 / 0.01 | 8.88 / 0.01 | skip, 6.61× | skip 0.15× |
| date | 11 | near | 786 | 16.91 / 0.50 | 16.91 / 0.50 | 18.54 / 0.23 | 12.88 / 0.61 | 9.95 / 0.54 | 12.07 / 0.01 | 8.87 / 0.01 | 8.87 / 0.01 | automata, 1.12× | skip 1.12× |
| s30 | 30 | mix | 0 | 17.10 / 0.83 | 17.11 / 0.83 | 22.28 / 0.60 | 15.66 / 1.00 | 15.61 / 0.88 | 12.07 / 0.01 | 8.85 / 0.01 | 8.85 / 0.01 | automata, 1.36× | skip 1.76× |
| s30 | 30 | rare | 810 | 16.10 / 0.02 | 16.10 / 0.02 | 19.27 / 0.01 | 9.25 / 0.02 | 1.42 / 0.03 | 12.07 / 0.01 | 8.88 / 0.01 | 8.88 / 0.01 | skip, 6.26× | skip 0.16× |
| s30 | 30 | near | 862 | 17.90 / 0.72 | 18.04 / 0.72 | 22.88 / 0.28 | 17.07 / 0.78 | 13.55 / 0.74 | 12.07 / 0.01 | 8.87 / 0.01 | 8.87 / 0.01 | automata, 1.36× | skip 1.53× |
| s100 | 99 | mix | 0 | 18.13 / 0.83 | 17.11 / 0.83 | 25.80 / 0.65 | 15.66 / 1.00 | 15.61 / 0.88 | 12.07 / 0.01 | 8.85 / 0.01 | 8.85 / 0.01 | automata, 1.36× | skip 1.76× |
| s100 | 99 | rare | 555 | 17.19 / 0.03 | 16.14 / 0.03 | 24.39 / 0.05 | 9.39 / 0.03 | 1.63 / 0.04 | 12.07 / 0.01 | 8.86 / 0.01 | 8.86 / 0.01 | skip, 5.45× | skip 0.18× |
| s100 | 99 | near | 592 | 19.80 / 0.89 | 18.78 / 0.88 | 28.43 / 1.12 | 19.17 / 0.92 | 16.14 / 0.90 | 12.07 / 0.01 | 8.86 / 0.01 | 8.86 / 0.01 | automata, 1.36× | skip 1.82× |
| literal | 12 | mix | 0 | 15.27 / 0.06 | 15.27 / 0.06 | 16.33 / 0.04 | 7.81 / 0.09 | 3.46 / 0.10 | 12.07 / 0.01 | 5.81 / 0.05 | 8.85 / 0.01 | skip, 1.68× | skip 0.60× |
| literal | 12 | rare | 810 | 15.16 / 0.01 | 15.16 / 0.01 | 16.15 / 0.01 | 7.18 / 0.01 | 1.06 / 0.01 | 12.07 / 0.01 | 2.32 / 0.01 | 8.88 / 0.01 | skip, 2.19× | skip 0.46× |
| literal | 12 | near | 835 | 16.89 / 0.52 | 16.89 / 0.52 | 18.65 / 0.23 | 12.86 / 0.70 | 13.82 / 0.65 | 12.07 / 0.01 | 14.57 / 0.15 | 8.88 / 0.01 | noaccel, 1.36× | loops 0.88× |
| byteset | 3 | mix | 0 | 12.07 / 0.31 | 12.07 / 0.31 | 12.07 / 0.31 | 10.76 / 0.32 | 8.72 / 0.15 | 12.07 / 0.01 | 8.85 / 0.01 | 8.85 / 0.01 | skip, 1.02× | skip 0.99× |
| byteset | 3 | rare | 810 | 11.07 / 0.01 | 11.07 / 0.01 | 11.07 / 0.01 | 8.11 / 0.01 | 1.26 / 0.02 | 12.07 / 0.01 | 8.88 / 0.01 | 8.88 / 0.01 | skip, 7.05× | skip 0.14× |
| byteset | 3 | near | 816 | 11.74 / 0.26 | 11.74 / 0.26 | 11.74 / 0.26 | 9.57 / 0.26 | 6.10 / 0.17 | 12.07 / 0.01 | 8.88 / 0.01 | 8.88 / 0.01 | skip, 1.46× | skip 0.69× |
| alt | 6 | mix | 0 | 20.08 / 0.12 | 18.07 / 0.12 | 19.08 / 0.07 | 9.95 / 0.07 | 6.19 / 0.09 | 12.07 / 0.01 | 9.79 / 0.06 | 8.85 / 0.01 | skip, 1.43× | skip 0.63× |
| alt | 6 | rare | 810 | 20.15 / 0.01 | 18.15 / 0.01 | 19.09 / 0.01 | 9.26 / 0.01 | 1.15 / 0.01 | 12.07 / 0.01 | 2.41 / 0.01 | 8.88 / 0.01 | skip, 2.10× | skip 0.48× |
| alt | 6 | near | 818 | 19.86 / 0.36 | 17.86 / 0.36 | 19.55 / 0.18 | 10.72 / 0.20 | 12.48 / 0.13 | 12.07 / 0.01 | 18.70 / 0.13 | 8.88 / 0.01 | noaccel, 1.21× | loops 0.57× |

What it says:

* **Cause of the chain's 16.98 (traced)**: LLVM lowers the `if s == k` chain
  and the `match` alike to one jump table (the same 100 instructions). Per
  byte the dispatch costs 5 instructions (range check of `s`, the offset's
  load, add, `jmp *`), the loop 7 (byte load, index, bounds and end tests) and
  the arm 5, branch-free with `setb`/`cmov`. The jump changes target with the
  state, so the last-target model misses it 0.77 times per byte: 92 % of the
  0.84 mispredicts. Without the jump table (`branch`) the dispatch becomes
  compares, 19.12 instructions and 0.59 conditional mispredicts per byte, and
  more states make it longer (25.80 at 99 states). The table loop pays 12.07
  and one dependent load; `regex-automata` 8.88, from four steps per round and
  one range compare on the state id for its special states.
* **Boundary**: code per pattern beats the table and `regex-automata` only
  where the start state keeps most bytes, so a scan (`memchr`, a 16-byte
  range compare) skips them: on `rare` 5.5 to 7.1× fewer instructions than the
  best other way for the digit patterns and `byteset`, 2.1 to 2.2× for
  `literal` and `alt`, where `regex-automata`'s acceleration skips too; on
  `mix` 1.68× for `literal` and 1.43× for `alt`, whose start bytes are rare
  there, and 1.37 to 1.46× on `near` for `s3` and `byteset`. Where the
  start state's exit bytes are frequent (`mix` for the digit patterns, most
  `near` inputs), each byte goes through the dispatch, and the best code is
  1.12 to 1.82× of `regex-automata`. The number of states moves this little
  (chain 16.98 at 11 states, 18.13 at 99); the input's density of start bytes
  decides it.
* `regex-automata`'s own acceleration is the same trade: on `literal` and
  `alt` it is 2.3 instructions per byte on `rare` and 14.6 to 18.7 on `near`,
  against 8.9 without it.
* So `@unroll` over an automaton pays only as a scan for the bytes the start
  state (or a state with a long self-loop) keeps; for the other states a table
  step, or `regex-automata`'s loop, is cheaper than an arm per state.
