# The yaml package against serde_yaml and saphyr

The [yaml package](../../packages/yaml) (ADR-yaml-1) is counted here against
the tuned Rust YAML libraries, at three levels:

| comparison | Nikaia | Rust |
|---|---|---|
| the event stream | [`events.nika`](events/events.nika): a `for` over `yaml::Yaml::events` | [`events_libyaml.rs`](src/bin/events_libyaml.rs): `unsafe-libyaml` 0.2, serde_yaml 0.9's parser (libyaml translated to Rust), through its C API; [`events_saphyr.rs`](src/bin/events_saphyr.rs): `saphyr-parser` 0.0.6, the maintained successor of yaml-rust |
| the tree | [`load.nika`](load/load.nika): `yaml::load` | [`load_serde_yaml.rs`](src/bin/load_serde_yaml.rs): `serde_yaml::Value`, one per document; [`load_saphyr.rs`](src/bin/load_saphyr.rs): `saphyr::Yaml::load_from_str` |
| typed records | [`facade/src/main.rs`](facade/src/main.rs): `#[derive(Deserialize)]` through `nikaia_yaml::from_str`, the package's serde_yaml facade (#1439) | [`typed_serde_yaml.rs`](src/bin/typed_serde_yaml.rs): the same program over `serde_yaml::from_str` |

## The table

