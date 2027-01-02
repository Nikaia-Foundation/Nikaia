# ADR-mutability-v1: Without `mut`, Nothing Changes, Not Even Inside

**Status:** Accepted
**Date:** January 2, 2027 (owner)
**Answers:** Is deep immutability the default of a binding, and does one word,
`mut`, cover every way a value can change? And how does a function ask for a
value nobody changes while it runs?
**Supersedes / Related:**
* The record it replaces, now in [`docs/history/adr/`](../../history/adr/README.md):
  a deep `immutable` at a binding, which only who knew the word wrote.
* [ADR-views-v5](adr-views-v5.md) D2, D17: a parameter is lent unless it
  says `keep`; a lent code parameter takes a lambda that changes what it
  captures. Kept as they are. D24's `mut` on one name of a pattern reaches a
  `match` arm (D4).
* [ADR-async-v7](adr-async-v7.md): a child task borrows what was bound outside
  its group, a free task takes what it uses. Kept as it is (D12).
* [ADR-once-field-v1](adr-once-field-v1.md): `Once[T]`, set once and never changed after.
* [ADR-351](adr-351.md) D8: no global state.
* [ADR-contracts-v1](adr-contracts-v1.md) D15: `NK1208`, a contract changed in the breaking direction.

## 1. Question

`let x` promises today that the name is not assigned again. A `SharedMut`
inside the value may still change, and nothing at the binding says so:

```nika
let server = make_server()
server.visit()              // raises a counter inside `server`
```

A reader takes `let` for "this does not change". `immutable` makes that true,
but only for a program whose author knew to write it. Should `let` itself keep
the promise, and is one `mut` enough for the values that do change?

## 2. How others do it

