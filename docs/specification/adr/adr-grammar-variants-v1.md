# ADR-grammar-variants-v1: A Call Chooses How Its Grammar Is Built, and Each Choice in Use Is a Copy of Its Own

**Status:** Accepted
**Date:** December 20, 2026 (owner: an option at the call that shapes the grammar's build, two copies where both are wanted; accepted by the owner the same day)
**Answers:** who decides how a grammar is built where the choice trades a
service for speed, and how a program that wants both gets both; first case:
whether an error names its line, which a stream pays for on every byte
([#4281](https://github.com/Nikaia-Foundation/Nikaia/issues/4281))
**Supersedes / Related:** [ADR-grammar-input-v1](adr-grammar-input-v1.md) D1 (the argument
decides the input and a grammar called with both is compiled for both: the
precedent this generalises), D10 (`words:`, a value after `;` that the
compiler, not the grammar, declares); [ADR-grammar-syntax-v1](adr-grammar-syntax-v1.md) D12
(Subject ; Config: an entry takes options by name after `;`);
[ADR-stream-buffers-v1](adr-stream-buffers-v1.md) (a stream drops what it has parsed, so
what an error needs of it must be kept as it goes); [ADR-258](adr-258.md) (the
four weights); Part II 10.8 (`ParseError` carries the rendered message and
nothing else)

## 1. Question

**May the call that enters a grammar choose how the grammar is compiled, so
that one grammar serves a caller who wants a service (an error's line number)
and a caller who wants speed, each paying only for what it chose?**

Without it the choice falls to the grammar's author, who does not know the
caller. The first case is the line number: a stream drops what it has parsed
(ADR-stream-buffers-v1), so to say on which line an error is it counts the
newlines of every byte it drops. On 200,000 records of the GIAB HG002 VCF that
count is 165 of the 838 instructions a record a `@stream` grammar takes
(32.9 M of 167.6 M, [benches/vcf](../../../benches/vcf/README.md)), and
without it the grammar counts about as many as the hand-written loop it
replaces (130.0 M). A program that parses one large file once and wants the
answer fast pays it on every byte for an error it may never see; an editor
that shows the error to a person wants the line.

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Rust const generics, C++ templates | a compile-time parameter at the call; one copy per value used; a run-time switch is `if b { f::<true>() } else { f::<false>() }` | the caller writes the switch and both arms; each copy is code | the Rust reference, const generics |
| Zig `comptime` parameters | the call passes a value known while building; the compiler makes a copy per value | a value not known while building is refused | from memory, not checked |
| serde_json | its reader always tracks line and column | paid by every parse | from memory, not checked |
| simdjson | errors are codes, with no line | the line is never there | from memory, not checked |
| pest, ANTLR | errors always carry line and column | paid by every parse | from memory, not checked |

What transfers: the copy per choice. What does not: making the caller write the
switch by hand (Rust, Zig), which Nikaia's D2 weight lets the compiler do.

## 3. Options, weighed

### Option A — A marker on the grammar

```nika
@offsets grammar Vcf { … }
```

### Option B — A setting in the manifest

```toml
[grammar]
positions = "offsets"
```

### Option C — A run-time flag in the engine

```nika
for v in Vcf::lines(io::Stream::stdin(); positions: p) { … }   // p checked at run time
```

### Option D — A build option at the call: each value in use is a copy

```nika
for v in Vcf::lines(io::Stream::stdin(); positions: Positions::Offsets) { … }

// Either, chosen at run time: both copies are built, one branch per call.
let p = if exact { Positions::Lines } else { Positions::Offsets }
for v in Vcf::lines(io::Stream::stdin(); positions: p) { … }
```

### Option E — Nothing: every stream counts lines

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | the author decides for every caller, who cannot undo it | | yes, for the grammar's callers | like `@text`, but `@text` states a fact of the format, this a caller's wish | a package's users cannot get the line back |
| **B** | one setting for every grammar of the project | | yes | a manifest line changes what a call's errors say, unseen at the call | action at a distance |
| **C** | | | the bookkeeping stays in every copy, only skipped; the next option of this kind may not be a cheap branch | an option like D12's | cheap to undo |
| **D** | the caller who wants speed says so; the default keeps the service | the compiler builds the copies and the switch | each copy has only what it was chosen for | the argument already chooses a copy (ADR-grammar-input-v1 D1) | a copy fewer or a name changes; callers say which |
| **E** | every caller pays | | 165 instructions a record on HG002 | | |

C costs this first option little (the count sits behind `drop_front`, once
per block); it lost because the mechanism is wanted for options whose code
differs in the hot path, where a flag is a branch per element. D won on D1 and
D4: who chooses is the caller, as for the input.

## 4. Decision

### D1 — An entry takes build options after `;`, and each value set in use is a copy of the grammar.

A build option is written like an entry option (ADR-grammar-syntax-v1 D12),
by name after the input and the values: `Vcf::lines(input; positions:
Positions::Offsets)`. Unlike a rule option, it is declared by the compiler, not
by the grammar, as `words:` is (ADR-grammar-input-v1 D10), and it changes how
the grammar is compiled, not what the rules match. The compiler builds one copy
of the grammar for every combination of build options and input kind
(ADR-grammar-input-v1 D1) that some call uses; a combination no call uses is
not built. Copies whose parsers are the same are one: where a build option
changes only how the input is read or how an error is told, as `positions:`
does (D3), the copies share the parser and differ in that setting alone. The
ledger names the copies each call reaches.

### D2 — A build option given a run-time value builds every copy it can name and chooses once per call.

A value known while building (a literal, a `comptime` value, a constant)
builds that copy only. A value known only at run time builds the copy of each
value the option can take and enters the one the value names: one branch at
the call, none inside the parse; where the copies share their parser (D1),
that branch is the setting handed to it, and no second parser is built. A program that wants exact lines in its
editor and speed in its batch run writes one call.

### D3 — `positions:` chooses what an error's position says.

`positions: Positions::Lines` (the default) is today's message: the line and
column of the error and the line's text. `positions: Positions::Offsets` says
the byte offset of the error from the start of the input, the column within
the line and the line's text, as much of it as the stream still holds, and no
line number; the copy keeps no count of newlines. The two copies match the
same input the same way, yield the same items and fail on the same input; only
the message of a `ParseError` differs. `Positions` is
`winnow_grammar::Positions`, beside `winnow_grammar::InternerContext`.

### D4 — The option means the same over every input.

Over a `String` or a `Bytes` the line number costs only when an error is
rendered, since the whole input is still there; `Offsets` there still says the
offset and no line, so that a call's errors read the same whatever it is
handed.

### D5 — A grammar may not declare an option named as a build option.

An entry or rule option named `positions` or `words` is refused where it is
declared (`NK1410`): the call could not tell
which one it sets. Build options added later are refused the same way, and
adding one renames no option a grammar already has: the compiler checks the
packages it builds before taking a name.

## 5. Consequences

* A grammar's author writes no switch and decides nothing about the caller's
  trade; a caller who wants speed names it at the call.
* A program that uses both values of an option whose copies differ in their
  parser has both parsers in its binary: code size for the choice, the cost
  this record accepts. `positions:` costs none (D1).
* The engine gets a switch for the line count (winnow-grammar's
  `ParseContext::positions`, a field per build option, read only where a
  stream drops bytes, so a stream that drops none pays no instruction for
  it); a Rust user of a `rust-library` grammar sets the same field.
* Part II 10.6 gains the build options beside `words:`.

## 6. What this does not decide

* Which further build options there will be (a trace build, a check of the
  frames while parsing); each is its own decision against D1-D5.
* Whether a `ParseError` carries its position as fields rather than only in
  the message (Part II 10.8 says the message and nothing else).
