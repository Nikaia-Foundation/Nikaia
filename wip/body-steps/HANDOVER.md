# Where the rebuild of the compiler stands (#6155), 1 January 2027

This directory is a draft and is not to be landed: the commits that carry it
begin with "WIP" and stand on top of the last finished commit of the branch.
`queue/compiler` never holds them. Whoever goes on turns them into finished
commits and deletes this directory.

## Finished, waiting for `develop`

The parser runtime written in Nikaia replaced the winnow crates (#5902) and
costs no more than they did in any of the five measurements (#6360). With it
steps 1, 2, 4, 6, 24, 38 and 52 and the printing part of step 5.

## Step 3: a grammar writes into a table (#6159) — built, its gates not run

The commits "WIP output of a grammar", "WIP output of a grammar runs" and
"WIP tests of a grammar's output" hold it. Its four programs
`grammar_output_*` pass. Left to do:

1. Lower and build twice (a binary lowers the compiler's grammars with the
   generator it holds), and see that the lowered grammars without `output`
   did not change.
2. Ledgers, clippy, format, the grammar tests, pre-push; then one commit with
   `Fixes #6159`.
3. Say in the issue: the taking back is done by the generated code, not by
   `kept()`/`reset(to)` of `ParserInput` as the issue asks. A grammar without
   an output then pays nothing, and the context type needs no lifetime.

"WIP a missing field crosses from build time" is a commit of its own, not part
of #6159: a struct with a field `T?` may be the value of a `comptime`
(ADR-311, Part II). Neither built nor tested; the program
`comptime_struct_with_a_missing_field` has no `.stdout` yet (expected:
`no kind -1 no name -1` and `use 3 three 4`). Look also at `written_below` and
`unwritable_payload` in `check_consts.nika`. Step 7 needs it.

## Step 7: the parser asks the table for its rows (#6163, and #6161) — written, never compiled

`step-7/apply63.py ROOT` copies the sources into a tree and patches the
command line (`nikaia check --rows FILE`). `step-7/g.nika` is the new
`parser_grammar.nika`. Then copy `step-7/tests/` into
`tests/compiler/tests/` and bless after reading the output. Needs step 3 and
the missing-field commit in the binary that lowers.

* Every rule of an expression leaves exactly one root row, every statement
  one, a block one. A rule that hands back its child unchanged writes none.
* A construct not covered yet writes a row with an open number of parts
  (`ROW_PARTS_OPEN` + roots before it); `rows_bodies` counts them afterwards
  and cuts the list into bodies.
* Still to do: the line in `docs/builder-facts.md`; the check that parses all
  compiler sources through `--rows`; the cost of pushing rows nobody asked
  for, measured against the limit of 1552 M instructions for formatting a
  `.nika` file (now 1494 M).
* Items 1 and 2 of #6163 are covered by `test` blocks in
  `construct_table.nika`: a program test cannot reach the compiler's modules.

Then step 8 (#6164): literals, places, operators, made values, assignments.

## Other work taken over

`handover-adr.md` holds the list of the session that built the rows, types and
owners (#6173, #6174, #6181, #6335, #5662). Also open: #5889, #5900, #5901.
#6292 is done on the branch; it only has to be closed.

## Found on the way, not filed yet

Each needs its probe before it is filed.

* A set returned by a free function and assigned to a field after the struct
  was made: NK1343 (hasher type).
* The prover does not treat a call of a `-> never` function as leaving.
* A type rule with a cast (`source.len() as i64`) cannot be read from another
  file.
* A view of a block-local text put into a longer-living holder is accepted by
  `check`: a soundness gap to confirm first.
* A `-> T[D] from self` on a literal of a ruled type: NK1104.
* A `catch` on a guarded block boxes the caller's error type.
* NK1205 is not raised for a tuple pattern over a `T?` without a `null` arm.
* `a_fn(…) ?? b` over an inlined function gives slower code than a nested
  `if`.
* A copying value of a library kept by a method counts as handed over, so a
  second `reset(to: …)` is refused.
