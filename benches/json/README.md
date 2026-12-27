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

Nikaia with #5716 on `3f9e68e8b6` (winnow-grammar `fd0ec50`), 2026-12-27,
rustc 1.100.1, serde_json 1.0.157, serde 1.0.230; an Intel Xeon at 2.30 GHz. Millions of
instructions and thousands of mispredicted branches of a whole run; the last
column is the instructions over those of `serde_json, String`. Fewer is
better; above 1 a program needs more than it. A row `checks off` is the Nikaia
program of the row above built without overflow checks.

| input | program | instructions (M) | mispredicted (K) | / serde_json, String |
|---|---|---:|---:|---:|
| small | serde_json, String | 0.3 | 5.6 | 1.00 |
| small | serde_json, Cow | 0.3 | 5.5 | 0.98 |
| small | Json::read[Vec[Record]] | 0.3 | 6.2 | 1.07 |
| small | Json::read[Vec[Record]], checks off | 0.3 | 6.2 | 1.07 |
| small | json::parse, converted | 0.3 | 6.1 | 1.13 |
| small | json::parse, converted, checks off | 0.3 | 6.2 | 1.13 |
| compact | serde_json, String | 376.2 | 3982.1 | 1.00 |
| compact | serde_json, Cow | 336.2 | 3713.5 | 0.89 |
| compact | Json::read[Vec[Record]] | 542.4 | 4103.5 | 1.44 |
| compact | Json::read[Vec[Record]], checks off | 541.9 | 4158.6 | 1.44 |
| compact | json::parse, converted | 599.1 | 5386.7 | 1.59 |
| compact | json::parse, converted, checks off | 597.9 | 5145.3 | 1.59 |
| pretty | serde_json, String | 317.6 | 3543.0 | 1.00 |
| pretty | serde_json, Cow | 283.8 | 3357.8 | 0.89 |
| pretty | Json::read[Vec[Record]] | 466.7 | 3642.6 | 1.47 |
| pretty | Json::read[Vec[Record]], checks off | 466.3 | 3604.3 | 1.47 |
| pretty | json::parse, converted | 494.9 | 4930.5 | 1.56 |
| pretty | json::parse, converted, checks off | 494.0 | 4682.5 | 1.56 |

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

The typed read counts about one and a half times `serde_json`'s instructions
on the large inputs, and less than `json::parse` with its conversion. From
`callgrind_annotate` of compact:

* **Strings and keys** are the largest part. A run is one search for `"` and
  `\`, then a loop over its bytes for a control character, which JSON refuses. Written as a character class (`x:any if(...)`) in a rule of
  its own, the run was read a character at a time and the program counted a
  third more (108.8 against 81.5 million on 1 MB of compact).

A struct's members were collected in a list before its fields were filled, a
tuple per member with an `Option` for every field; they go straight into the
fields' slots since #5716. With the list the typed read counted 753.3 million
on compact and 632.7 on pretty.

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
