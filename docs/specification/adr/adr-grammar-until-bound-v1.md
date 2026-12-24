# ADR-grammar-until-bound-v1: A Field's Bound Is Written Where the Field Is - `until(t; max: n)` and `until(t; keep: n)`

**Status:** Accepted
**Date:** December 21, 2026 (owner: both behaviours live in `until`, as two options; no `@stream(resync:)`)
**Answers:** Does a stream grammar read on past an item longer than its cap?
([#4528](https://github.com/Nikaia-Foundation/Nikaia/issues/4528)); how a
grammar says what a field too long for it is
**Supersedes / Related:** [ADR-grammar-typed-read-v2](adr-grammar-typed-read-v2.md) D15
(`item_cap:`, the bound a stream holds, which stays); [ADR-grammar-syntax-v1](adr-grammar-syntax-v1.md)
D12 (Subject ; Config: options by name after `;`), D3 (a bound `{n,m}` is an
`i64`); [ADR-byte-lines-v1](adr-byte-lines-v1.md) D3 (a line too long is cut, not
lost); [ADR-http-server-v1](adr-http-server-v1.md) D2 (the names of limits); winnow-grammar ADR 31
(the backend's `until(t; max: n)` and `until(t; keep: n)`, pinned at its main
`40f67e9`)

## 1. Question

**When a field of a stream is longer than what the program wants to hold,
who says what happens, and where?**

A VCF file may hold a `#CHROM` line of 300 MiB. `nikaia-vcf` counts its
samples from its first 256 MiB and reads on; a `@stream` grammar either
raised `item_cap:` until the line fit, or stopped. The question as filed
(#4528) offered a recovery point on the entry, `@stream(resync: "\n")`. The
owner turned it down: the grammar should say what it wants of a field where
the field is, so a rule's memory is a number that can be read off the rule,
and the scan of a field stays the fast one.

## 2. Decision

### D1 — `until` takes one option after its `;`.

* **`until(t; max: n)`** is a condition on the field. More than `n` bytes
  before `t` is no match, and the choice tries its next alternative. At most
  `n` bytes yield the field as `until(t)` does. A field that fits costs one
  compare of a length.
* **`until(t; keep: n)`** always matches and yields the field's first `n`
  bytes (over text, cut before a character the `n`th byte would split). The
  rest up to `t` is consumed; in a stream it is dropped as it arrives,
  unbuffered, so a field longer than memory costs its head and one block.

Whether a field was cut is said by the alternative it stands in, not by a
flag:

```nika
const CAP: i64 = 256 * 1048576

grammar Vcf {
	@stream entry rule lines -> Line = line*
	rule line -> Line =
		r:record -> { r }
		| h:bytes(until("\n"; keep: CAP)) => "\n" -> { Line::Long(h) }
}
```

### D2 — The bound is an `i64` known when the grammar is compiled.

A number, a `const`, an expression of them. A rule's memory is then a number the compiler
reads off the rule, which is what the owner asked the option for. A bound
known only at run time is refused (`NK1400`), as is `keep:` below 1 (it would
keep nothing, and a field kept with nothing of it is a field skipped) and
`max:` below 0. One option, `max:` or `keep:`; both, another name, or an
option on another built-in is `NK1109`.

### D3 — In a stream, a `keep:` stands at a cut.

In a grammar with a `@stream` entry, a `keep:` stands behind a cut
`=>` in its sequence or right before one, and the rule that ends in it is
called behind or before one. A dropped part is gone: a failure after it that
went back and tried another alternative would read the field without those
bytes. The backend refuses the grammar otherwise (winnow-grammar ADR 31),
and the compiler reports its message at the pattern.

### D4 — `item_cap:` stays.

It stays as the bound of what a stream holds for a grammar
that says neither.

### D5 — Names.

`max:` and `keep:` are not resource limits, which ADR-http-server-v1 D2
names `…_cap`. They say what the input is: a field longer than `max` is not
this field, a field is its first `keep` bytes. They change what a grammar
matches and yields, as `{n,m}` does, so they take the words of a condition.

## 3. Consequences

* `benches/vcf/grammar.nika` counts a 300 MiB `#CHROM` line from its head,
  as `nikaia-vcf` does.
* A field that fits pays one compare; a grammar without the options pays
  nothing (winnow-grammar #93 measured it).
* Tests: `a_field_over_its_until_max_falls_to_the_next_alternative`,
  `an_until_keep_in_a_stream_keeps_the_head_of_a_long_item`,
  `an_until_bound_is_a_constant_of_one_kind`.

## 4. What this does not decide

* A bound on another built-in (`text(p)`, a repetition): none is needed yet.
* A typed error for an item past `item_cap:` that lets the walk read on
  (#4528's option B): turned down; a grammar that wants to read on says so
  with `keep:`.