This table is the record of the run below; the [performance page](https://nikaia-lang.org/research/performance/) shows the daily count.

Nikaia at `10d49ea8e3` (winnow-grammar `f148143`), 2026-12-22, rustc 1.100.1,
serde_yaml 0.9.34 over unsafe-libyaml 0.2.11, saphyr and saphyr-parser
0.0.6; an Intel Xeon at 2.30 GHz; large input 10 MB. Millions of
instructions and of mispredicted branches; the last column is the
instructions over those of the fastest Rust program of the row's input.
Fewer instructions is better; below 1 Nikaia needs fewer. A row `checks off`
is the Nikaia program of the row above built without overflow checks.

| input | program | instructions (M) | mispredicted (M) | instructions / fastest Rust |
|---|---|---:|---:|---:|
| small | yaml::events | 0.4 | 0.0 | 0.89 |
| small | yaml::events, checks off | 0.4 | 0.0 | 0.89 |
| small | unsafe-libyaml | 0.5 | 0.0 | 1.13 |
| small | saphyr-parser | 0.4 | 0.0 | 1.00 |
| large | yaml::events | 1978.7 | 10.5 | 0.66 |
| large | yaml::events, checks off | 1975.2 | 12.9 | 0.66 |
| large | unsafe-libyaml | 3515.1 | 22.1 | 1.17 |
| large | saphyr-parser | 3012.2 | 20.9 | 1.00 |
| deep | yaml::events | 56.4 | 0.1 | 0.70 |
| deep | yaml::events, checks off | 56.4 | 0.1 | 0.70 |
| deep | unsafe-libyaml | 188.1 | 0.3 | 2.34 |
| deep | saphyr-parser | 80.2 | 0.2 | 1.00 |
| scalars | yaml::events | 85.2 | 0.3 | 0.55 |
| scalars | yaml::events, checks off | 85.1 | 0.3 | 0.55 |
| scalars | unsafe-libyaml | 370.4 | 0.3 | 2.38 |
| scalars | saphyr-parser | 155.3 | 0.2 | 1.00 |
| suite | yaml::events | 4.4 | 0.1 | 0.87 |
| suite | yaml::events, checks off | 4.4 | 0.1 | 0.87 |
| suite | unsafe-libyaml | 6.3 | 0.1 | 1.25 |
| suite | saphyr-parser | 5.1 | 0.1 | 1.00 |
| small | yaml::load | 0.5 | 0.0 | 0.87 |
| small | yaml::load, checks off | 0.5 | 0.0 | 0.87 |
| small | serde_yaml::Value | 0.7 | 0.0 | 1.26 |
| small | saphyr::Yaml | 0.5 | 0.0 | 1.00 |
| large | yaml::load | 2987.6 | 20.0 | 0.75 |
| large | yaml::load, checks off | 2961.7 | 20.3 | 0.74 |
| large | serde_yaml::Value | 5701.1 | 38.6 | 1.42 |
| large | saphyr::Yaml | 4005.2 | 30.7 | 1.00 |
| deep | yaml::load | 72.6 | 0.1 | 0.61 |
| deep | yaml::load, checks off | 72.1 | 0.1 | 0.61 |
| deep | serde_yaml::Value | 236.3 | 0.4 | 2.00 |
| deep | saphyr::Yaml | 118.3 | 0.3 | 1.00 |
| scalars | yaml::load | 88.9 | 0.3 | 0.61 |
| scalars | yaml::load, checks off | 88.8 | 0.3 | 0.61 |
| scalars | serde_yaml::Value | 362.9 | 0.4 | 2.48 |
| scalars | saphyr::Yaml | 146.2 | 0.4 | 1.00 |
| suite | yaml::load | 4.6 | 0.1 | 0.81 |
| suite | yaml::load, checks off | 4.6 | 0.1 | 0.80 |
| suite | serde_yaml::Value | 8.4 | 0.1 | 1.48 |
| suite | saphyr::Yaml | 5.7 | 0.1 | 1.00 |
| large | nikaia_yaml::from_str | 3225.7 | 23.0 | 0.80 |
| large | serde_yaml::from_str | 4049.8 | 30.2 | 1.00 |

| program | tokens |
|---|---:|
| yaml::events | 569 |
| unsafe-libyaml | 1012 |
| saphyr-parser | 616 |
| yaml::load | 441 |
| serde_yaml::Value | 544 |
| saphyr::Yaml | 554 |
| nikaia_yaml::from_str | 265 |
| serde_yaml::from_str | 265 |

The inputs: small 798 bytes, large 10,000,207, deep 1,008,472, scalars
2,002,237; of the suite's 402 cases, 229 for the events and 241 for the trees
(the others one program refuses, or the programs read differently: the
package's conformance is `packages/yaml/tests`, not this table).

## Where yaml is behind

Both programs are ahead of saphyr's on every input, and of libyaml and
serde_yaml: the events 0.55 to 0.89 times saphyr-parser, the trees 0.61
to 0.87 times saphyr::Yaml, typed records 0.80 times serde_yaml (#3340).
The overflow checks the default build keeps cost at most 0.9 % (load
large). Small is the closest, since much of it is the start both sides
share: of the 386,367 instructions of events small, against
saphyr-parser's 435,580, and of the 457,058 of load small, against
saphyr's 523,831, 136,970 are glibc reading its tunables from the
environment (`__tunables_init`). The program itself counts 158.0 thousand
in the events program's `main` against 209.5, and 228.7 thousand in the
load program's against 297.2.

The load program appends each node to its output, as the Rust
programs do; at `90b55b9e` it still built an escaped `String` and an
f-string per scalar, 39 thousand of small (715,430 to 676,298 alone,
callgrind without branch simulation) and 455 million of large. The
events program appends each event to its output, as the Rust programs
do; until `6a21c8f5` it built a `String` per event, a fifth of large.
#1548 asks for at most 1.5 times saphyr-parser on the events; its causes,
from `callgrind_annotate` of `events.off`, checks off:

* **Events copied once per level**: fixed (#1548). `walk` appends to one
  `Vec[Event]` instead of returning one per node; deep went from 5.4 to 2.5
  times.
* **Properties tried twice**: fixed (#1548). `Props` is read once and the
  alternatives after it share the read; large went from 2.5 to 2.2 times.
* **The directives cloned at each rule**: fixed (#1560). A rule value is
  lent (ADR-grammar-actions-v1 D7) and lowered as `&Vec<Dir>`, so no rule
  value is cloned per call (the clone was 4 % of large).
* **Input copied per character**: fixed (#1981). The scalar readers read
  `s.bytes` and `.scalars` in place and copy a run once, as a slice.
* **Per character in the grammar**: fixed (#1548). `PlainMore` takes a run
  of plain characters as one guarded repetition (#1561); scalars went from
  282.8 to 278.3 million.
* **Quoted scalars read per character**: fixed (#2418). A single- or
  double-quoted scalar's run up to its quote, a backslash or a line break is
  `(not("'") not("\n") any)+`, which winnow-grammar reads as one search for
  those bytes (`rt::FindBytes2`/`3`, memchr's AVX2 searcher); scalars went
  from 210.8 to 125.0 million, large from 4,395 to 4,351.
* **Scalar runs checked as UTF-8 twice**: fixed (#2453). `block` and
  `fold` copy a run of the checked input at text positions (`between`,
  ADR-text-positions-v3 D3/D4) instead of cutting its bytes back into text; scalars went
  from 125.0 to 122.0 million, large from 4,351 to 4,343. The `from_utf8`
  left is the grammar's text captures over `Bytes`, checked by
  ADR-grammar-input-v1 D2.
* **A plain scalar read per word**: open. It ends at a space, a tab, `\r`,
  a line break or `:` (in flow also `,[]{}`), more bytes than the search
  takes (three), and a search up to `:`, `#` or a line break would take in
  the blanks before a comment or a line's end, which no grammar form gives
  back; `parse_Plain` is 10 % of large. Comments are already one search
  (`until("\n" | eof)`), and an indentation is a run of spaces, which a
  search for bytes cannot end.
* **A plain scalar's run decoded one character at a time**: built, the
  target not reached (#3193). A lexical rule's guarded run
  `(x:any if(c))+` is lowered to its first character as written, then a
  scan the lowering writes (`__nikaia_scan_*`, an `extern rule`) that
  tests each byte below 0x80 as the character it is and decodes only the
  others, then the character that ends the run as written, so a run fails
  and refuses a byte that is not UTF-8 as before. Checks off, millions,
  outputs identical: events large 3,648.7 to 3,602.1, scalars 115.7 to
  114.5, suite 72.0 to 71.9, small 0.80 to 0.79, deep 78.40 to 78.50;
  load large 4,691.7 to 4,645.1, scalars 118.4 to 117.2, suite 72.98 to
  72.88, small 0.90 to 0.88, deep 102.26 to 102.36. Deep's keys are one to
  three characters, where the scan's call costs more than the characters
  it saves. On large, `Plain` over bytes went from 752.6 to 706.0
  inclusive (`rt::expected` 186.6 to 126.6, the scan 63.6); without its
  action's `resolve` (107.2) it is 598.8, against saphyr-parser's
  `fetch_plain_scalar` at 426. The characters were not most of it: the
  rest is the steps per scalar, `PlainMore`'s four alternatives tried
  after each word and the multi-line one reading the next line's
  indentation before its `if(m > n)` refuses it.
* **A plain scalar's word ended by four alternatives**: fixed (#3243).
  `PlainMore` tried the run of characters (`any`, so no first byte to
  skip it by) after every word, and its multi-line alternative read the
  next line's spaces twice, as `Empty*` and as `count(" ")`: on large
  512,764 counted runs of spaces for 256,382 line ends. Now each
  alternative of `PlainMore` carries the run after its separator
  (`PlainRun`), so the byte that ended a word picks the arm (`:`, a space
  or tab, a line break) or none; a line break counts the next line's
  spaces once (`PlainIndent`), and only a tab or a line break after them
  looks for blank lines. Checks off, callgrind, millions, outputs and
  error messages identical, base `91380593`: events small 0.601 to
  0.599, large 2,144.1 to 2,063.5, deep 59.06 to 58.63, scalars 90.37
  to 89.10, the suite (all 402 `in.yaml`) 36.74 to 35.70; load small
  0.716 to 0.710, large 3,620.0 to 3,551.9, deep 81.60 to 81.29,
  scalars 93.96 to 92.97, suite 45.78 to 44.58 (2026-12-14). `Plain` on
  large, inclusive, went from 499.2 to 418.6 (the run 153.1, of it the
  scan 66.1; the counted spaces 36.7 to 12.8), against saphyr-parser's
  `fetch_plain_scalar` at 425.7 of its own (896.0 inclusive). Deep is
  below its count before the scan (#3193 added 0.11 there, this takes
  0.43 off).
* **Edge tracking of the `@stream` entry**: fixed (#2281, winnow-grammar
  `0612989`). Large went from 7,874 to 5,887 million, deep from 340 to 186.
* **A line's spaces scanned three times between nodes**: fixed (#1548).
  `Blanks` scans them once; deep went from 185.7 to 164.1 million.
* **The text of every flow entry checked as UTF-8**: open, 8 % of deep.
  `FlowItem` takes `text(..)` of each entry only to check that a key stays
  on one line, and over a `Bytes` input the text is checked (ADR-grammar-input-v1
  D2), so a sequence 120 deep checks its inner levels 120 times. `bytes(..)`,
  unchecked, would do, but binds no name inside it (Part II 10, the grammar
  table), and the entry's node is needed; with the text not taken, deep
  counts 129.0 million (1.59 times).
* **The indentation counted twice**: fixed (#2411). Below a line's end,
  `Indentation` reads the blank lines and the next line's spaces in one
  fold and hands the count to `BlockAt`; deep went from 130.0 to 121.2
  million.
* **Implicit keys read twice**: fixed (#3191). `MapLevel` peeked a whole
  `key:` to see a mapping begin and `MapEntry` read the key again; now
  `MapFirst` reads the first entry where the mapping is detected, and a
  line without a `:` is passed over by one search instead of a key read
  (a block node that is a plain scalar was read as a key first). On large
  `parse_Key` runs 440,978 times, once per implicit entry, and `Plain`
  920,048 times, once per plain scalar (550,856 and 1,029,926 before).
  Checks off, millions: events large 3,837.9 to 3,648.7, deep 113.7 to
  78.4, scalars 121.8 to 115.7, small 0.82 to 0.80, the suite's 402 cases
  82.3 to 72.2; load large 4,880.9 to 4,691.7, deep 137.6 to 102.2,
  scalars 124.5 to 118.4. The rest of the search is the engine's
  `scan_to_bytes` (7.3 million on large).
* **Every plain scalar resolved while it is parsed**: fixed (#3196). `Plain`
  keeps a scalar with no core tag as a string, and `documents` resolves it
  by the core schema in the walk that checks the tags (`settled`), so the
  events resolve none and the tree each plain scalar once, as before
  (`is_int` reached 883,422 times on large either way). Checks off,
  callgrind, millions, outputs identical: events large 2,314.3 to 2,225.7,
  deep 62.83 to 61.92, scalars 93.24 to 93.17, small 0.629 to 0.625; load
  large 3,874.0 to 3,862.0, deep 87.29 to 87.24, scalars 96.008 to 96.008,
  small 0.749 to 0.748 (`events` and `load` of this directory, built with
  `opt-level = 3`, LTO, one codegen unit, 2026-12-12, on `ea323aa9`).
* **A second walk over every node to check the tags**: fixed (#3194).
  `load` checks each scalar against its core tag and resolves a plain one
  in the walk it makes anyway (`Loader::resolved`), so `tags_fit`, which
  `documents`, `parse` and `read` keep, is no longer called (on large
  before: 103.5 million in its own body, the core-schema resolution
  inlined into it, which `load` still does). The events program, through
  `Yaml::events`, never called it. Checks off, callgrind, millions, outputs
  identical: load large 3,861.9 to 3,809.2, deep 87.24 to 85.82, scalars
  95.94 to 95.84, small 0.748 to 0.745; events large 2,225.66 to 2,225.66
  (293 fewer), deep, scalars and small 41 fewer each (2026-12-12, on
  `16688fe2`, built as above).
* **Arms called where their first byte does not stand**: fixed (#3192,
  winnow-grammar `9562bd0`). The engine tests the next byte against an
  arm's first bytes before calling it; a capture (`text(p)`, `bytes(p)`,
  `intern(p)`) had no set, so `Props` (`s:text(TagForm)` under it) was
  called before every key and node. On large `Props` runs 733 times, once
  per node with properties (551,589 before), its own cost 42.4 to 0.1
  million; `Double` 36,626 times, once per line with a `"`. Checks off,
  callgrind, millions, outputs identical: events large 2,223.1 to 2,153.7,
  deep 61.97 to 59.34, scalars 92.98 to 92.84, small 0.623 to 0.621; load
  large 3,779.9 to 3,660.5, deep 85.31 to 82.85, scalars 95.17 to 94.80,
  small 0.743 to 0.738 (built as above, 2026-12-12, on `6c18b973`, pin
  `b9026e3` to `9562bd0`).
* **The engine's alternatives**: the choices of `FlowItem` and `FlowAny` and
  `winnow_grammar::rt::expected` are 15 % of deep.
* **Allocation and the UTF-8 check of slices**: `malloc` and `free` are
  about 11 % of deep. The tree and the events view the input; what copies
  per scalar is `text()`, a published result still kept to one kind (its mixed
  result, ADR-text-representation-v2 D22, is built by #3162),
  into `Event.text` (626,307 calls of `malloc` from `fold` on large). A
  mapping key's text is a view where nothing is folded (#2417; load large
  4,986 to 4,846 million); the scalar readers cut at text positions
  (#2453), so the UTF-8 check left (`from_utf8`, 2.3 % of large) is the
  grammar's text captures over `Bytes` (ADR-grammar-input-v1 D2).
* **The streaming entry itself**: fixed (#2708). `for e in
  yaml::Yaml::events(input)` runs its body inside the parse, with no thread,
  and its events view the input. Printing each event of deep with
  `yaml::event_line` counts 84.3 million, against 88.9 through `documents`
  and `events`; it was 188.8 against 157.7 while the parse ran on a thread
  and handed over owned events (2026-11-22); the other fixes above lowered
  both since. Checks off, callgrind, built as above, outputs identical
  (2026-12-28, on `bb75d508b3`).

The typed row is the tree row: `nikaia_yaml::from_str` counts 4,466 million
against `yaml::load`'s 4,986 million on the same input, checks off, so the
gap is the parser's.

## How it is measured

```sh
nikaia run benches/yaml/bench.nika          # the table above, large input 10 MB
nikaia run benches/yaml/bench.nika -- 1     # quicker: every input a tenth
```

[`bench.nika`](bench.nika) generates the inputs into `target/yaml-bench`,
builds every program, checks the outputs and counts them, and prints the
table. It needs `valgrind`. The compiler is `$NIKAIA`, else the `nikaia` on
the path, else a release build of the repository's own.

* **Counts, not a clock** (`docs/measuring.md`): instructions and mispredicted
  branches (conditional and indirect), counted by callgrind with
  `--branch-sim=yes` over the whole process, reading the file included.
* **The same output first.** Every program of a comparison, at both settings,
  prints byte for byte what the first one prints before anything is counted.
  The event programs print the yaml-test-suite's event lines with what
  `saphyr-parser` cannot report left out: no `{}` / `[]` after a flow
  collection's start and no `...` after a document's end; an anchor is
  numbered in the order it is defined (`&1`, `=ALI *1`), since `saphyr-parser`
  reports numbers, not names. The tree programs print a canonical dump, one
  line per node: `{` `}` around a mapping (keys and values in turn), `[` `]`
  around a sequence, `~`, `true` / `false`, `#` and an integer, `%` and a
  float, `"` and a string; aliases resolved. In both, `\`, a line break, a tab
  and a carriage return are escaped.
* **Release builds on both sides, the same settings**: `opt-level = 3`,
  **link-time optimisation on** (`lto = true`), one codegen unit, no
  incremental build ([`Cargo.toml`](Cargo.toml), [`facade/Cargo.toml`](facade/Cargo.toml),
  and the `[build.x86_64-linux]` table `bench.nika` writes for the Nikaia
  projects, which build the package with the program). The Nikaia programs
  are built with the default `optimization` keys.
* **Each side built as its users build it**, as `game` measures. The rows
  `yaml::events` and `yaml::load` are Nikaia's default build: it keeps the
  overflow checks the compiler cannot prove and drops the ones it proves
  (ADR-prover-checks-v2 D11). The rows labelled `checks off` are the same
  programs built with `RUSTFLAGS="-C overflow-checks=off"`. The Rust programs
  are Cargo's release default, which has no overflow checks; so is
  `nikaia_yaml::from_str`, a Rust program that Cargo builds with the package
  as a crate, so it has one row.
* **glibc linked statically on both sides**: a Nikaia program links it so
  ([ADR-static-link-v1](../../docs/specification/adr/adr-static-link-v1.md)),
  the Rust programs with `RUSTFLAGS="-C target-feature=+crt-static"`, and
  neither side pays the dynamic loader.
* **Each program a binary of its own**; the Rust programs are one crate with a
  workspace of its own, so its dependencies stay out of the repository's
  `Cargo.lock`.
* **Length in tokens** by [`scripts/tokens.nika`](../../scripts/tokens.nika),
  each file whole. The typed programs are the same Rust file over two crates.

## The inputs

Generated by `bench.nika`, none checked in:

| input | what it is |
|---|---|
| small | a service configuration of about 1 KB: nested block mappings, a flow sequence, an anchor and its alias, quoted strings, a literal and a folded block |
| large | records (`- id: …`) of block and flow mappings and sequences, a folded note each, every 50th an anchor the next aliases; 10 MB. The typed comparison reads it into `Vec<Record>` |
| deep | items of block mappings 100 deep and flow sequences 120 deep, under the parsers' depth limit of 128; a tenth of `large` |
| scalars | long scalars of every style: literal and folded blocks, double-quoted with escapes, single-quoted, plain over several lines; a fifth of `large` |
| suite | the vendored yaml-test-suite (`packages/yaml/tests/suite`), every case all programs of a comparison read the same way and none refuses, read by one process |
