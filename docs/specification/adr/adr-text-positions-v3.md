# ADR-text-positions-v3: A Position in a Text Is a `text::Pos`, Not a Number; a Text Is Cut by Name and a Position Moves Only in a Named Unit

**Status:** Accepted
**Date:** October 20, 2026; D7 amended November 28, 2026 (owner, #1934); D9 and D8's reach, November 29, 2026 (supervisor, #2523); D10, December 4, 2026 (owner, #3165); D11, December 5, 2026 (owner, #3168)
**History:** the records this one replaces (text-positions-v2, text-positions-v1, and the record before them) are archived in [`docs/history/adr`](../../history/adr/README.md), with their decisions under the same numbers; read it only for how the decision was reached
**Answers:** [#743](https://github.com/Nikaia-Foundation/Nikaia/issues/743),
how a text is cut at a position a program computes - a scanner's loop, a
match's end, a number of characters after it;
[#2523](https://github.com/Nikaia-Foundation/Nikaia/issues/2523), what keeps a
position valid when its text changes;
[#3165](https://github.com/Nikaia-Foundation/Nikaia/issues/3165), which text
parameter a position parameter belongs to;
[#3168](https://github.com/Nikaia-Foundation/Nikaia/issues/3168), how a
position is read as a number where its text has no name, as in a grammar's
action
**Replaces:** [ADR-320](adr-320.md) D5 (a position the text hands out cuts it,
kept by where the number came from) and D6's text half (`find` on text gives an
`i64?`)
**Related:** ADR-320 D1, D3, D4 (a text is UTF-8 and read through a view that
names its unit), Part I 6.6 (a view keeps the sources it points into), Part II
(a grammar's `here` and `span`), [ADR-364](adr-364.md) (`split_once`),
[ADR-views-v5](adr-views-v5.md) D32 (the source of what a `mut` parameter
receives, inferred, and `from`)

## 1. Question

```nika
let mut k = 0
while k < t.bytes.len() {
    let e = t.find("\n"; from: k) ?? return
    let row = t[k..<e]                         // NK1214: `k` came through the loop
    k = e + "\n".len()
}

let e = t.find("\n") ?? return
let k = e + "xy".len()                         // accepted: any literal, even `-`
```

A text position was an `i64`, and the compiler followed where each number came
from to decide whether it may cut. It lost the trail through a `mut` local, so
the loop every hand-written scanner has was refused. It also accepted a
position moved by any literal's length, forwards or backwards, so a cut it let
through could still fall inside a scalar and stop the program. A trail of
numbers either refuses too much or proves too little; a type says what a
position is.

## 2. How others do it

| | a position | moved by | belongs to |
|---|---|---|---|
| Rust | `usize` bytes | any arithmetic; a cut checks both ends at run time | nothing |
| Go, Zig | `int`/`usize` bytes | any arithmetic, unchecked | nothing |
| Python, Java | an `int` of scalars or of UTF-16 units | any arithmetic | nothing |
| Swift | `String.Index`, opaque | `index(_:offsetBy:)`, in characters; the views share it | nothing: an index of another string traps at run time or reads the wrong place |
| regex libraries | a match with `start` and `end` | - | the searched text, by convention |

## 3. Decision

### D1 — A position in a text is a `text::Pos`: a boundary in exactly one text.

A `Pos` stands between two scalars of one text, or at either end. It comes from
that text and nowhere else: `t.start()`, `t.end()`, a match (D2), a move (D4),
a grammar run over the text (D7). No number becomes a `Pos`, and a `Pos` takes
no arithmetic. Two positions of one text compare (`<`, `==`); a position takes
the place of `from:` in a search. A number is reached through a view:
`t.before(p).bytes.len()` is the byte offset, `t.before(p).scalars.count()`
the scalar count; `p.bytes()` and `p.scalars()` read the same numbers
without naming the text (D11). Below the language a `Pos` is a byte offset, a machine word.

### D2 — `find` and `rfind` on text give a `text::Match`.

`t.find(needle; from: Pos) -> text::Match?` and `t.rfind(needle) ->
text::Match?`. A match has `start` and `end`, both positions of `t`, and
`m.text()`, the matched text. The end of a match is where a scanner goes on, so
no program writes the needle's length again. A search in `Bytes` and in
`t.bytes` still gives an `i64?`: a byte offset is all a byte run has.

### D3 — A text is cut by name, at its own positions.

`t.before(p)`, `t.after(p)` and `t.between(p, q)` are the text up to `p`, from
`p`, and from `p` up to `q`; `t.split_at(p)` is the first two at once. Each is a
view of `t`. A text takes no `[…]`: brackets count elements, and a boundary is
not one, so neither `..` nor `..<` means anything for it. `between` with `q`
before `p` stops the program. `Bytes` and lists keep `[a..<b]` with numbers.

### D4 — A position moves only in a unit it names.

`p.forward(scalars: n)`, `p.forward(graphemes: n)` and `p.forward(bytes: n)`,
and `back` with the same options, give a `Pos?` of the same text: `null` past
either end, and for `bytes:` also inside a scalar. Exactly one option is
written (`NK1285`). A move in scalars walks `n` scalars, one in graphemes
segments the text, one in bytes is an addition and a test of one byte.

### D5 — The compiler knows which text a position belongs to; a position of another text does not cut.

A `Pos` carries sources as a view does (Part I 6.6): the text it was taken
from, through parameters, results and branches. A cut, a move or a search with a
position whose source is not that text is refused (`NK1214`), and so is one
whose text is chosen at run time (`ref(a | b)`). Nothing is checked at run
time for it: a check would find a boundary inside a scalar, never a position of
the wrong text, and that cut reads the wrong place without stopping. A
position of `row = t.between(k, e)` belongs to `row`, not to `t`.

### D6 — A position is kept in a `text::Cursor`, not in a field.

A field of type `text::Pos` is refused (`NK1284`): each field keeps its own
sources (Part I 6.6), so nothing ties a position to the text field beside it.
A scanner that keeps its place holds a `text::Cursor`, a text and a position in
it. `text::Cursor(t)` stands at `t.start()`; `c.at()` is that position and
`c.go(p)` sets it to a position of the same text; `c.until(needle)` is the text
from `at` to the next `needle`, moving past it, or `null` without moving where
none follows; `c.take(n)` is the next `n` bytes, moving past them, or `null`
without moving past the end or inside a scalar, one test of the boundary for
both ends; `c.rest()` is the text from `at`; `c.text()` the whole text.

### D7 — A grammar over text hands out positions of its input.

Where a grammar's input is text, `here` is a `text::Pos` and `span(p)` a
`text::Match` of that input. Over `Bytes` they stay `u32` offsets, except in a
grammar marked `@text`, which checks its `Bytes` input once and then cuts it as
text (ADR-grammar-input-v1 D14).

### D8 — A cut at proven positions is not checked at run time.

Both ends of `before`, `after`, `between` and `split_at` are positions of the
text by D1 and D5, so the cut is the slice and nothing else. A move that can
fail returns `null` and is where the test is.

Every cut the compiler accepts is such a cut: by D5 and D9 a position used in a
cut is one of that text, and the text has not changed since the position was
taken. So no cut at positions keeps a boundary check.

### D9 — While a position is used, its text stays as it was.

```nika
let mut t = read_line()
let m = t.find(";") ?? return
t.push_str("ä")                // NK2305: `m` is a position of `t` and is used below
println(t.after(m.end))

t = other                      // allowed: the old text lives on while `m` is used
println(t.after(m.end))        // NK1214: `m.end` is a position of the old text
```

A position carries its text's sources as a view does (D5), so Part I 6.6's
rule for a view holds for it unchanged. Changing the text in place, handing it
to a `keep` or `mut` parameter, or moving it into a place that must own its
text, while a position of it is still used, is refused with `NK2305` at the
change. Giving the text up is allowed as for a view: the variable may be
assigned a new value, and the old text moves into the anchor of what holds the
position. The position is then one of that old text, not of the variable's new
value, and a cut of the new value with it is a cut with a position of another
text, `NK1214` (D5).

**Why.** D5 makes a position follow its text as a view follows its source,
and Part I 6.6 already says what a view's source may not do while the view is
used. A position that held its text in a weaker way would need the run-time
check D8 removes, at every cut, for a change no program here makes.

**Rejected:** dropping the check only where the compiler sees the text
unchanged between the position and the cut, and keeping it elsewhere (option
(b) of #2523). It would leave a check at every cut the compiler cannot see
through, and a program that changed its text under a position would still
read a boundary of another text, which a check finds only where that boundary
falls inside a scalar.

Decided by the supervisor as following from D5 and Part I 6.6 under the
language principles (`docs/supervisor.md`, *Language decisions*).

### D10 — A position parameter belongs to the text parameter its body uses it with; where the body leaves that open among several, the signature says `from`.

A `text::Pos` or `text::Match` parameter belongs to the text parameter the body
uses it with: a cut of that text at it, a search in that text from it, a
comparison with a position of that text, or a call that the callee's own
answer ties to that text. With one text parameter it is that one. A result
position takes the text of the position it was moved from.

Where the body uses it with none of them and the function has several text
parameters, the body says nothing the compiler could go by:

```nika
fn two(a: String, b: String, p: text::Pos from a) -> text::Pos? {
	return p.forward(scalars: 1)
}
```

There the parameter is written `p: text::Pos from a`, the spelling
[ADR-views-v5](adr-views-v5.md) D32 gives a source that cannot be read off a
function. Without it the function is refused with `NK1214`, whose help writes
the line with each text parameter to choose from. A written `from` is held to:
a use of the position with another text is `NK1214`, and a call hands it a
position of the text its argument for `a` is. Where the body does tie it to a
text, `from` is not written, as D32 has it for a view.

The source is decided from the function alone, before its callers exist, so
a published function's ledger carries it (ADR-037 D8), and a caller is checked
against it.

**Why `from` with a body here and not in D32.** A view that a body puts
somewhere is always made from its source in that body, so the body names it.
A position can be moved, compared with nothing and handed back, and a move
names no text: `p.forward(scalars: 1)` reads its own text, which the body does
not mention.

**Rejected:** reading the text off the call sites (a published function is
decided before its callers, and one called once with `a` and once with `b`
would have no answer); `from` on every position parameter (most bodies already
say it, the general case would pay for the special one); a new annotation
(`p: text::Pos(of: a)`), refused for the same reason as in section 4: `from`
already exists.

Decided by the owner, December 4, 2026, on the supervisor's recommendation.

### D11 — A position reads as a number in a unit it names: `p.bytes()`, `p.scalars()`.

```nika
grammar G {
	entry rule a -> Node = x:here "ab" -> { Node { start: x.bytes() as u32 } }
}
// G::a("ab"), or a `@text` grammar over Bytes (ADR-grammar-input-v1 D14)
```

`p.bytes()` is the number of bytes from the start of `p`'s text up to `p`,
`p.scalars()` the number of scalars, both `i64` as every length is. They are
`t.before(p).bytes.len()` and `t.before(p).scalars.count()` for the text `t`
the position belongs to, written where that text has no name: in a grammar's
action, where `here` is a position of an input the action does not see
(D7), or in a function handed only a position to report.

The way back does not exist. No number becomes a position (D1), so a number
read here cuts nothing and moves nothing; it goes into a field, a message or
a comparison of numbers. `bytes()` costs nothing, a position being a byte
offset below the language; `scalars()` counts the scalars before `p`, one pass
over them, and says so in its documentation.

**Why.** A grammar over text hands out positions (D7) and a result that
reports where something stood keeps a number, since a position is no field
(D6). The number was reachable only through the text's name, which an action
does not have. A read in a named unit is D4's rule turned the other way: a
position moves only in a unit it names, and it is read only in one.

**Rejected:** a grammar element `offset` giving the byte offset as `u32` (the
same read, limited to grammars, with a second word beside `here`); `here`
staying `u32` in a grammar marked `@text` (it would undo D7 there, and a
`span` of such a grammar could no longer cut); a position as a field of a
result tied to the same text (it would loosen D6 and change every user of a
package that reports positions, for a check those users rarely need); a
location value with line and column from the grammar's line table (useful for
messages, but a new type that keeps the table alive with the result; it can
come on top of this one).

Decided by the owner, December 5, 2026, on the supervisor's recommendation.

## 4. Rejected alternatives

* **Following where a number came from** (ADR-320 D5, extended through `mut`
  locals): a trail of numbers proves a boundary only where every step is one
  the compiler knows; any literal's length is not one, the needle's is, and a
  loop needs a fixpoint over all of it. A type proves it where it is made.
* **Any number cuts, checked at run time** (Rust): `s[0..<10]` meant as ten
  characters passes every ASCII test and stops on the first `ä`; the unit
  stays unsaid.
* **Brackets with positions** (`t[m.start..<q]`): they invite `+ 1`, and `..`
  against `..<` is a choice a boundary does not have.
* **Moving a position by the needle** (`p.past("\n")`): the needle is written
  twice and can be the wrong one; a match's `end` cannot.
* **A position valid in the text a cut came from** (Swift's shared indices): a
  cut would carry its offset in its parent at run time, for a use no program
  here has.
* **A position in a field, tied by an annotation** (`at: Pos(of: text)`): a
  new kind of annotation for one type; a cursor holds both.

## 5. Consequences

* Part I 2.6 states D1-D6 and D9-D11, Part II's grammar table D7, Part III's table
  `NK1214` (reworded), `NK1284` and `NK1285`.
* `find` changes its type, and every text cut in the repository is rewritten:
  38 in the compiler's own tools, 6 in the language tests, 2 in Part I. Each is
  a cut before or after a match, or after its end; none loses its meaning.
* Most programs meet no position: `split_once`, `split` and `lines` cut
  without one. A position is what a hand-written scanner works with.

## 6. What this does not decide

* **A position of a cut used in its parent text.**
* **A text of the first `n` graphemes in one call** (`t.graphemes.first(10)`);
  today `t.before(t.start().forward(graphemes: 10) ?? t.end())`.
* **Whether a grammar over text keeps `u32` below the language** for a smaller
  `Match`.
