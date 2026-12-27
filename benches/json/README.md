# A typed JSON read against serde_json

A grammar entry that takes a type
([ADR-grammar-typed-read-v2](../../docs/specification/adr/adr-grammar-typed-read-v2.md))
reads JSON straight into a `Vec[Record]`. This bench counts it against
`serde_json` with a derived reader, and against what a program does without
it, `json::parse` and a conversion by hand (#2498). The tree alone
(`json::Value` against `serde_json::Value`) is counted in
[`benches/game/json`](../game/json).

| program | what it is |
|---|---|
| `serde_json, String`: [`typed_serde_json.rs`](src/bin/typed_serde_json.rs) | `#[derive(Deserialize)]` and `serde_json::from_slice`, every text a `String` of its own; the reference of the last column |
| `serde_json, Cow`: [`typed_serde_json_borrowed.rs`](src/bin/typed_serde_json_borrowed.rs) | the same with `Cow<str>` fields, a text without escapes borrowed from the input, as Nikaia's typed read views it |
| `Json::read[Vec[Record]]`: [`typed.nika`](typed/typed.nika) | a JSON grammar in the program and its entry `read[T]`; the [json package](../../packages/json) has no typed read yet (#604) |
| `json::parse, converted`: [`tree.nika`](tree/tree.nika) | `json::parse` into a `json::Value`, then a function per struct that walks its members |

`Record` has an `i64`, a `String`, an `f64`, a `bool`, a `String?` and a
nested `Vec[Line]`; `Line` has a `String`, an `i64` and an `f64`.

## The table

Nikaia at `fc705f2182` (winnow-grammar `fd0ec50`), 2026-12-27, rustc 1.100.1,
serde_json 1.0.157, serde 1.0.230; an Intel Xeon at 2.30 GHz. Millions of
instructions and thousands of mispredicted branches of a whole run; the last
column is the instructions over those of `serde_json, String`. Fewer is
better; above 1 a program needs more than it. A row `checks off` is the Nikaia
program of the row above built without overflow checks.

| input | program | instructions (M) | mispredicted (K) | / serde_json, String |
|---|---|---:|---:|---:|
| small | serde_json, String | 0.3 | 5.5 | 1.00 |
| small | serde_json, Cow | 0.3 | 5.5 | 0.98 |
| small | Json::read[Vec[Record]] | 0.3 | 6.4 | 1.16 |
| small | Json::read[Vec[Record]], checks off | 0.3 | 6.4 | 1.16 |
| small | json::parse, converted | 0.3 | 5.8 | 1.10 |
| small | json::parse, converted, checks off | 0.3 | 5.9 | 1.10 |
| compact | serde_json, String | 376.2 | 3982.1 | 1.00 |
| compact | serde_json, Cow | 336.2 | 3713.5 | 0.89 |
| compact | Json::read[Vec[Record]] | 753.3 | 4927.9 | 2.00 |
| compact | Json::read[Vec[Record]], checks off | 751.9 | 5182.7 | 2.00 |
| compact | json::parse, converted | 599.1 | 5199.0 | 1.59 |
| compact | json::parse, converted, checks off | 597.9 | 5372.3 | 1.59 |
| pretty | serde_json, String | 317.6 | 3543.0 | 1.00 |
| pretty | serde_json, Cow | 283.8 | 3357.8 | 0.89 |
| pretty | Json::read[Vec[Record]] | 632.7 | 4041.0 | 1.99 |
| pretty | Json::read[Vec[Record]], checks off | 631.6 | 4351.4 | 1.99 |
| pretty | json::parse, converted | 494.9 | 4852.9 | 1.56 |
| pretty | json::parse, converted, checks off | 494.0 | 4872.7 | 1.56 |

| program | tokens |
|---|---:|
| serde_json, String | 377 |
| serde_json, Cow | 427 |
| Json::read[Vec[Record]] | 1006 |
| json::parse, converted | 963 |

The inputs: small 1,052 bytes, compact 10,000,088, pretty 10,000,172. The
grammar is in the typed program's tokens; a program that took it from a
package would not write it.

## Where the typed read is behind

The typed read counts twice `serde_json`'s instructions on the large inputs,
and more than `json::parse` with its conversion. From `callgrind_annotate` of
compact:

* **A struct's members are collected in a list first.** `members[S]` is
  lowered to a list with a tuple per member, holding an `Option` for every
  field of the struct, and a loop over that list then fills the fields. As a
  control, the generated Rust was changed by hand to fold each member straight
  into the fields (an enum per member, no list) and printed the same output:
  545.0 million on compact and 469.1 on pretty, 1.45 and 1.48 times
  `serde_json`, so the list is 28 % of the typed read on compact and 26 % on
  pretty.
* **Strings and keys** are the largest part of the rest. A run is one search
  for `"` and `\`, then a loop over its bytes for a control character, which
  JSON refuses. Written as a character class (`x:any if(...)`) in a rule of
  its own, the run was read a character at a time and the program counted a
  third more (108.8 against 81.5 million on 1 MB of compact).

## How it is measured

```sh
nikaia run benches/json/bench.nika        # the tables, 10 MB
nikaia run benches/json/bench.nika -- 1   # quicker, 1 MB
```

* **Counts, not a clock** ([docs/measuring.md](../../docs/measuring.md)):
  callgrind with `--branch-sim=yes`, conditional and indirect mispredictions
  added, over the whole process.
* **The same output first.** Every program's output is compared byte for byte
  with the first one's before it is counted.
* **Release builds on both sides, the same settings**: `opt-level = 3`,
  link-time optimisation, one codegen unit, glibc linked statically. Nikaia
  keeps the overflow checks it cannot prove away; Rust's release build has
  none.
* **The same work.** Every program reads the file whole and refuses, in the
  fields it reads, what is not JSON or does not fit: a control character, a lone surrogate, a number an `f64` does not
  hold, bytes that are not UTF-8. The converted tree is laxer in two places: a
  member given twice takes the last value, and `1.0` is taken for an `i64`
  (`json::as_i64`); the inputs have neither.

## The output

The programs sum or count every field of every record and print the totals,
and print each record whose `id` is a multiple of 1000 with its lines.

## The inputs

`bench.nika` generates them, so every machine counts the same bytes: a list of
records, compact as a program writes JSON, or pretty with each member on a
line of its own. Every fifth name and some notes carry escapes, a note may be
`null` or left out, every twentieth record has a member the struct has not,
and a record has one to four lines.
