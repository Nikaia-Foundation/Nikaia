# ADR-text-representation-v2: Text Is One Type, `String`, Whose Representation Is Decided per Position by What Flows In, Published Positions and Encoded Text Included — and a Copy Is Only the `.clone()` the Program Writes

**Status:** Accepted
**Date:** October 3, 2026; November 14, 2026 (D8, D30, D32-D35); December 4, 2026 (owner: a published field or result both kinds flow into is mixed like any other position, D22, D24, D25; later the same day: a parameter of every caller, D23, D24, D29, and encoded text, D36-D41); December 21, 2026 (D44: `Bytes` positions)
**History:** the records this one replaces are archived in [`docs/history/adr`](../../history/adr/README.md): text-representation-v1, and the two records it consolidated (282, on text as one type, and text-reuse-1, on changed views and `.to_string()`) and the records they replaced; read them only for how the decision was reached
**Answers:** *is a literal, or a view of text, refused where a `String` is
declared until `.to_string()` copies it?* ([#200](https://github.com/Nikaia-Foundation/Nikaia/issues/200),
*a view kept where a `String` is declared: a copy or a tether?*, and the README
wall that came with it); *does `.to_owned()` still belong to the language?*;
[#260](https://github.com/Nikaia-Foundation/Nikaia/issues/260) (*a view pushed into a list a published function handed
back reaches `rustc`*); and the owner's rules the answers were held to: *the
complexity belongs in the compiler, but clever rather than complicated*, *the
costs are carried by the special case, not by the general one*, and *Nikaia
does not build walls, it takes them down*; [#628](https://github.com/Nikaia-Foundation/Nikaia/issues/628)
(*what is `ref String` still needed for?*); [#659](https://github.com/Nikaia-Foundation/Nikaia/issues/659)
(*is a position only literals fill a view of static text, or text of its own?*);
[#1589](https://github.com/Nikaia-Foundation/Nikaia/issues/1589) (*must a cut
the program changes, and a `replace` whose source is not read again, allocate
new text, and does `.to_string()` on text keep a job?*);
[#3162](https://github.com/Nikaia-Foundation/Nikaia/issues/3162) (*must a
published result that hands back either a view of the input or text the package
made copy the view, so that its users see one kind?*); and the owner's question
whether a program that asks *is this node's name `Hamburg`?* of text the package
holds encoded (escapes, folded lines, a doubled quote) must have it decoded into
new text first
**Related:**
[ADR-views-v5](adr-views-v5.md) D1 (a give is not written), D2 / D9 (use after a
give), D6 / D10 (the ledger narrates);
[ADR-258](adr-258.md) — the four weights;
[ADR-text-positions-v3](adr-text-positions-v3.md) — the names of the cuts;
issue [#577](https://github.com/Nikaia-Foundation/Nikaia/issues/577) — the same
idea for tree nodes;
[ADR-005](adr-005.md) §3 and [ADR-tether-v1](adr-tether-v1.md) D3 — no copy the program did not write;
[ADR-tether-v1](adr-tether-v1.md) — the states a view is in, and where its buffer lives;
[ADR-views-v5](adr-views-v5.md) — `keeps`, and the `&` a declaration writes and a call does not;
[ADR-184](adr-184.md) D1-D2 — a view is spelled `ref X`, and text has one noun;
[ADR-229](adr-229.md) — a value handed over inside an `f"…"` hole;
[ADR-collections-v4](adr-collections-v4.md) D34 — the compiler writes `to_owned` below for a `clone`;
[ADR-rust-boundary-1](adr-rust-boundary-1.md) — a described crate's entries;
ADR-037 D8 — a published representation is chosen before its users exist;
[ADR-278](adr-278.md) — the nullable wrap;
[ADR-152](adr-152.md) D4 — a literal whose lowering its use decides;
[ADR-300](adr-300.md) — a `rustc` message mapped to a Nikaia line

## 1. Question

**Where a program declares `String`, what does it get below — a view, text of
its own, or either — and who decides: the program, by writing a second type and
a copy, or the compiler, by what flows into that place?**

Without an answer the first thing a newcomer meets is a refusal: a literal, or
a view of text the program already has, put where a `String` is declared, and a
help line that says *write `.to_string()`* — a copy the program did not need.
Fourteen of the 22 `.to_string()` in `examples/` existed only for that. And a
place the checker lets through and `rustc` then refuses — a list of views
declared `Vec[String]`, a map of word counts keyed by views, a view in a
`String?` — is Part III C.1's one forbidden outcome: an error about a file
nobody wrote.

The question cannot default, because every default costs someone. A view
everywhere makes every line with text of its own find a home for it; text of
its own everywhere is a copy nobody wrote; a refusal is the wall.

**Two questions follow from the answer.** When the program changes a cut
(`s[a..]`, `trim`, `split`), or replaces text in a `String` it never reads
again, must the change work on new text, or may it work in the source's buffer,
and is anything written for it? Without an answer a changed cut either
allocates a copy nobody asked for, or lowers to a changed `&str` that the
language below refuses.

And does the answer stop at the package's edge? The record before this one kept a published field
or result to one kind (its D22): a function that hands back either a view of
its input or text it made had to copy the view, and the program saw it as a
`.clone()` it was made to write, or a refusal. `yaml`'s `Event.text` paid one
copy per event for it (#3162). The point of one text type is that the
programmer does not tell kinds of text apart; a rule that makes them do so at
the package's edge takes that back.

**And text a package decodes.** A YAML scalar, a JSON string or a quoted CSV
field is held as it is written; what it says can differ from it (`"Ham\x62urg"`,
`'it''s'`, a folded line). A program that only asks whether it says `Hamburg`
has today to have it decoded into new text first: an allocation and a copy
whose result is thrown away after one comparison. Must comparing, hashing or
printing decoded text decode it into text of its own?

## 2. How others do it

| Language / tool | Its answer | What it costs there | See |
| :--- | :--- | :--- | :--- |
| **Rust** | two types, `String` owns and `&str` views; the program picks, in the type. Two words for a copy: `.clone()` of a reference copies the reference, so `&str` and `&[T]` need `.to_owned()` | every signature chooses; a literal where a `String` is wanted needs `.to_string()` | — |
| **Rust's `Cow<str>`** | one value that is either borrowed or owned, decided per value | one branch on a read; as large as a `String` | D14, which builds `EitherText` over it |
| **Nikaia's own `Bytes`** | a buffer in one of three states — borrowed, tethered, owned — that the compiler picks and the program cannot see | one word wider than a bare view | [ADR-tether-v1](adr-tether-v1.md) D19–D21 |
| **Nikaia's `sync`, `@borrowed`, a `&T` parameter** | *the compiler decides, and you may pin it*: inferred, and an assertion written is held to | none beyond the check | [ADR-288](adr-288.md), [ADR-views-v5](adr-views-v5.md) D2 |
| **Rust's `String::drain`, `truncate`, `replace_range`** | reuse the buffer, but the programmer writes them; `str::replace` always allocates | a second spelling for each cut | D32, D34 |
| **Lean 4, Koka** | "functional but in place": a unique value is changed in place, decided by a reference count at run time | one count test per change | D32 |
| **Swift** | copy on write: a unique buffer is changed in place, checked at run time | one uniqueness test per change | D32 |
| **.NET `System.Text.Json`** | `Utf8JsonReader.ValueTextEquals("x")` compares an escaped value without decoding it; `GetString()` decodes | a second method beside `==`, which the program must know to use (from memory, not checked) | D37 |
| **Rust crates that return `Cow<'a, str>`** (`serde_json`'s borrowed strings, `quick-xml`'s unescape) | the public result is borrowed or owned per value; the caller reads it as `&str` | one branch on a read, at every caller | D22 |

What does not transfer: Rust's second noun exists because Rust has a
reference to copy, and the program writes the reference; here the compiler
writes it ([ADR-views-v5](adr-views-v5.md) D1), so the distinction is the compiler's to
keep. `String` keeps its name because every neighbouring language has it.
Nor does the run-time check of Lean, Koka and Swift: ownership is static here
([ADR-005](adr-005.md), [ADR-views-v5](adr-views-v5.md), [ADR-views-v5](adr-views-v5.md)),
so the compiler knows who owns a text and whether it is read later, with
nothing to test while the program runs. What does transfer from the Rust
crates is that a published `Cow` costs its callers nothing they write.

## 3. Options, weighed

| Option | What it is | Why it won or lost | See |
| :--- | :--- | :--- | :--- |
| **A — a new representation of text** | every `String` a handle of three states, as `Bytes` is | **lost** for literals and for the ordinary view: every text value in every program pays one word and a branch, plus a conversion at every edge to `std` and every described crate, for a saving in one place; and the state it adds, *tethered*, is one nothing in the corpus needed | — |
| **B — insert `.to_string()` where a literal meets a `String`** | the compiler writes the copy | **lost**: `greet("x")` for a `greet` that only reads would allocate silently ([ADR-005](adr-005.md) §3) | — |
| **C — decide per position, from what the compiler already knows** | `keeps` says whether a parameter is kept; the checker knows what each position wants; a kept literal is built there, a read one is passed as it is | **won** for literals (D3-D5) | D3-D5 |
| **D — a view kept where `String` is declared: copy it** | the compiler inserts `.clone()` | **lost**: a copy inserted runs on every execution of the line with nothing in the source to show it | D7 |
| **E — make such a field a view everywhere** | one representation, the view | **lost**: every line with text of its own must then find a home for it; the general case pays for the special one | — |
| **F — per position, by what flows in: own, view, or either per value** | three tiers, each paid only where it is used | **won** (D12-D14) | D12 |
| **G — convert a list going into a mixed list, at the `let`** | a converted copy of the list | **lost**: an allocation on every execution of the line, this record's D7's copy one level up; linking the two positions instead converts nothing (D16) | D16 |
| **H — three words for a copy** (`.clone()`, `.to_owned()`, `.to_string()`) | as Rust has them | **lost**: two sets of advice for one act, and *one spelling per meaning* is Part I's rule; `.to_string()` refused on text was also rejected, since one expression would be right or wrong by its receiver's type | D8 |
| **I — refuse a published parameter both kinds flow into** | the ledger's `String` holds for the package's own calls too | **narrowed**: the reason is about callers elsewhere, who only hand over text of their own; the package's own calls were paying for a promise to someone else; and then **dropped** (December 2026), with option J: a caller elsewhere hands over either kind too (D23) | D23 |
| **J — a published field or result is never both kinds** (D22 as it stood before) | where the package puts both, the view is refused or copied | **lost** (December 2026): it was kept because a mixed representation would need a type no other package can build, and `EitherText` is in `nikaia_std`, which every package builds against; what remained was a copy, or a `.clone()` the program had to write, at exactly the place a program meets another package: the programmer telling kinds of text apart, which one text type exists to spare them | D22 |
| **K — a changed view takes its source's buffer, with no word** | the compiler finds the give | **won**: only a program that later reads the source pays, with the existing use-after-give error and its `.clone()` help; a give allocates nothing (`truncate` O(1), `drain` one move of the kept part); a give is never written ([ADR-views-v5](adr-views-v5.md) D1) | D32 |
| **M — methods of the package that compare encoded text** (`s.text_is("Hamburg")`) | as .NET has them | **lost**: a second spelling beside `s.text() == "Hamburg"`, which the programmer must know to pick; each package writes its own set, and every reading operation it forgets decodes again | D36 |
| **N — encoded text as a representation of `String`** | the package hands back its view and how to decode it; a read that can walk the decoded text in pieces does so, the rest decodes once | **won**: one spelling, the compiler picks; a package writes only the decoding, std and the compiler every read | D36-D41 |
| **L — an explicit word for it, e.g. `.own()`** | the program marks each changed cut | **lost**: on a live source it either copies (then it is `.clone()`) or refuses (then it says nothing the compiler does not know); a second word beside `.clone()` for "text of its own", refused on purpose (`NK1189`) | D32 |

## 4. Decision

**One type.**

### D1 — Text is one type, `String`, and what lies below it is the compiler's, per position.

A `String` value is a view of text that is already there, or text of its own,
and the program never names which. The compiler picks the cheapest that works,
by **position**: for a literal by what the use does with it (D3-D5), for every
place a program declares `String` by what flows into it (D12-D13). A view of
text is written `ref String` ([ADR-184](adr-184.md) D1-D2); `str` is the
compiler's word below and reaches no program, signature, ledger or message.

### D2 — A `String` is a view wherever a view suffices, so `ref String` adds nothing inside Nikaia: the ledger states the public interface.

Nothing is copied that the program did not write (D7), so *no copy* is not a
promise a signature has to make. What a published signature can do is read
off the body and recorded in the ledger, as it is for every other type: whether
a parameter is lent or kept ([ADR-views-v5](adr-views-v5.md)), whether a field or a
result is a view and which parameter it points into ([ADR-views-v5](adr-views-v5.md),
D5, D7). A change to any of it is a ledger diff in review.

Inside Nikaia, `ref String` written on a parameter, a field, a result or a `let`
is a warning, `NK1261` (*`ref` is redundant here, the ledger records it*), and
the compiler still holds the program to it (D25). It becomes a refusal once the
specification, `examples/` and `tools/*.nika` carry none.

Rejected: keeping `ref String` as the spelling of a view at `pub`. It is a
second source for what the body already decides, written by hand, and the two
can disagree; for no other type does a published signature carry it. Rejected
too: refusing it at once, which would break every program written to the old
rule in one release.

**Literals.**

### D3 — A text literal is a `String` wherever the use asks for one.

An annotated `let`, a struct field, a `return` and a body's last expression, an
argument, a `T?` slot, a `Vec[String]` list literal, a tuple's part, a `??`
inside an `f"…"` hole, and through the arms of an `if`, a `match` and a block
where every arm ends in a literal. And **beside text of its own**: a list that
already holds a `String` is a list of `String`, and an arm beside a `String` arm
is a `String` — `["a", f"c{n}"]`, `if c { name } else { "anonymous" }`.

### D4 — Where text of its own is kept, the literal is constructed where it stands.

`String::from("Ada")`, written at the literal, decided by the checker and
handed to the emitter by the literal's position — the rule that makes `[1, 2]` a
`vec![1, 2]` where a `Vec` is wanted. A literal is a constant being built, not
text the program had being copied, so [ADR-005](adr-005.md) §3 is untouched.
Only where text of its own also flows into the position: one only literals and
other views flow into holds the view (D29).

### D5 — A `String` parameter the callee only reads is a `&str` below, whatever flows into it.

Every caller's text reaches it through the `&` the call already writes; a
literal reaches it as it is, with no `&` in front, so `greet("Ada")` allocates
nothing. Its tier (D13) decides only what a **keeping** parameter is.

### D6 — The `keeps` column sees every way a value leaves.

A parameter is kept where it leaves through a written `return`, an assignment,
the body's last expression, an `if`'s or a `match`'s arm or a block's value,
or a name a `let` bound to it. `fn same(name: String) -> String { name }` keeps
`name`. A `let` whose second name is only read still keeps nothing.

**Copies.**

### D7 — A copy is written or refused, never inserted, and its one word is `.clone()`.

[ADR-005](adr-005.md) §3 stands: a copy of text costs as much as the text is
long and runs every time its line does, so it is the program's to write. The
word is `.clone()`, for text and for everything else — a copy of text is text
of its own. `.to_owned()` is `NK1189`, naming `.clone()`; a program's own method
called `to_owned` is not touched.

### D8 — `.to_string()` on text is refused; on a type parameter it is the text form of a value, and the text form of text is the text itself.

On a receiver whose written type is text (`String`, or a view of it) the call
is refused with `NK1301`, as on a literal (D30) and as `.to_owned()` is
(`NK1189`): a view is a `String` already, and the compiler decides whether text
is a view or text of its own. The help drops the call, or writes `.clone()`
where a copy is meant; the refusal carries that edit, so `nikaia fix` makes it.

On a type parameter (`fn show[T: Show](x: T) -> String { return x.to_string() }`)
it stays allowed, also where `T` is `String` at a call: there it is the text
form of a value, and not a copy. On text it answers the receiver's own type — a
view stays a view, a literal a literal, owned text the same text handed over —
and nothing is written below. `.to_string()` stays the text form of every other
value. The keep and tether analyses read `to_string` of a literal as no buffer,
of a name written with a non-text type as one, and of anything else as
*unsure*, which no refusal stands on.

### D9 — The compiler writes whichever copy the language below needs.

A `clone` that goes to a `std` entry, or of a slice (`ref Array[T]` into
`Vec[T]`), is `to_owned` below. `contracts::keep` and `contracts::tether` read a
`clone` of text — a literal, or a name whose type was written as text — as
owning a buffer; a `clone` of anything else keeps pointing where the original's
views pointed.

### D10 — Every help says `.clone()`.

`NK1105`, `NK1106`, `NK1183`, `NK2302`, `NK2304`, the tether's refusals, the
specification and the README.

**Views where a `String` is wanted.**

### D11 — A view handed to a `String` the callee only reads is lent as it is.

Where `keeps` says the callee reads the parameter, and the callee is a function
this compiler declares, a view goes through unchanged: `show(city)` in the
source and in the Rust. A `ref` written at such a call is still `NK1137`. A
function of `std` or of a described crate is not included: its signature below
is a description, and `String` there may mean a Rust `String` by value.

### D12 — Every declared `String` and `String?` is a position.

A struct's field; a function's result; a function's parameter, by every
argument any call of the package passes; an annotated `let`, by its
initialiser and every assignment; and, inside any of these, the element of a
list or a set and the key and the value of a map, by what `push`, `insert`,
`m[k] = v` and an initialiser put there. A `String?` is a position like a
`String`, and `null` puts nothing into the decision. A type parameter's
`String` is not a position.

### D13 — Each position is one of three tiers, by what flows in, and a value's kind is read off what it is.

| what flows in | below | who pays |
| :--- | :--- | :--- |
| text of its own only | `String`, unchanged | nobody |
| views only (literals count as views of static text) | `ref String`, as if written; its buffer placed by [ADR-tether-v1](adr-tether-v1.md) and [ADR-tether-v1](adr-tether-v1.md) | only what a view already costs there |
| both | `EitherText` (D14) | that position alone: one branch on a read |

A literal beside text of its own moves nothing: a position only literals and
text of its own flow into stays `String`, and the literal is built where it is
kept (D4). A position only literals flow into is *views only*, and holds a view
of static text (D29).
**A value's kind:** a literal is a view of static text; `f"…"`, a `.clone()` and
a `String` handed over are text of their own; a `ref String` parameter, a slice
and what a method of text cuts from its receiver are views; a function of the
program answers with its declared or decided result; a read of an element hands
on what the position is. Anything the walk cannot read is text of its own,
which leaves the old refusal and never a wrong program. The walk runs to a
fixpoint over all positions, before anything else looks at the program, and
writes its answer into the declared type, so every later reader sees one
answer.

### D14 — Both kinds are `EitherText`, and one conversion hands a value in.

`nikaia_std::either_text::EitherText`, over `Cow<str>`, as large as a `String`:
a view is borrowed and text of its own is moved in, **each at its own line**; a
read derefs to `str`, prints, compares and hashes as its text; its `to_owned` is
what `.clone()` writes below. A value goes in through `IntoEither`
(`IntoEitherMaybe` into a `String?`): the tier pass writes
`value.into_either()`, the emitter writes `either(value)` where it wraps a
field, a result or an argument, and the nullable wrap ([ADR-278](adr-278.md))
goes **around** the conversion — `Some(either(v))`. A call inside an `f"…"`
hole is wrapped like any other. Nothing is copied.

### D15 — A mixed position reads as text of its own.

The checker reads an `EitherText` position, and a value handed over by
`into_either()` or `either_items()`, as `String`: it is lent as a `&str`,
`.clone()` copies it, a method of text reads through it, and it accepts a view
as well as text of its own. A view handed to a parameter both kinds flow into is
let through; the emitter hands it over.

### D16 — A list going in whole goes item by item, or is linked to where it goes.

A list literal hands each item over as D14 says. A `collect` into a list whose
element is mixed hands each item over as it is (`either_items()`), and the list
is built once. A list that already has a position — a result, a field, a
declared name — is **linked** to where it goes: one representation below, one
tier from what flows into either, nothing converted at the `let`. A name bound
to a list without a type is that list.

### D17 — A name bound to a literal and kept as text of its own is declared `String`.

Where `let n = "ada"` is kept in a position that stays text of its own, the
binding is declared `String` and the literal is built once, where it is bound.
Where the position is a view, the name stays a view of static text.

**An `if` or a `match` whose every value is a literal is one too**
([#441](https://github.com/Nikaia-Foundation/Nikaia/issues/441)): `let q = if c
{ "x" } else { "y" }` is static text whichever way it goes, so kept as text of
its own it is declared `String`, each literal built where it stands. And the
rule needs no `String` written elsewhere in the program: a `main` that pushes
`let n = "ada"` into a `Vec[String]` is declared the same as one beside a
`String` field.

**The pass reaches the package's own types**
([#956](https://github.com/Nikaia-Foundation/Nikaia/issues/956), owner,
2026-10-29): a name kept in a `String` part of a tuple, put into or looked up
in a container (`set.remove((1, other))`, Rust compares the whole element),
and a name kept in a published `String` field of a published struct another
file of the package declares, which is text of its own (D25), are declared
`String` the same; the package's loader decides each file's tiers once all
its files are parsed, reading those fields as written.

### D18 — A view cut from text is typed as one, and text of its own has a view's methods.

`trim`, `trim_start`, `trim_end` (`-> ref String`), `lines`, `split`,
`split_whitespace` (`-> Seq[ref String]`) are described in `std.contracts`,
each borrowing from its receiver. A method a `String` receiver has no entry for
is looked up on `str`.

### D19 — A kept argument is measured against what the receiver binds.

Where a signature writes `$T` for an argument the callee keeps (`Vec::push(value:
$T)`) and the receiver binds `$T` to `String`, a view there is D25's question:
`NK1102`, naming `.clone()`. A literal is built where it is kept. What this
reaches is only what the tier pass could not make a view or mixed.

### D20 — A view handed back out of the one parameter that holds views is the buffer's.

`fn first(xs: Vec[ref String]) -> ref String` hands back a view inside `xs`, so
the buffer's lifetime is named on the parameter and the result:
`fn first<'a>(xs: &Vec<&'a str>) -> &'a str`, and a struct of views the same.
Only where that parameter is lent, is all the function can borrow from, and is
not a view itself; with two, which buffer it is is [ADR-tether-v1](adr-tether-v1.md)'s
question.

### D21 — A mixed field handed back takes its struct, as a `String` field does.

`EitherText` may own its text, so it cannot leave a loan without a copy. So
`return e.key` takes `e`: `fn label(e: Entry<'_>) -> EitherText<'_>`, and the
keep inference reads a result both kinds flow into as one that hands a value
over.

**Published positions.**

### D22 — A published field or result is what flows into it from its own package, as any other position.

A `pub` field of a `pub` struct and a `pub` function's result leave with the
package before their users exist (ADR-037 D8), so what decides them is what the
package itself puts there, by D13: text of its own only, a plain `String`;
views only, `ref String` (or `ref String?`) in the ledger; both, `EitherText`
below. Nothing is refused and nothing is copied for it, and the program writes
the same code in every case.

The ledger shows a mixed one as text (`String`) and records that it is mixed,
so a user in another package reads it as D15 says: lent as a `&str`, `.clone()`
copies it, kept where its own positions keep text. Where such a user puts text
into a mixed published field, it hands over either kind, and its emitter wraps
it with `either(…)` as the package's own does (D14); `EitherText` and `either`
are `nikaia_std`'s, which every package builds against. A change of tier in a
published position is a change of the ledger, and shows in review there.

What it costs: a user's read of a mixed published position takes the one
branch D13 names, and only where the package does put both kinds there.

Rejected: keeping a published position to one kind (D22 as it stood before, §3 option
J).

### D23 — A published parameter takes either kind of text, from its own package and from every other.

Where the package passes only views, the parameter is `ref String` in the ledger
and a caller elsewhere lends to it. Where it passes both, the ledger shows it as
text (`String`) and records that it is mixed, as D22 does for a field, and a
caller in any package hands over either kind: a view is lent, text of its own
moved, and nothing is copied for it. Below, the parameter is
`impl IntoEither<Either = EitherText<'e>>` (`IntoEitherMaybe` for a `String?`),
taken on the body's first line, and the caller's emitter writes the argument as
the package's own does (D14). Only the parameter itself: a list of text it
takes stays what it is published as.

### D24 — Where its value leaves through something published, that position takes what the parameter takes.

`pub fn greet(who: String) -> String { return who }` hands the parameter back
through a published result. Where the package's own calls hand both kinds to
`who`, the result is mixed too (D22), and a view handed to it is lent through,
not refused and not copied. The tier pass follows a parameter's value into the
positions it goes into to decide it, so the parameter and the positions its
value reaches are decided together. A caller in another package hands over
either kind (D23), and the mixed result holds it as it is.

**Refusal, report, boundary.**

### D25 — Where a view is kept and no position can take it, the refusal says why, for the case it is.

What is still refused: a view into a `String?` that stays text of its own
(asked through the `?`), and a view a kept argument's receiver binds to text of
its own (D19). A published position is not among them (D22, D24).
The message says whose text it is, what keeps it, and what a copy made on its
own would cost — [ADR-005](adr-005.md) §3's reason — in three cases:

* **a parameter declared `ref String`**: the help leads with *declare it
  `String`*, which copies nothing, and gives `.clone()` second;
* **a name bound to a literal**: the honest *not yet*, and the two spellings
  that work — unreached since D17 declares such a name `String` wherever it is
  kept as text of its own, and kept as a backstop: it costs one branch, and
  a binding D17 ever leaves a view would get the right sentence rather than
  the general one;
* **any other view**: `.clone()`.

### D26 — What the compiler chose is reported, not guessed.

`nikaia --tethers` lists every `String` position that is not text of its own
below, and why, under *text (declared `String`)*; the lines below it say where
each view's buffer lives ([ADR-tether-v1](adr-tether-v1.md)). A hot loop that must not
allocate reads the report; nothing in it allocates that the program did not
write (D7).

### D27 — At a foreign boundary the described signature decides, and a copy there is the program's.

A described crate's entry ([ADR-rust-boundary-1](adr-rust-boundary-1.md)) says `ref String` or `String`
in the ledger's language. A Nikaia `String` of either kind crosses to
`ref String` for free. Crossing to `String` — text the crate may keep — is
`NK1102`, which says the crate keeps its parameter and names `.clone()`. A
described position is the crate's, so it gets no tier.

### D28 — At the C boundary a view is written, required, and the body is held to it.

In an `extern "C"` block and on a `pub extern fn` ([ADR-c-boundary-v2](adr-c-boundary-v2.md)
D5, [ADR-284](adr-284.md)) a view is written `ref String` (or `ref Array[u8]`,
`ref mut T`), and `String` there means text handed over. C reads no ledger: a
signature derived from the body could change while C callers still compile,
and the program would then have undefined behaviour. So the written signature
is the contract, and the compiler checks the body against it — a `ref String`
parameter of a `pub extern fn` kept past the call is refused (D25) —
rather than deriving the signature from the body. `NK1261` does not apply
there.

**Literals kept.**

### D29 — A position only literals flow into holds a view of static text.

A field, a result, a `let`, a list's element or a map's key or value into which
only literals flow - and, with them, other views - is *views only* (D13): it
holds a view of the literal, `&'static str` below. Static text outlives every
name, so the position needs no lifetime parameter and ties nothing to a buffer.
As soon as text of its own also flows in, the position is what D13 says: with
literals alone beside it, text of its own, the literals built where they are
kept (D4); with other views too, both kinds (D14); a published one the same
(D22).

A literal is a view of the program's own text (Part I 2.2); D3-D4 made that
true where it is read and not where it is kept, so storing `"Hamburg"` in a
field allocated a copy of bytes the binary already holds - about 437
instructions per stored literal on `benches/template.nika` (n rows, two literal
fields; 41.0M against 23.6M instructions at 20 000 rows, callgrind, #659).
Go, Java, Swift, Python and JavaScript store a literal without copying it; a
script-like language whose literal allocates once it is stored is the
exception. Once `ref String` is refused (D2, `NK1261`), a program has no way
left to ask for the view, so the default must be the one that copies nothing.

Rejected: keeping D3-D4 as they were (every kept literal constructed). It
charges the general case - a table of constant labels, a list of keywords - for
a special one, against the owner's rule that the special case carries the cost.
Rejected too: a published position only literals flow into as mixed
(`EitherText`, so a caller elsewhere may also store its own text). It is a
second rule, and a branch on every read of every such field, for a caller that
may not exist; a published view is already the general rule (D22), the ledger
shows it in review, and a package that wants callers to store their own text
puts some there itself. It can still be added later without changing any
unpublished position.

### D30 — A text literal takes no `.to_string()` and no `.clone()`.

`"-p".to_string()` and `"-p".clone()` on a plain text literal are refused
(`NK1301`); the help drops the call. A literal already fills any `String` slot
(D1, Part I 2.2), and by D8 `.to_string()` of a view is that view, so both calls
mean exactly the bare literal: a second spelling for the same thing, the case
NK1189 settles for `.to_owned()`. `x.to_string()` on a value that is not a
literal (a `T`, a number) keeps its meaning; on other text D8 refuses it.

Rejected: a warning only (it leaves two spellings in the code that ships and in
what rs2nika writes); leaving it (the Rust habit then spreads through every
port).

### D31 — A literal where text of its own is needed is owned; the compiler decides.

A literal in a slot declared `String` is text of its own wherever the program
needs it so: the binding is changed (`let mut y: String = "hi"`, then
`y.push_str(..)`), or it reaches a `mut` or owning parameter, also through a
`match` binding (`match s { t => shout(t) }`) or as a lambda's last expression
beside a `String` branch. The program writes neither `.clone()` (refused by D30)
nor anything else; the compiler makes the copy where the literal is constructed.

Reason: Nikaia reads like a scripting language; the programmer does not think
about where text lives, and that complexity moves into the compiler (this record's
premise). NK1105's help already writes this spelling.

Rejected: `f"hi"` as the spelling of an owned literal (a second meaning for a
template without holes, and memory management in the program's text);
`"hi".clone()` (D30).

**Changed views and `replace`.** The rule all of it follows: a copy is
written, a give is not.

### D32 — Changing a view gives its source to it.

A view that is changed (assigned to, `+=`, a `mut` method, handed to a `mut`
or `keep` parameter, kept in an owned slot) is text of its own. It takes the
source's buffer when the source can be given: it is owned here (a local, a
by-value binding, a `keep` parameter) and no other view of it lives past the
change. `s[a..]` lowers to `drain(..a)`, `s[..<b]` to `truncate(b)`, a cut of
both to both, `trim` to the same at the trimmed ends. Nothing is written in the
source code. Where the kept part escapes (returned, kept, pushed) and is less
than half the buffer's capacity, the lowering shrinks it; a local is not
shrunk.

```nika
let m = line.find(";") ?? return line
let mut rest = line[m + 1..]
rest += "!"
return rest
```

### D33 — After the give, the source is gone.

A later read of the source, or a change of a second view of it, is the
use-after-give error of [ADR-views-v5](adr-views-v5.md) D2 / D9, with its
`.clone()` help; the help names the change that gave the source. No new code.
A view of a **lent** parameter cannot be given: changing it needs `.clone()`,
or the parameter says `keep`, and the error names both.

### D34 — `replace` on a source not read afterwards works in its buffer.

A choice of how the call is lowered, not a rule: `replace` reads its receiver
and hands back new text, and that stays. Where the source is dead
(`x = x.replace(a, b)`, `let y = x.replace(…)` with `x` not read again, every
link after the first of a chain), the result is made in the source's buffer:
one forward pass then `truncate` where the replacement is not longer than the
needle, else a `reserve` of the difference and a fill from the back. Where the
source is read later, or is a view, the result gets a buffer of its own, as
before. No second method: one way to say it.

### D35 — The ledger narrates each give and each reuse.

"`rest` takes the buffer of `line`", "`replace` works in the buffer of `x`"
([ADR-views-v5](adr-views-v5.md) D6 / D10); the language server shows each as a
hint.

Where it is written (decided November 22, 2026, issue #2278): a give or a
reuse is inside one body, and a caller never needs it, so it is no key and no
row of the borrow-contract ledger (`nikaia.contracts`, which carries no prose,
ADR-251 D2). The narration is the output of `--tethers` on `nikaia build` and
`nikaia lower`, which already prints where each buffer lives and why: one line
per site, with the file and line of the cut or the call, e.g.
`main.nika:7: rest takes the buffer of line` and
`main.nika:9: replace works in the buffer of x`. The language server reads the
same analysis and shows the same text as an inlay hint at that site. Nothing
is written in the source, and nothing changes what the program does.

**Encoded text.**

### D36 — Text a package decodes from a view may be handed back encoded: the view and how to decode it.

Where a package's text says something other than what is written (an escape, a
folded line, a doubled quote), the package hands back `text::decoded(raw, rule)`:
`raw` is the view as written, and `rule` a value of the package's own type that
`impl text::Decode`. Its one method gives the decoded text in pieces, in order,
each either a part of `raw` (`text::Piece::Raw(start, end)`) or one character
(`text::Piece::Char(c)`), and says, before any piece, whether there is anything
to decode at all (`plain(raw) -> bool`). The result is a `String` like any
other; what the package's users write does not change, and they never see the
rule. A package writes the decoding once; `std` and the compiler write every
read (D37).

```nika
pub fn text(s: ref Scalar) -> String sync {
	return text::decoded(s.raw, Folding { style: s.style })
}
```

### D37 — What can read the decoded text in pieces reads it so, and allocates nothing.

`==` and `!=` against any text, the order (`<`, `cmp`), `starts_with`, `len`,
the hash, and writing it (`print`, an `f"…"` hole, `push_str` onto text of its
own, a write to a stream) walk the pieces once. `==` stops at the first
difference, and where `plain(raw)` holds it compares `raw` as it is. The hash
is the hash of the decoded text, so encoded text looks a key up in a map of
`String` keys and is equal where its decoded text is.

### D38 — Anything else decodes it once, where it enters the position that needs it whole.

A read that needs the text in one piece (a cut, `find`, a method of text not in
D37, a lend to a Rust `&str`, keeping it as text of its own) needs it decoded.
The tier pass decides that per position, as D13 does: a position whose every
use is one of D37's holds the text encoded; a position with one use that needs
it whole decodes it where the value enters, into text of its own, once. That is
the allocation the package makes today when it decodes, at most once per value
and never inside a loop over its reads, so no program pays more than it does
now. It is not a copy the program did not write (D7): it is the package's
decoding, moved to where it is known to be needed.

### D39 — Encoded is a tier beside the other three.

| what flows in | below |
| :--- | :--- |
| encoded text only, or with views | `EncodedText`: the view and the rule; a view goes in as encoded text with nothing to decode, at no cost |
| encoded text and text of its own | `EitherText` (D14), the encoded value decoded where it enters (D38) |

A literal is a view (D13) and goes in as a view does.

### D40 — A published position holds encoded text as D22 says.

A published field or result that encoded text flows into is encoded in the
ledger, shown as text (`String`) and marked so; a user in another package reads
it by D37 and D38, with the package's rule, which is published with the type it
belongs to.

### D41 — The report says where encoded text is decoded, and why.

`nikaia --tethers` lists each position that holds encoded text, and for each
one decoded the use that needs it whole: `main.nika:12: e.text is decoded here:
find needs it in one piece`. The language server shows the same as a hint.

**Reuse beyond text.**

### D42 — Any `std` method with a consuming lowering of itself works as D34 says.

Added December 5, 2026 (supervisor decision of November 23, issue #2823,
from the spike #2795). D34 is not particular to `replace`: a `std` method
that declares a consuming lowering of itself, a twin that builds its result
in the receiver's own buffer, is lowered to that twin wherever its receiver
is dead by D34's test (`x = x.m(…)`, `let y = x.m(…)` with `x` not read
again, a temporary nobody reads again), and to the method itself everywhere
else. The first are `bigint::BigInt`'s `add`, `sub`, `neg` and `abs`: the
sum, the difference and the sign are written into the receiver's digits. The
method a program writes stays the one method; the twin is no name a program
calls (one way to say it, as in D34). `--tethers` narrates each site as D35
does: `main.nika:9: add works in the buffer of acc`, and for a temporary
`add works in the buffer the mul before it made`.

### D43 — A twin says which method it lowers with `@twin_of("m")`; a program cannot name it.

Added December 5, 2026 (supervisor decision under *Language decisions*,
obvious: the form the language already has, paid for by nobody outside
`std`; issue #3268, from the run of #2837). D42 left open how a `std`
method declares itself the consuming lowering of another. It does so with an
attribute of the language's own, as `@inline` (ADR-370 D1) and `@text`
(ADR-grammar-input-v1 D14) are:

```nika
@twin_of("add")
pub fn add_own(keep self, other: ref BigInt) -> BigInt sync { … }
```

* **Only `std`'s source may write it**, before a method of the type whose
  method it names, with `keep self` and otherwise the named method's
  parameters and result; anywhere else, and naming a method the type lacks, it
  is `NK1235` as an attribute out of place.
* **The ledger carries it** as the method's entry key `twin_of = "add"`
  beside `pub = true`: the twin stays `pub`, since the emitted call in the
  program's crate reaches it, and the ledger agrees with the source.
* **A call that names a twin is `NK1171`**, as an unknown method is; its note
  says the method is the lowering of `add` and is written `add`.
* **The emitter picks a twin by the key**, not by a list of names.

### D44 — D12-D14 hold for `Bytes` as for `String`: a declared `Bytes` only views flow into is a view below.

Added December 21, 2026 (supervisor decision under the mandate of #4412,
issue #4526). A view the parser hands out of `bytes(…)`, or a lent `Bytes`
parameter, goes into a declared `Bytes` as it is: a variant's payload, a named
variant field, a struct field and a rule's result. The program sees one type,
`Bytes` (D19); below, the tiers are D13's: a position only views flow into is
`&[u8]`, one only bytes of its own flow into stays `Bytes`, and one both flow
into holds either per value. The walk's kinds for bytes: `bytes(…)`, a cut of a
place and a lent `Bytes` parameter are views; `Bytes(v)`, `fs::read`, a result
of a function returning bytes of its own and a `.clone()` are bytes of their
own. A position is a view only where every value seen flowing into it is one;
a variant handed on as a function, or built anywhere from bytes of its own,
keeps its bytes, as does a published type, a public rule and the item of a
published stream entry (D22's published positions are not yet read for
`Bytes`). Built first: the view tier, decided package-wide beside the
fields of D15 of [ADR-views-v5](adr-views-v5.md). Still to build: the mixed
tier, which needs an either form of bytes in `nikaia-std` (a platform
primitive by ADR-platform-layer-v1 where it must be Rust); until then a
position both flow into keeps its declared `Bytes` and is refused as before.

## 5. Consequences

* **The text wall is down for the ordinary program.** A literal stands where a
  `String` is wanted; a view stands in a field, a result, a parameter, a `let`,
  a list, a set, a map and a `String?`, in a package's published fields and
  results as in its own (D22, D24); and what is refused is a foreign crate that
  keeps (D27) and the cases D25 lists, each with a reason and a paste-ready way
  out.
* **A position only text of its own flows into is a plain `String` below**,
  and compiles to the Rust it would without this record.
* **What it costs.** A literal kept beside text of its own: one allocation of
  its length, at its site — what `.to_string()` cost. A literal read, or kept
  where only views go: nothing (D29). A `String` handed to
  a reading parameter: a `&str` of two words where a `&String` was one. A mixed
  position, a published one included: one branch on a read, and nothing else
  anywhere; a published result that held a copy of a view so as to be one kind
  (`yaml`'s `Event.text`, #3162) no longer copies. A changed cut and a
  dead-source `replace` allocate nothing (D32, D34); a buffer kept for a small
  escaping part is shrunk, so the cost accepted is a `realloc` there.
* **Encoded text is compared, hashed and written where it is held** (D36-D37):
  a program that asks `e.text() == "Hamburg"` of a folded or escaped YAML
  scalar allocates nothing. Measured before the decision (callgrind,
  `benches/yaml`, events with checks off): on the large input 626,307 scalars
  are read and 36,626 of them (the folded `note`) have anything to decode;
  `yaml::fold` is 195.7 M of 3,812 M instructions, most of it the copy D22
  removes; on the scalars input every scalar is encoded and `fold` is 3.3 M of
  120.0 M. The benches compare no text, so the comparison itself is measured by
  a lookup case built with D36-D41.
* **`.to_string()` leaves code on text** (D8); a program that wrote it drops
  it, which changes nothing it prints.
* **The numbers that decided it:** 14 of the 22 `.to_string()` in `examples/`
  existed only to satisfy a type (D3); 81 test programs wrote
  `"…".to_string()`, which is what kept `.to_string()` from being refused on
  text (D8).
* **The help moves with the rule**: every text refusal names `.clone()`, and
  the one for a `ref String` parameter leads with the answer that copies nothing.
* Part I 2.2 states D1-D2, D28 and the tiers; Part III C.1 lists `NK1261`; Part I 2.3 states D3, D4 and
  D7-D8; Part III C.4's example, a view refused in a published field, moves with the build of D22 (#3162); Part I 2.2's tiers gain encoded text with the build of D36-D41.

## 6. What this does not decide

* **A three-state representation of text** (§3's option A, beyond literals
  and the ordinary view). What is left of it is text that outlives the buffer it
  views, which is the tether's question ([ADR-tether-v1](adr-tether-v1.md)).
* **When the yaml package decodes.** [ADR-yaml-1](adr-yaml-1.md) D11 decodes
  an escape in the grammar; whether its scalars are handed back encoded (D36)
  instead is the yaml record's change, made with the build.
* **The names of the cuts.** `before` / `after` / `between` are
  [ADR-text-positions-v3](adr-text-positions-v3.md)'s; until they are built,
  D32-D34 apply to `s[a..]` / `s[..<b]`.
* **Methods' arguments.** A method's arguments are not lent
  ([ADR-views-v5](adr-views-v5.md), `lends`), so D5 and D11 do not reach `obj.show(city)`
  and a literal argument to a method is constructed; both follow when methods
  lend.
* **Other types.** D25's explanation would serve a `Vec` view kept where a `Vec`
  is wanted; it is not decided here.
* **`ref T` for other types outside the C boundary** (`ref Array[T]`,
  `ref Vec[T]`, `ref` on a struct). D2 is decided for text; whether the same
  direction holds for every non-scalar `ref T` is open in
  [#628](https://github.com/Nikaia-Foundation/Nikaia/issues/628): unlike text,
  `ref` there also selects a view where the declared type alone would be a
  value of its own ([ADR-311](adr-311.md)'s `ref Array[T]`), so it is not
  redundant by the same argument. A word-sized scalar is decided:
  [ADR-views-v5](adr-views-v5.md) D4.
* **A text that is also a `char` sequence.** `chars()` is a `Seq[char]`
  ([ADR-105](adr-105.md)), unchanged.
* **A map built whole by `collect`.** Not a tier question: `collect` builds a
  list, and the checker accepting it into a declared map is
  [#208](https://github.com/Nikaia-Foundation/Nikaia/issues/208).