| Language | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| D | `immutable` and `const` are deep, opt-in, and part of the type; no mutable field inside | a lazy cache and a mutex do not fit in a `const` object; `const` and generic code do not go well together | [const FAQ](https://dlang.org/const-faq.html), [J. M. Davis, 2018](https://jmdavisprog.com/articles/why-const-sucks.html) |
| Rust | `let` is the default and shallow: `Cell`, `Mutex` change behind it | the reader cannot rely on `let`; a type that gains interior mutability can break its users | [std::cell](https://doc.rust-lang.org/std/cell/index.html), [RFC PR 3633](https://github.com/rust-lang/rfcs/pull/3633) |
| Swift | a `Mutex` must be bound with `let`; `var` is refused, since it stands for exclusive access | `let` says nothing about change inside | [SE-0433](https://github.com/swiftlang/swift-evolution/blob/main/proposals/0433-mutex.md) |
| Hylo | `let` is strict; the language tour shows no shared changeable state | the question of a shared counter is not answered there | [bindings](https://docs.hylo-lang.org/language-tour/bindings) |
| Midori | permissions are deep; `immutable` is the default for primitive types, `mutable` for all others | | [J. Duffy, 2016](http://joeduffyblog.com/2016/11/30/15-years-of-concurrency/), read in part |
| Clojure | a value never changes; what changes is a reference to values | | [Values and Change](https://clojure.org/about/state) |
| Java with Glacier | deep immutability of a class, opt-in | a cache inside an immutable class could not be expressed; lazy initialisation is named as the way out | [Coblenz, 2020](https://cseweb.ucsd.edu/~mcoblenz/assets/pdf/Dissertation.pdf) |

None of these makes deep immutability the default of every binding while
keeping shared changeable values in the language. Haskell, Erlang and Python's
PEP 795 were not examined.

Evidence that depth helps: in the Glacier study (20 Java programmers, 10 per
group) nobody enforced immutability correctly with the shallow `final`; with
the deep annotation 10 of 10 did in the first task and 9 of 10 in the second.
It tested an opt-in annotation, not a default.

**What transfers.** A cache needs a way out (`Once[T]`, D3). The promise should
belong to the binding and not to the type, or it spreads through every
signature. `mut` must not mean "exclusive" alone, or it cannot stand on a
lock (D5).

**The strongest objection** is N. Matsakis's, who proposed dropping `let mut`
from Rust: users have to write `mut` on things they do not change directly
([2014](https://smallcultfollowing.com/babysteps/blog/2014/05/13/focusing-on-ownership/)).
D1 asks for exactly that on `let mut server`, on purpose: the word is for the
reader, and the refusal names the part inside that asks for it.

## 3. Options, weighed

### Option A — nothing changes

```nika
let server = make_server()          // may change inside
immutable limits = load_limits()    // does not
```

### Option B — `let` is deep, and two words say who changes

```nika
let mut total = 0                   // I change it
let shared server = make_server()   // others may
```

### Option C — `let` stays shallow; the door at the use is the sign

```nika
let server = make_server()
server.hits.update fn(mut v) { v += 1 }   // visible here
server.visit()                            // not visible here
```

### Option D — `let` is deep, and `mut` is the one word

```nika
let limits = load_limits()          // nothing changes
let mut server = make_server()      // something may
```

### Weighed

| | D1 the special case pays | D2 the compiler works | D3 no cost for the common case | D4 consistent | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | no: the common, constant value needs the long word | the author has to know the word | free | two kinds of "does not change" | nothing to undo |
| **B** | yes | asks the author to say what the type already says | free | two words for one question | a word to remove |
| **C** | yes | nothing to write | free | yes, but `let` keeps half a promise | nothing to undo |
| **D** | yes: the value that changes carries the word | the compiler finds the part inside | free | one word, one question | programs drop a `mut` that is no longer needed |

A search of the source text shows how rare the special case is: about 50 of
50,000 `let` lines of the compiler, and 3 of 160 in `examples/`, make a
`SharedMut` or `Locked` or a channel in the line itself. A value that holds one
inside a struct is not in that count.

## 4. Decision

**Option D.** A loses because the promise holds only where somebody thought of
it. B loses because who may change a value is already said by its type. C
loses because `server.visit()` changes what `let` seemed to fix.

### D1 — A binding without `mut` holds a value nothing in which changes

Neither the name nor anything reachable from the value changes while the
binding holds it. A value that *can change inside* (D2) is bound with
`let mut`; `let` is refused and the message names the part:
`server.hits` is a `SharedMut[i64]`.

Giving a value away is not a change: `let s = build(); return s` stands.

The promise is the binding's that **holds** the value. A `let` whose right side
is a place, `let s = servers[0]`, looks into a value something else holds; it
promises what a parameter promises (D4).

What lies outside the program - a file, the clock, a database - is not inside
a value. Code in `unsafe` that changes a fixed value through a raw pointer
breaks the promise, and its author answers for it.

### D2 — "Can change inside" is a property of the type with two answers

The answer is *fixed*, or *changeable, at this path*. There is no third.

| Type | Answer |
| :--- | :--- |
| a number, `bool`, `char`, text, `Bytes` | fixed |
| a struct, enum, tuple, list, map, `T?`, `Shared[T]`, a view | changeable where a part is |
| a type that holds itself | as its other parts say |
| `SharedMut[T]`, `Locked[T]`, a channel end | changeable |
| `Once[T]` | as `T` (D3) |
| `Seen[T]` | as `T`: what was read through a door is a value of its own |
| a type parameter `T` | as `T`, answered where `T` is concrete (D7) |
| a stored function | as its type says (D6) |
| an opaque C type, a raw pointer | changeable, by definition |
| a type of a described Rust crate | as its description says; a description without the answer is refused |
| a type of `std` whose parts are not Nikaia's | as its ledger entry says; the entry must say it |

The compiler answers by a `match` over every kind of type without an `else`,
so that a new kind does not compile until its answer is written. A type without
an answer that reaches this question in a program with no other error is an
internal compiler error, never *fixed*.

For C and Rust the truth cannot be proved. C gets no promise; for Rust the
author of the description answers for it, in writing.

### D3 — A value computed once is fixed

A `Once[T]` field does not change after it is set, so it asks for no `mut`. A
cache that forgets, a counter and a pool of connections do. `peek` says whether
the value has been computed yet; its answer is stamped `Seen`, as one read
through a door is, since it may differ a moment later.

### D4 — A parameter says one of three things

| Written | Promise |
| :--- | :--- |
| `books: Books` | this function changes nothing in it |
| `mut books: Books` | this function may change it |
| `immutable books: Books` | nobody changes it while this function runs (D11) |

`fn report(s: Server)` promises that `report` does not change `s`: not by
assigning, not through a door, and not by handing `s` to a function that
does. It does not promise that `s` stays the same during the call: another
task, or a lambda the caller passed in, may change what lies behind a door.

* A function that changes a parameter through a door says `mut`:
  `fn visit(mut self)`.
* A function that only reads through a door does not: `fn total(self) -> i64`.
* What the function reads without a door cannot change during the call. Code
  that would change it while it is lent is refused.
* What was read through a door carries the stamp `Seen`, also as the result of a
  function that writes `-> i64`: the compiler infers the stamp, and the ledger
  states it for every result. So `server.hits.set(server.total() + 1)` is refused.

The first two rows hold for every name that looks into a value something else
holds: a `let` over a place, a name bound by `for` or by a `match` arm, a
lambda's parameter. Such a name says `mut` where something is changed through
it, through a door too: `for mut server in servers { server.visit() }`. In a
`match` arm the `mut` stands before the name, `Job::Run(mut server)`, as it does
in a `let`'s pattern.

The stricter reading, "without `mut` it stays the same", was refused as the
default: a function that only reads a counter would have to write `mut`, and
`mut` would no longer show which function changes something.

### D5 — `mut` does not say "alone"; the compiler tells the two apart

A `mut` parameter that is changed directly needs the value alone during the
call. One that is changed only through doors may be lent to several tasks at
once. Which it is, is inferred and published in the ledger for each `mut`
parameter. A `pub` function whose parameter moves from *through doors* to
*alone* changes its contract (`NK1208`).

The answer has two values here too. A call to a trait's method that says
`mut self`, and a `mut` parameter handed to a C function, count as *alone*,
because their declaration admits a direct change. A call of a stored `mut fn()`
counts as *through doors*: a stored lambda changes nothing directly (Part I
5.4 C). Functions that call each other are answered together.

### D6 — A stored function says in its type whether calling it may change something

`fn()` in a field, a result, an element or a `keep` parameter is fixed: the
lambda captured nothing changeable. `mut fn()` is changeable.

```nika
struct Button {
    on_click: mut fn(),
}
struct Rule {
    check: fn(i64) -> bool,
}
```

A lambda that captures something changeable is refused where a plain `fn()` is
stored, at the place it is written. A fixed lambda fits both. A binding made
from a lambda takes its answer from the captures.

### D7 — A type parameter stands for itself

Inside `fn pass[T](keep x: T) -> T`, `let y = x` is allowed: the body knows no
door of `T`, and a trait method that changes its receiver says `mut self`, which
asks for `let mut y`. Such a `let` promises what a parameter promises (D4).
Where `T` is concrete, D1 asks the binding. A body that needs more writes
`immutable x: T` (D11).

### D8 — A lent function is the caller's

A code parameter the body only calls or lends on is written `fn()` whether or
not the lambda changes what it captures (ADR-views-v5 D17). The caller's
bindings keep their promise, since a lambda can change only what is `mut` where
it is written. `let g = f` is a second name for what the caller holds and
promises no more than `f` does (D1, D4). Storing it asks for `keep`, and then D6
applies.

### D9 — The ledger says it for every type, and a change is reported

Every type's entry has the line, also when it is empty:

```text
changes_inside = []
changes_inside = ["size: Locked[i64]", "cache.entries: Locked[Map[String, i64]]"]
```

The path reaches through types of other packages. An entry without the line is
an outdated ledger: it is written anew, or refused where it is a dependency's.

A `pub` type whose list was empty in the committed ledger and is not now is a
contract change (`NK1208`): a user who binds it with `let` has to write
`let mut`. The other direction breaks nobody.

### D10 — `immutable` binds nothing; an item-level `let` is fixed

`immutable x = e` is refused, and the help writes `let`, which promises the
same (D1). The word stays reserved and stands at a parameter only (D11).

`let X = f()` where an item stands is evaluated on first use, once, also when
several tasks reach it together. It may be `pub`. It must be fixed (D2), and
`let mut` is refused there, since it would be global state (ADR-351 D8). Its
initializer may not throw, and a cycle among such items is refused.

### D11 — `immutable` at a parameter asks for a value nobody changes during the call

```nika
fn balance(immutable books: Books) -> i64 {
    return books.assets - books.debts
}
```

A balance is right only if its parts belong together. The type of the
parameter must be fixed (D2). Where it is not, the function is refused at the
parameter, and the message names the part: `books.assets` is a
`SharedMut[i64]`. So whoever later puts a lock into `Books` is told at the
function that relied on there being none. For a type parameter,
`fn balance[T](immutable x: T)`, the call is refused whose `T` is not fixed.

A fixed value that is lent has no door to change it through, and a direct
change while it is lent is refused (D4), so nothing in it changes during the
call.

* **Where it stands.** Before a parameter or before `self`. Not with `mut`, and
  not with `keep`: a function that keeps a value holds it, and its own
  `let own = books` asks for the same (D1).
* **In a trait.** A method that says `immutable self` is implemented only by
  fixed types. An `impl` may add the word where the trait does not have it,
  since a caller owes nothing for a concrete type.
* **In the ledger.** The signature shows the word. On a type parameter of a
  `pub` function, adding it asks more of the callers and is a contract change
  (`NK1208`).

Data that is shared is handed over under one lock around the whole, or as a
copy; what the function sees is then fixed:

```nika
let mut books = SharedMut(Books { assets: 10, debts: 4 })

let now = books.access fn(b) { balance(b) }
let copy = books.get()
let later = balance(copy)
```

The promise is about one value. Two values read one after the other may not
belong together; two shared ones are held at once with `access_all`.

### D12 — `mut` says nothing about how long a value lives

A fixed value is free to be read by many; who keeps it alive is another
question, and this record leaves its answer as it is.

* **A child task** borrows a `let` bound outside its group: no copy, no count.
* **A free task**, `async(detached)`, may outlive the function and takes what it
  uses, a fixed `let` too; a use afterwards is `NK2101`.
* **A value that both go on reading** is written `let limits = Shared(load())`.
  It is fixed (D2), nothing in it is copied, and its one owner count is visible.
* **A value of the whole program** is an item-level `let` (D10), which no task
  takes.

Where the value a free task took is fixed, `NK2101`'s help names `Shared(…)`
before `.clone()`.

**Rejected:** the compiler shares a fixed value with a free task by itself.
`Shared` is written in the source because a second owner moves the moment a
value is cleaned up; a field with a cleanup, added far away, would then turn an
accepted program into a refused one. **Rejected:** the function waits for the
task; then it is not a free task.

### D13 — A `mut` nothing needs is a warning, except where it is a promise

| Written | Warned where |
| :--- | :--- |
| `let mut`, `for mut`, `mut` in a pattern | the value is fixed, or looked into (D1), and nothing is changed through the name |
| a `mut` parameter of a function that is not `pub` | the body changes nothing through it, and no trait or function type asks for the `mut` |
| a `mut` parameter of a `pub` function | never: to drop it is free, to add it later breaks callers, so the author may keep it |
| `mut fn()` | never: it says what may be stored, not what is |

A `let mut` that holds a changeable value is never warned about, changed here or
not: D1 asks for it.

### D14 — One code says "this can change inside"

| Code | Said where |
| :--- | :--- |
| `NK1331` | a fixed value is asked for and the type can change inside: a `let`, an item-level `let`, an `immutable` parameter, a type argument for one, a lambda stored as plain `fn()` |
| `NK1138` | a parameter without `mut` is changed, through a door too |
| `NK1139` | any other name without `mut` is changed, through a door too |
| `NK1208` | a `pub` type can change inside now and could not; a `mut` parameter needs the value alone now; `immutable` came to a type parameter |

`immutable x = e` is refused by the parser, without a code. Every `NK1331` names
the path to the part, says in one sentence what may change it, and its help is
the line to write:

```text
error[NK1331]: `server` is bound with `let`, but it can change inside.
   |
 8 |     let server = make_server()
   |                  ^^^^^^^^^^^^^ `server.hits` is a `SharedMut[i64]`
   |
   = note: A `let` holds a value nothing in which changes. A `SharedMut` is changed by everyone who holds it.
   = help: Write `let mut server = make_server()`.
```

```text
error[NK1331]: `balance` asks for a `books` nobody changes, but `Books` can change inside.
   |
 5 | fn balance(immutable books: Books) -> i64 {
   |            ^^^^^^^^^^^^^^^ `books.assets` is a `SharedMut[i64]`
   |
   = note: Another task may change `books.assets` between two reads, so what is computed from `books` may not belong together.
   = help: Put one lock around the whole `Books` and call `balance` inside `books.access fn(b) { … }`, or hand over a copy.
```

### D15 — Programs are moved by `nikaia migrate mutability`, in one step

Every place that needs a word is a place the compiler finds, so it writes them:

1. `let` becomes `let mut` where D1 asks for it, and `for` and a pattern's name
   where D4 does.
2. A parameter and `self` get `mut` where the body changes them through a door,
   repeated until nothing is added. A trait's method gets it where one `impl`
   needs it, and then every `impl` of it.
3. A stored function type becomes `mut fn()` where a lambda that captures
   something changeable reaches it.
4. `immutable x = e` becomes `let x = e`.

It never writes `immutable` at a parameter: which function depends on it only
its author knows; the migration's report says so. A package is moved after the
packages it uses, whose ledgers then state D5 and D9.

The change that makes the rule hold moves the compiler, `std`, the packages,
the tests and the examples with it. There is no switch and no time in which both
rules hold.

## 5. Consequences

* A reader of `let` need not look inside the type. A reader of `let mut` knows
  to look.
* `immutable` moves from the binding, where most authors would not think of it,
  to the parameter, where a function's correctness depends on it.
* A program writes `mut` on a value it does not change directly, where the value
  holds a counter, a lock or a channel.
* Stored callbacks often read `mut fn()`.
* A library that adds a lock to a `pub` type breaks its users' `let`, and is
  told when it is built.
* `fn()` reads differently in two places: stored, it changes nothing; lent, the
  caller decides.
* No speed is promised. The deep answer is known for every binding, so a later
  optimization can use it without a word in the source.
* A value a free task and its starter both read is written `Shared(…)`, also
  where nothing in it changes.
* The type grammar gains `mut` before `fn`, the pattern grammar `mut` before a
  name of a `match` arm, and a parameter `immutable`.
