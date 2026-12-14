# A 1BRC row cut at text positions, against bytes checked again

The 1BRC study's gap 03 (#743) asked what a row loop over a text costs when it
cuts each row at text positions instead of as bytes checked as UTF-8 again
(#2527). The four programs here share their input and their output:

| program | the row loop |
|---|---|
| [`pos.nika`](pos.nika) | `find(";"; from: p)`, `find("\n"; from: …)`, then `t.between(…)` for the name and the reading: each cut is the slice alone (ADR-text-positions-v3 D8) |
| [`bytes.nika`](bytes.nika) | the same search, the positions read with `p.bytes()` (D11), the bounds guard NK1302 asks for, and `t.bytes[k..<e].text()` for each cut |
| [`find.nika`](find.nika) | the same search with no cut |
| [`base.nika`](base.nika) | no loop: only the input read as text |

## How it was counted

Each program is the `src/main.nika` of a project built with `nikaia build`
and the settings `brc.nika` gives its Nikaia programs: `optimization =
"skip-free-at-exit:on"`, `checks =
"proven-bounds-checks:remove,proven-overflow-checks:remove"`, `opt-level = 3`,
`codegen-units = 1`, `incremental = false`, `args = true` and `files = true`
under `[trust]`, `untrusted-paths-read = ["args"]` under `[allow]`. Each runs
with `user-pool = 1` in the file `NIKAIA_RUNTIME_CONFIG` names, under
`valgrind --tool=callgrind --branch-sim=yes`, on the same input: 100 000 rows
of 13 bytes (`Abcdefg;12.3`, 400 names of seven letters, readings from `00.0`
to `99.9`). The three loops print the same, `700000 400000`.

## Figures

2026-12-14, at b74bb3ff8, `target/fast/nikaia`, x86-64. Instructions of the
whole process; a row's figure is the program's minus `base`'s (1 015 584),
divided by 100 000:

| program | Ir | Ir a row | mispredicted |
|---|---:|---:|---:|
| `base.nika` | 1 015 584 | - | 8 087 |
| `find.nika` | 9 114 607 | 81.0 | 8 169 |
| `pos.nika` | 9 614 590 | **86.0** | 8 175 |
| `bytes.nika` | 23 516 914 | **225.0** | 8 181 |

The two cuts by `Pos` add 5.0 instructions a row to the search. The cut as
bytes adds 144.0: in its build `text::find` is not inlined into `main`
(13 800 033 Ir, 138.0 a row, against none out of line in the other two), and
`main`'s own 87.0 a row hold the guard, the two bounds checks and the two
UTF-8 checks of each row's name and reading. Earlier, the `text::Cursor.until`
loop counted 142 instructions a row against 175 for `bytes[..].text()` (#743,
item 9).
