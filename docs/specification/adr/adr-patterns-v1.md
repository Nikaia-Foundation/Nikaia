# ADR-patterns-v1: One Pattern Takes a Value Apart at a `let`, a `for` Head, a Parameter and a `match` Arm — `_` Ignores, `..` Is the Rest, `else` Is the Catch-All, and a Range Says Whether It Includes Its End: `a..=b` or `a..<b`

**Status:** Accepted
**Date:** December 27, 2026
**History:** the records this one replaces are archived in [`docs/history/adr`](../../history/adr/README.md); read them only for how the decision was reached
**Answers:** what may be written where a value is taken apart, and what each
form promises; and
[#5963](https://github.com/Nikaia-Foundation/Nikaia/issues/5963) (*a range says
whether it includes its end*)
**Supersedes / Related:**
[ADR-match-coverage-v1](adr-match-coverage-v1.md) (when a `match` is complete; D19 to D21 and D46 lean on it);
[ADR-tuple-assignment-v1](adr-tuple-assignment-v1.md) (a tuple on the left of `=`, which assigns and does not bind);
[ADR-views-v5](adr-views-v5.md) D2, D3 and D24 (`keep` and `mut` on a parameter, `mut` in a `let` and a `for` head), D5 (a `let` over a place is a view, which D8 keeps);
[ADR-279](adr-279.md) (nullable types) and [ADR-382](adr-382.md) D1, D2 (a test that proves a `T?` is set);
[ADR-collections-v4](adr-collections-v4.md) (a range is a value that may be named and is walked as a sequence; D33, a view of a list; D42, what is handed over, which D23 reads);
[ADR-text-representation-v2](adr-text-representation-v2.md) D7 (no copy the program did not write);
[ADR-async-v7](adr-async-v7.md) (a tuple of `async` values, which a `let` takes apart) and [ADR-149](adr-149.md) (a channel's `(tx, rx)`);
[ADR-037](adr-037.md) D6, D7 (the sharing floor a destructure leaves alone);
[ADR-140](adr-140.md) (one meaning, one spelling);
[ADR-132](adr-132.md) (what `else` reads as);
[ADR-203](adr-203.md) (an `enum`'s variants in the ledger);
[ADR-231](adr-231.md) (what a walk hands its lambda);
[ADR-246](adr-246.md) (a `match` through a boxed part);
[ADR-345](adr-345.md) D2, D3 (`process::Exit`);
[ADR-258](adr-258.md) (the four weights);
Part I 2.1, 3.3, 3.4, 5.3, 6.5, 8.1.2; Part II 12.5; Part III 13.5, 17.1, C.1, C.3 and C.4

## 1. Question

**What may a program write where a value is taken apart — at a `let`, at a
`for` head, at a parameter and at a `match` arm — and what does each form
promise?**

These questions meet there:

* Part I 8.1.2's `let (user, rights, prefs) = (async …, async …, async …)` and
  Part II 12.5's `let (tx, rx) = …` need a `let` that takes more than one name.
  How deep may it go, may a `for` head and a parameter do the same, and may
  either name a variant, which can fail to match?
* A value that arrives and is not wanted needs a way to be ignored without a
  name nobody reads, and that way must not *discard* a value the source says is
  *bound*, as Rust's `let _ =` does.
* A `match` needs more than a literal and a path with bindings: tuples,
  alternatives, guards, nesting, lists, the nothing of a `T?`, a variant whose
  values the arm does not read.
* The catch-all arm needs a spelling that is not the ignore pattern's, and a
  `match` missing a case must be refused in this compiler's words.
* `match s { Shape::Named(n) => … }` must not move the `String` out of `s` where
  the arm only reads it, or a second read of `s` is a correct program refused.
* `for i in 0..3` runs four times in Kotlin and three times in Rust. A range
  stands in a pattern, a `for` head and a cut, and has to mean one thing in all
  of them. Does the reader see from the range which end it takes?

They are one record because they are one construct read from two ends: what a
pattern may be, which character means what inside it, and what a binding takes.

## 2. How others do it

| Language | Its answer | What transfers |
| :--- | :--- | :--- |
| Rust | Any pattern that cannot fail at `let`, `for` and a parameter, nested; full patterns at `match`; `_` is the *wildcard* and `let _ = x` drops a temporary at once; a guard is `if`; `E::V(..)`, `[a, rest @ ..]`; a `match` on a place binds by value and moves | The lowering of every shape here. Not `let _ =` as a drop, not `rest @ ..`, not moving by default |
| Python | Nested tuple targets at assignment and `for`; list patterns in `match`; a tuple parameter was removed in Python 3 (PEP 3113), because a signature is asked at run time and the pattern had no name | Nesting. The removal does not transfer: here the ledger names the parts (D50) |
| Kotlin | A lambda takes a pair apart in brackets, one level; a function does not | The brackets as the mark |
| Swift | Tuple patterns nest at `let` and `for`; a closure takes a tuple apart in brackets (SE-0110); `case .v` ignores a payload | The same |
| Haskell, OCaml, Elixir | A sequence is matched by its elements, first and rest | List patterns (D42, D43) |

How a range says which end it takes. `for i in 0..3` was run in the first four;
the other rows are from memory, not checked against a manual.

| Language | Includes the end | Excludes the end | `0..3` gives |
| :--- | :--- | :--- | :--- |
| Rust 1.101 | `..=` | `..` | 0 1 2 |
| Zig 0.17.1 | `...` (`switch` only) | `..` | 0 1 2 |
| Kotlin 2.1.0 | `..` | `..<` | 0 1 2 3 |
| Ruby 3.3.6 | `..` | `...` | 0 1 2 3 |
| Swift | `...` | `..<` | no such form |
| Odin | `..=` | `..<` | not checked |

The bare `..` means one thing in half of them and the other in the rest, so no
reading of it can be expected of a newcomer. `..=` and `..<` are read the same
way wherever they exist.

## 3. Options, weighed

### A range's end

```nika
for i in 0..3 { … }     // A: 0 1 2 3     B: 0 1 2     C: refused, naming both forms
for i in 0..=3 { … }    // A: refused     B: 0 1 2 3   C: 0 1 2 3
for i in 0..<3 { … }    // A: 0 1 2       B: refused   C: 0 1 2
```

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** `..` inclusive, `..<` exclusive | The common range writes the extra character, the rare one is short. | A forgotten `<` builds and goes one too far; the developer finds it. | None. | One meaning per spelling, but `..<` refused in a pattern. | Silent: a value too many. |
| **B** `..=` inclusive, `..` exclusive (Rust) | The rare range writes it. | A forgotten `=` builds and stops one short. | None. | One meaning per spelling. | Every program that wrote `..` changes meaning and still builds. |
| **C** `..=` inclusive, `..<` exclusive, no bare form | An inclusive range writes one character more. | A forgotten character is an error that names both forms. | None. | One meaning per spelling, in every place. | An old program is refused, never changed silently. |

**The number that decided:** in this repository's `.nika` files about 3300
ranges are `..<` and about 85 a bare `a..b` (a text search). The short form
belonged to the rare case, so leaving a character out turned the common range
into the other one. It happened three times in `scripts/`: a line capped at
160 bytes had 161.

| Also rejected | Why it lost |
| :--- | :--- |
| A warning on a bare range in a `for` head | `let range = 0..3` and then `for i in range` shows no `..` in the head |
| `..` exclusive in an expression, inclusive in a pattern | Both forms parse in both places and mean different things |
| `..<` refused in a pattern, its end moved instead (`200..298`) | The one place where the end the program means cannot be written; for a `char` there is no arithmetic a reader does in the head |

### The rest

| Question | Rejected | Why it lost |
| :--- | :--- | :--- |
| How much a binding site takes apart | A variant in the head | It can fail to match, and a binding has no branch to go to; that is `match`'s job (D27) |
| | Only a `for` head nests; or one level of nesting | The `let` would take a tuple apart differently from its neighbour; the second level is no different in kind from the first (D1) |
| | A second statement for several names | A walk that has to remember it is a walk that will forget it (D2) |
| | Ignoring `let (a, b): T` | It drops something the author wrote (D4) |
| A parameter | No pattern, `let (a, b) = pair` in the body | One more line per lambda over pairs, and the one binding place without a pattern (D47) |
| | A pattern in a lambda only | A form a lambda has and a function not; two rules where one does |
| | `fn(a, b)` takes a pair apart by count | The meaning would follow an inferred type: a changed item type turns a destructuring into an arity error or back |
| What `_` is | A name | `let _ = f()` then means *discard* below and *bind* above |
| | Rust's `let _ = expr` to time a drop | A reader cannot see in it the one thing it is used for; a resource is closed by name or ends with its scope (D7) |
| | Refusing `let _ = expr` | It ignores a value that arrived, as in every other position of `_`; an option of `main` has no other form, since its name is the flag's |
| | `let _ = expr` holding its value to the end of the block | `_` would keep in one place what it ignores in all others |
| | `_name` or an annotation for *bound but unused* | An underscore more or less would decide whether a file stays open (D26) |
| A guard's word | `where` | A second word for a condition (D11) |
| The catch-all arm | `_` | Nothing arrives at that arm, so the ignore pattern's character says the wrong thing (D16) |
| | A new word | `else` is reserved and already means this (D18) |
| Coverage | Leaving it to `rustc` | The reader gets the backend's words on a Nikaia line (D19) |
| | Refusing where the type is unknown | A refusal on a guess is a correct program refused (D21) |
| An arm's bindings | `match &s` | Every binding a reference, numbers too: `r > 0` compares `&i64` with `i64` |
| | `match s.clone()` | A copy the program did not write |
| A struct pattern's field | The shorthand only, a rename written as a `let` in the arm | It covers renaming, not testing a field or reaching into it (D25) |
| | Renaming only, `field: name` | A second rule for the part after the `:` where D10 has one |
| An enum of one variant | Tuple structs | A second kind of struct whose fields have no names; the one-variant enum already is that type (D31) |
| | `Exit` as a struct with `{ code }`; a better name for the variant | Fixes one type; still two names where one says it |
| | A short form for a unit variant in a pattern | A bare name would sometimes bind and sometimes match (D32) |
| A variant whose values are not read | `E::V` without brackets matching any payload | An arm written for a unit variant would go on matching silently after the variant gains values (D35) |
| | One `_` per value | The arm breaks at each change of the variant, though it reads none of them |
| The nothing of a `T?` | Nullables stay out of `match` | With three or more cases an `if` nests around a `match` over `x ?? <a value that cannot occur>`, whose fallback is dead code that reads as if it mattered (D37) |
| A list | `len()` and indexes | Each index is a panic away from a disagreeing check (D42) |
| | Fixed lengths only; `..` without a named rest | First-and-rest is the common shape; recursion over the tail would be left to index arithmetic |
| | Rust's `rest @ ..` | `@` is in no other pattern of the language (D43) |

## 4. Decision

### Binding names

### D1 — A `let` and a `for` head take a name, or one tuple pattern that cannot fail, nested as deep as it is written.

```nika
let (user, rights, prefs) = (async user(id), async rights(id), async prefs(id))   // Part I 8.1.2
let (tx, rx) = channel::bounded(100)               // Part II 12.5
let (a, (b, c)) = (1, (2, 3))
for (name, (line, col)) in places { … }
for (key, (_, count)) in totals { … }
```

The pattern is a name, `_`, or a parenthesised list of two or more patterns.
`(p)` is `p`. Each name takes the part at its position; a part whose type is not
known is `?`. It is not a pattern language: what can fail to match is
`match`'s (D27).

### D2 — One form of `let`, read by every reader of the tree; an analysis that cannot answer for several names declines.

A `let` holds a pattern of names, so every walk of the tree has to say what it
does with several. The checker binds each name to the part at its position, or
to `?`; the emitter writes Rust's tuple pattern; `views` marks every name a
carrier. Three decline, each on the safe side: `contracts::order` goes opaque
rather than reorder a statement binding several names, `contracts::sharing`
records no handle so each part stays at [ADR-037](adr-037.md) D6's atomic floor,
and `dsl` skips, because a deferred block is one value.

### D3 — A tuple's width is compared with the names where it is known for certain, `NK1283`; where it is not, nothing is claimed.

A tuple of another width, or a value that is certainly no tuple, is refused. A
value whose type this compiler cannot see is `?`, and refusing a destructure of
one would refuse a correct program ([Part III C.4](../30-nikaia-tooling.md)).

### D4 — A written type on a destructuring `let` is refused, `NK1136`.

`let (a, b): T = …` cannot say which name `T` is about; refused rather than
ignored.

### D27 — A variant in a `let`, a `for` head or a parameter is refused, `NK1259`, naming `match`.

`let Ok(v) = result` and `for Ok(v) in results` can fail to match, and none of
these sites has another branch. The refusal says to take the value apart with a
`match`.

### Ignoring a value

### D6 — `_` is the ignore pattern, and it stands where a name would be bound.

```nika
let (name, _) = pair()                      // a position of a destructured tuple
fn handle(event: Event, _: Context) { … }   // a parameter a shape dictates
xs.map fn(_, value) { value * 2 }           // a lambda's argument
match point { (0, _) => "on the axis", else => "off it" }   // a part of a pattern
```

`_` means *ignore a value that arrived* — neither bind it nor use it — and is
not called a wildcard. It is not a name: `_count`, `_0` and the `_000` of
`1_000` still are. Two `_` in one list are fine, and a parameter written `_`
still carries its type. The whole `match` arm is **not** one of its positions:
that arm is `else` (D16).

### D7 — `let _ = expr` ignores the value of `expr`, and `_` is never a value.

```nika
fn main(stats: bool = false) throws {
    let _ = stats          // accepted on the command line, not used
    println("hi")
}
```

`expr` is evaluated and its value is ignored, as D6 says it: nothing is bound
and nothing is held. A name on the right is read and not moved, so an unread
parameter written this way draws no warning. A value the line made ends with the
line (D8), as it does where `expr` stands alone; a `Cleanup` it has is parked
there and settled where [ADR-297](adr-297.md) D2 settles it.

**Where such a value has something to end, it is a warning, `NK1144`.** A value with a
`Drop` or a `Cleanup`, its own or one it holds, as a file being written has, ends
on that line, and what follows runs without it. The message says so and names
the two ways out: a name keeps the value until the end of the block, `expr`
alone lets it go on purpose. Where the type is not known, nothing is said. A
part a tuple ignores, `let (a, _) = …`, is not warned about.

`x + _` does not parse.

### D8 — What `_` ignores is not moved, and a temporary it belonged to ends with the statement.

`let (a, _) = place` binds `a` and nothing else, so [ADR-views-v5](adr-views-v5.md) D5's
view rule holds: where `a` is only read, the place is not moved.

### D9 — `_` lowers to Rust's own `_`, so no binding exists below to warn about.

An ignored parameter is `_: Context` in the ledger's signature column, and its
`keeps` answer is never *kept*, so a caller lends it.

### D17 — `_` stands at every position where a value did arrive: a tuple's, a parameter's, and a part inside a pattern.

These are D6's positions, and the catch-all arm is not among them.

### D26 — A name that keeps a value with something to end is not *unused*.

`let out = fs::create(path, root)` keeps the file until the end of the block, and a
name may be there for that alone, so no warning says that nothing reads it. It covers the values
D7 warns about, by the same rule. Every other name nobody reads is still warned
about, and the warning's help is to read it, to remove it, or to ignore the
value with `_`. It never proposes a name that starts with `_`: that is a name
like any other (D6).

### The shapes of a `match` pattern

### D10 — Beside a literal, a name and a variant, `match` takes a tuple, an or-pattern, a range, a guard, a nested pattern, and `..` for a struct's rest.

```nika
match point {
    (0, 0) => "origin",                       // a tuple
    (0, y) | (y, 0) => "on an axis",          // an or-pattern
    (x, y) if x == y => "diagonal",           // a guard
    else => "elsewhere",
}

match code {
    200..=299 => "ok",                         // a range, its end included (D28)
    else => "other",
}

match event {
    Event::Click(Point { x, .. }) => x,         // nested, and `..` for the rest
    else => 0,
}
```

A tuple pattern's parts are patterns, so nesting is recursion. Every
alternative of an or-pattern binds the same set of names, `NK1155`, because the
arm's body does not know which one matched. The guard stands on the arm, not on
an alternative. `null` is D37's, a list D42's.

### D11 — A guard is `if`.

### D25 — A field in a struct pattern takes a pattern: `field: pattern`, and `field` alone is `field: field`.

`Point { x: 0, y }` matches where `x` is `0` and binds `y`; `Move { x: px, .. }`
binds the field `x` to the name `px`; `Shape::Circle { center: Point { x, .. }, .. }`
reaches inside. The part after the `:` is any pattern, read as D10's parts are:
a bare name binds, a path with `::` names a variant, a literal is a value.

A variant's parts are destructured the same way whether they have names or
positions. With the shorthand alone, `Expr::Binary { op: BinaryOp::Add, lhs, rhs }`
would have to be a guard or a second `match`; two fields of the same name could
not be bound in one pattern (`(Pair { name: a, .. }, Pair { name: b, .. })`);
and an or-pattern over differently named fields could not bind one name for both
(`Shape::Circle { r: size } | Shape::Square { side: size }`). Rust, OCaml,
Haskell, Scala, Python, C# and JavaScript have this form. It lowers as Rust
writes it.

In a pattern, `x: px` reads the other way round from a struct literal, where
`x: px` gives the field the value `px`. Rust and JavaScript have the same
asymmetry.

### Ranges

### D28 — A range with an end says whether it includes it: `a..=b` includes `b`, `a..<b` stops before it — in a `for`, a cut, a value and a pattern.

```nika
for i in 0..<n { … }                // 0 to n - 1
for day in 1..=31 { … }             // 1 to 31
let head = line.bytes[0..<157]      // 157 bytes
let r = 1..=3                       // a range is a value; it keeps its end's reading
match code {
    200..=299 => "ok",
    300..<400 => "moved",
    else => "other",
}
```

`..=b` and `..<b` without a start read the same way. A range pattern that holds
no value, `9..=5` or `5..<5`, is refused: its arm could never be taken.

A range without an end, `xs[1..]`, has no end to include and is written with
`..`. So are the rest of a struct, a list, a tuple or a variant (D10, D43, D44)
and the spread of an argument list: none of them is a range.

### D29 — A bare `a..b` keeps its meaning, the end included, and is warned of; `nikaia fix` writes `a..=b`.

"This range doesn't say whether it includes its end." The help says that it
does, and names both forms: `..=` to say so, `..<` to stop before it. This is
`NK1434`, a warning, in all four places of D28 and for `xs[..b]`. A program
written before the two forms builds and gives the result it gave.

### D30 — The old form never takes the other meaning, and the change that warns of it moves the corpus.

`nikaia fix --only NK1434` turns every `a..b` of a program into `a..=b`, which
changes nothing it does. The compiler's sources, the packages, the tests and the
pages are moved in the change that adds the warning, so none of them teaches the
old form.

### The catch-all, and when a `match` is complete

### D16 — A `match`'s catch-all arm is `else`, and `_` in that position is refused, `NK1150`.

```nika
match code {
    200 => "ok",
    404 => "not found",
    else => "other",
}
```

The message names the replacement.

### D18 — `else` costs no word, and lowers to Rust's `_`.

It is reserved already and already reads as *the branch taken when nothing
before it matched* ([ADR-132](adr-132.md)).

### D19 — A `match` covers every case, and the refusal is this compiler's, `NK1151`.

```nika
match op {
    Op::Plus  => a + b,
    Op::Times => a * b,       // complete: the enum has two variants
}
```

What "every case" is stands in
[ADR-match-coverage-v1](adr-match-coverage-v1.md) D1 to D3: every value of the
subject's type reaches an arm, judged through every level of the patterns. A
**guarded arm covers nothing**, since the values its guard turns away reach the
arms below. A range covers the values D28 says it holds.

### D20 — A bare name is a catch-all, and covers.

`other => …` binds and matches anything, read by the same rule as `else`.

### D21 — Where the scrutinee's type is not known, nothing is claimed.

The backend's answer stands until the type is known
([Part III C.4](../30-nikaia-tooling.md)). This is the one place the rule is
weaker than it reads.

### What an arm's binding takes

### D22 — Over a place the function owns, an arm's bindings are typed from the variant.

A name, or a field of one, that is not itself a view: a positional variant's
parts in order, a variant with named fields by name, a library's variants from
its ledger entry. A temporary and a view's parts are unchanged. A binding the
variant does not type — inside a nested pattern or an or-pattern — stays as it
was. An or-pattern types a name where its alternatives agree, each narrowed on
its own: a `T?` an earlier `null` arm left set is its `T` there (#1127), so
`R::A { name, .. } | R::B { name, .. }` after `R::A { name: null, .. }` binds
`name` as the `String` both give it.

### D23 — A part that does not copy and that the arm only reads is lent, so the place is whole after the `match`.

It is `ref n` below. The arm **keeps** the part — and takes it — where it hands
it to something that keeps it (a `push`, a field, a rename, a callee whose
`keeps` says so, [ADR-collections-v4](adr-collections-v4.md)), calls a method on it that changes or
takes it, assigns to it, or returns it or hands it back as the arm's value. A
number, a `bool` and a `char` are copied as before.

### D24 — The typing is the checker's everywhere it reaches.

A method on a bound part resolves, so what it pauses, fails with and touches is
counted where it was *unknown*.

### An enum of one variant

### D31 — An enum with exactly one variant is written by the type's name alone.

At the value and in a pattern, whatever the variant holds:

| the variant | long form | short form |
| :--- | :--- | :--- |
| positional | `Exit::Code(c)` | `Exit(c)` |
| named fields | `Pos::At { x, y }` | `Pos { x, y }` |
| nothing | `Unit::Only` | `Unit` (at the value) |

The short form is the long form: the same value, the same pattern, the same
lowering. The long form stays valid. With one variant nothing is ambiguous, and
the variant's name is noise at every use. Rust's tuple struct and newtype, and
Haskell's `newtype`, write such a value by the type's name.

### D32 — Nothing the short form is written like changes meaning.

* **A call.** `Exit(c)` is a call when `Exit` names a function, a value when
  it names a one-variant enum. A name means one thing in a package: a
  function and a type of one name are refused (`NK1148`), so the name decides.
* **A struct literal.** `Pos { x, y }` builds a struct when `Pos` is a
  struct; a type name is a struct or an enum, never both.
* **A binding.** In a pattern a bare name still binds (Part I 3.4); a unit
  variant's short form is a value only. A pattern for it is the long form, or
  `else`, which matches the only value there is. A short form with parentheses
  or braces, or with `::` before the type (`process::Exit(c)`), is never a
  binding, so it is the variant.

### D33 — A short form for an enum of several variants is refused: `NK1252`.

The message names the variants and offers the long form
(`Shape::Circle(r)`). This is what a short form becomes when its enum gains a
second variant: adding a variant is a breaking change (Part I 7.1),
and the refusal says at each site which variant was meant.

### D34 — `process::exit(code)` throws `process::Exit(code)`.

*Superseded by [ADR-exit-v1](adr-exit-v1.md) D2: `exit` is no error. Not built yet.*

[ADR-345](adr-345.md) D3's error, written short.

### A variant whose values the arm does not read

### D35 — `E::V(..)` matches the variant whatever values it carries.

`..` alone in a variant's brackets stands for all of its values and binds
none. It lowers to Rust's `E::V(..)`. A `match` that names `E::V(..)` covers
`E::V` as `E::V(_, _, _)` would. It is the struct pattern's `..` applied to a
variant: the arm states that it reads nothing, and it stays valid when the
variant's values change.

### D36 — On a variant without values, `E::V(..)` is refused: `NK1255`.

There is nothing for the rest to stand for; the pattern is `E::V`.

### `null` in a `match` over a `T?`

### D37 — `null` is a pattern; the other arms match the `T`.

In a `match` over a `T?`, `null` is the arm taken where the value is not set.
Where a `match` has a `null` arm, every other arm is matched against the `T`
inside: a bare name binds the plain `T`, a literal compares with the value
(`0 =>` over an `i64?`), a variant names one of the `T`'s variants, and a
guard works as on any arm (`null if c =>`).

```nika
match count {
    null => "unknown",
    0 => "none",
    n if n > 9 => "many",
    n => f"{n}",
}
```

**A position of a tuple narrows on its own.** In a `match` over a tuple, a bare
name at a position whose type is a `T?` binds the `T` once the arms before it
have taken every value with `null` at that position that its own arm would
match: an unguarded earlier arm has `null` there, and at each other position
either `_` or a bare name, or the same `null`, variant or literal this arm has
there. A literal counts like a variant, since it is one fixed value: after
`(false, null)`, `(false, why)` binds `why` as the `T`. A variant or a literal
at a `T?` position (`(Color::Red, n)`) meets only set values and is matched
against the `T`. A tuple is matched as a struct whose fields are its positions.

```nika
match (a, b) {
    (null, null) => "none",
    (null, y) => f"b {y.len()}",   // `y` is a `String`: `(null, null)` came first
    (x, _) => f"a {x.len()}",      // `x` is a `String`: `(null, y)` took the rest
}
```

Without such an arm the name binds the `T?` as before: after `(null, null)`
alone, `(x, _)` still meets `(null, "b")`. A guarded arm before takes
nothing (D38), and no new pattern says "set": a guard that proves it
(`(x, _) if x != null`, [ADR-382](adr-382.md) D2) or the `null` arms before say it.

The principle is [ADR-382](adr-382.md) D1's: where the compiler has proved the
value is set, it is a `T`. An arm after the nothing has been given its own arm
meets only values, so the name it binds needs no `??`.

### D38 — A `null` arm and a catch-all are a complete `match`.

Over a `T?` with a `null` arm, the nothing is covered by an unguarded `null`
arm or by `else`, and the rest is counted against the `T` as any `match` over
a `T` is (D19). A guarded `null` arm covers nothing, as no guarded arm does.
What is missing is `NK1151`. It is the rule of every other `match` with one case
added to it.

### D39 — `null` over a value that is never `null` is refused, `NK1256`.

A `null` arm in a `match` over a type that is not a `T?` can never be taken,
and is refused rather than ignored: it is a misreading of the type, and it would
also change what the other arms bind. Where the subject's type is not known,
nothing is claimed.

### D40 — `null` lowers to `None`, and the arms beside it to `Some(…)`.

`null` is `None`; every other arm but `else` is `Some(<pattern>)`. In a
tuple, `null` at a `T?` position is `None`, and a position D37 matches
against the `T` is `Some(<pattern>)`.

### D41 — `Some` and `None` are not Nikaia; a pattern that names them is refused.

A `T?` has no constructors in the language: its nothing is `null`, its value is
the `T` itself. So `Some(x)` and `None` are not patterns of a `T?`, whatever
arms stand beside them; the compiler refuses each with its own code and the help
writes the Nikaia form (`Some(x) =>` is `x =>`, `None =>` is `null =>`). Over a
type of the program's own that declares a variant called `Some` or `None`, the
name is that variant's, as any other.

A pattern the language does not have, taken as an unknown variant, would bind an
untyped name and pass or fail by accident.

### Lists, and `..` as the rest

### D42 — A list pattern matches a list element by element.

`[]`, `[x]`, `[a, b]`, `[Op::Times, n]` match a `Vec[T]`, an `Array[T]` or a
view of either whose length is the number of parts, each part a pattern
against an element of type `T`. `[first, .., last]` and `[h, ..]` match any
length at least the number of named parts; the `..` binds nothing. The shape
*is* the length check, so no index is left to panic.

### D43 — `..rest` binds the remaining elements as a view of the list.

`[h, ..rest]` binds `rest` to the elements the other parts do not name. It is a
view of the list ([ADR-collections-v4](adr-collections-v4.md) D33) under the
rules of every view: it may be read and lent, and keeping it beyond the list is
refused as for any view. A named rest exists only in a list pattern. A copy of
the tail would make every step of a recursion cost the rest of the list.

### D44 — A positional `..` in a tuple or a variant is the remaining values.

`(a, ..)`, `(.., z)` and `E::V(a, ..)` match as a list pattern does: the parts
before `..` from the front, those after it from the back, the rest bound to
nothing. `E::V(..)` (D35) is the case with no named part. Naming more parts than
the variant carries is `NK1253`. One spelling, one meaning: `..` is *the rest*
in a struct, a list, a tuple and a variant.

### D45 — At most one `..` per pattern: `NK1258`.

`[a, .., b, ..]` does not say which elements each rest takes.

### D46 — A `match` with list patterns is complete by the lengths they take; it lowers over a slice.

[ADR-match-coverage-v1](adr-match-coverage-v1.md) D2 says which lengths a list
pattern covers; what is missing is `NK1151`. The lowering matches the subject as
a slice, `match &(x)[..] { [a, .., z] => …, [h, rest @ ..] => … }`, which leaves
the list where it was.

### A parameter that takes a tuple apart

### D47 — A positional parameter may be one tuple pattern that cannot fail, in a function and in a lambda.

```nika
fn dist((x, y): (f64, f64)) -> f64 { … }
pairs.iter().filter(fn((name, v)) { v > 1 })
```

The pattern is D1's. A function writes the type of the whole parameter after it,
as for any parameter; a lambda's is the item the place hands it. A variant is
`NK1259` (D27). An option, which a call names, is never a pattern. A `let`, a
`for` head, a lambda's and a function's parameter all bind names to a value; one
pattern for all four is one rule to learn, and brackets mark it, so nothing is
decided by a type the reader does not see.

### D48 — The parameter is one parameter.

The function's type, its count of arguments and every caller see one
parameter of the tuple's type: `fn((String, i64)) -> bool`. The pattern binds
names inside the body and is seen nowhere else. `fn(a, b)` stays two arguments,
and a lambda with two names that is handed one tuple stays `NK1101`, whose help
writes the pattern: `fn((name, ty))`.

### D49 — `mut` and `keep` belong to the whole parameter.

`(a, b): (String, i64)` lends each part as a view of the argument's part;
`mut (a, b): …` makes each part changeable, and a change reaches the caller as
for any `mut` parameter; `keep (a, b): …` keeps the whole argument. `ref` is not
written ([ADR-views-v5](adr-views-v5.md) D4).

### D50 — The ledger names a pattern parameter by its parts.

The `signature` writes the pattern as the source does, and every other key that
names a parameter (`keeps`, `returns`, `throws`' `from(p)`, `code`, `maps`,
`views`, `touches`, `sharing`) names a part by its name, which is unique in the
function. A caller reads a part as the component of its argument at that
position. A message names such a parameter as it is written.

### D51 — It lowers as a parameter with a name of the compiler's and a `let`.

The parameter takes a name nobody can write, and the body begins by taking it
apart, with D1's lowering; a part of a borrowed tuple is read as the
`for` head reads it. It is one lowering for every kind of parameter, and none
that depends on how Rust spells patterns in a signature.

## 5. Consequences

* A tuple is taken apart by name at every place that binds, instead of by
  `r.0`, and by the same pattern.
* A reader who sees `_` knows a value arrived and was ignored on purpose; one
  who ignores a file that way is told that it is closed on that line.
* A reader who sees a range knows which end it takes without knowing the
  language. It costs one character on an inclusive range; a bare range written so
  far runs as before and is warned of until `nikaia fix` has moved it.
* `..` is left with the meanings that have no end: *from here on* in a cut, *the
  rest* in a pattern, and the spread of an argument list.
* `match` and `if` say *otherwise* with one word, and `_` has one reading.
* A `match` over a name that only reads leaves the name usable; a part kept is
  taken, as any hand-over is.
* An arm that only asks which variant arrived does not change when the variant's
  values do.
* A shape is said as a shape and not as `len()` with indexes.
* **What it costs:** a pattern on `let`, `for` and a parameter read by every
  walk, the ledger's readers included, which map a part's name to its
  argument's component; and the refusals `NK1136`, `NK1144`, `NK1150`, `NK1151`,
  `NK1155`, `NK1252`, `NK1253`, `NK1255`, `NK1256`, `NK1258`, `NK1259`,
  `NK1283` and those of D28 and D41; and the warning of D29.

## 6. What this does not decide

* **A type on one part of a destructuring `let`** (`let (a: i64, b) = …`):
  written nowhere, and a decision when it is.
* **What `contracts::order` and `contracts::sharing` decline** (D2): deliberate
  holes on the safe side, closed by carrying several names, not by a new rule.
* **A binding with `@`** (`n @ 1..=5`).
* **A range the type cannot hold** (`0..=300` over a `u8`).
* **`else` with a guard** (`else if x > 0`), which nobody writes and a guarded
  pattern covers.
