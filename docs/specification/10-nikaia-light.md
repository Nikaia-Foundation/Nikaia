# Nikaia Language Specification
**Part I: The Language Core**
**Version:** 0.0.1870 (Draft)
**Date:** 2027-01-02

---

## Chapter 1: Introduction and Principles

### 1.1. What Nikaia is
Nikaia is a statically typed systems programming language. Its properties are
predictable execution, memory safety and concise source. Memory management,
concurrency constraints and representation details are enforced by the
compiler. The compiler translates Nikaia source to Rust and drives the Rust
toolchain, which is called the **backend** throughout this specification.

Four weights decide a question about the language
([ADR-258](adr/adr-258.md)). **The special case carries the cost**, not the
common one. **The compiler works for the developer**, not the developer for
the compiler: what can be worked out is not written. **The common case is
faster than written by hand**: written without effort, it runs faster than
the same program as it is usually written by hand in the backend, in nearly
every use and not in a chosen benchmark; where the automatic falls short, the
program has the means to take out the rest. **The language is consistent
with itself**: a rule reads the same wherever its shape appears.

### 1.2. One language, and the build options
There is one Nikaia. The same source compiles for every target and under every
build option, and the resulting program prints the same bytes. A build option
decides **how** a program is built, never **what** it computes.

> A build decides how, never what.

The build options are named below. Each lives under `[build]` in
`nikaia.toml`; `--target` overrides the first for a single build. The
specification does not state their number. Statements run in the order they
are written; a program that wants work to run beside the code after it writes
`async` (8.1.2).

#### `target` — the machine
`target` names the machine a program is built for. The target decides what the
standard library offers on it (Part III 17.2) and what a `panic` does: the
stack unwinds where the machine unwinds, and the program traps where the
machine traps (Part III, Appendix A). The targets are `x86_64-linux`,
`aarch64-linux`, `wasm32-unknown`, `aarch64-android`, `x86_64-android`,
`armv7-android`, and every triple `rustc --print target-list` prints, written as
Rust writes it; the default is the machine the compiler runs on. A target
without an operating system (a `-none` or `-uefi` triple) is refused.

#### One build, and how many threads run the user's code
There is one build for every program: no build option says whether the user's
code may run concurrently. The user's code may always run on more than one
thread, and the compiler enforces the rules of Part II chapter 12 that keep
shared data intact in every program. How many threads run it is `user-pool`
in `nikaia-runtime.toml` (Part III 13.3b), read when the program starts:
`0`, the default, is the threads the process may run on, and `1` runs every
task on the program's own thread, in one deterministic order. A target
without threads runs one ([ADR-threads-v3](adr/adr-threads-v3.md) D2, D6, D7).

Each value gets the representation the compiler proves for it: a cheaper
owner count and lock where nothing it holds can reach a second thread, and the
safe ones where something may (6.2, Part II 12.2). The number of threads
changes no verdict and no byte of what the program prints.

The compiler and the runtime may use additional threads for internal work,
provided that no user code executes on them. Such work does not change a
byte of what the program prints.

> The compiler may be concurrent even when the program is not.

*Note (2026-12-01): the build option `user_parallelism` is removed by [ADR-threads-v3](adr/adr-threads-v3.md);
a manifest that still names it is refused with a message that names `user-pool`.*

#### The re-entrancy check — whether a broken rule is noticed
Taking a lock while a lock is held is refused with `NK2203` when the program is
compiled (Part II 12.3). The re-entrancy check is a build option that decides
whether the program also carries the runtime check that notices such a nesting
if one occurs. It is on by default and may be declined.

For every program that obeys the nesting rule, both builds behave identically.
The check cannot fire in a correct compiler. If it fires, the compiler has a
defect; without the check, the same defect appears as a silent hang.

The key is `reentrancy-check` in `[build]`, and it takes `yes` or `no`. It has
no command-line override. Declining it removes the check from the crossing
shape of `std` only; the single-threaded shape keeps its own borrow check.

### 1.3. The prelude
Some names need no `use`. They are these, and there are no others:

* the containers a program cannot do without: **`Vec`**, **`String`**,
  **`Bytes`**;
* the printing functions: **`println`**, **`print`**, **`eprintln`**,
  **`eprint`**;
* **`assert`** and **`panic`**, and **`assume`**, written only inside `unsafe` (Part III, 14.2);
* the doors over several locks: **`access_all`** and **`update_all`**
  (Part II, 12.3);
* the shared types: **`Shared`**, **`SharedMut`** and **`Locked`** (6.2);
* the branch weights **`@likely`** and **`@unlikely`** (5.6);
* the numeric conversions 2.2 already offers.

Nothing in the prelude does I/O but printing, and nothing in it pauses. The
prelude is not cut down on a machine with no filesystem (Part III 17.2). `HashMap` is outside it:
a program writes `collections::HashMap` after `use std::collections`.

The compiler decides the shape of a `SharedMut[T]` per value. A program writes `SharedMut(0)` with no import
(6.2, Part II 12.2).

`eprint` and `eprintln`, like `panic` and `assert`, are diagnosis; what they do
depends on the target, and the compiler decides it. They are the log: text from
outside the program (Part III 17.1) is written there escaped, so it cannot begin
a line of its own or steer a terminal ([ADR-398](adr/adr-398.md)). `access_all` and
`update_all` take the locks in one order however the program wrote them, so a
deadlock cycle cannot form. `Bytes` is one shared buffer: what `fs::read`
hands back, passed on by a count. `panic` ends the
program with the program's own words, at the Nikaia line.

Everything else in the standard library is reached the way a package is
reached: `use std::fs` at the top of the file, and
`fs::read_to_string(path, fs::Root::Anywhere)` where it is used (9.1). A name
that lives in a `std` module is refused without its prefix — `NK1117` for a
function, `NK1135` for a type — and a prefix is refused without its `use`, each
with the line to add. A name on this list written with a `std` module in front of it, such as `io::println`, is refused too (`NK1163`).

Data from outside the program reaches an SQL text, markup written as it is or
a path with no root to keep it in (`db::raw`, `html::Raw`,
`fs::Root::Anywhere`) only where the compiler proves it harmless,
from its type or a guard, or the manifest's `[allow]` admits it; otherwise the
program is refused (Part III 14.2, [ADR-raw-sinks-1](adr/adr-raw-sinks-1.md)).
`std` runs no shell: a program starts another with its arguments as a list
(Part III 17, `NK1314`).

---

## Chapter 2: Variables and Data Types

A **comment** begins with `//` and runs to the end of the line, or begins with
`/*` and runs to the matching `*/`. A block comment may span lines and may
stand anywhere whitespace may stand. Block comments **nest**: `/* a /* b */ c */`
is one comment. An unclosed `/*` is reported where it opened. A block comment
is a comment wherever it stands, including `/** … */` and `/*! … */`.

**A run of `///` lines immediately before an item is that item's
documentation.** An item is a `fn`, a `struct`, an `enum`, a `trait`, a field or
a variant. Before another declaration of a file (`comptime`, `extern`,
`grammar`, `impl`, `test`, `use`) and before the associated `type` of a trait
or an `impl` `///` is an ordinary comment. **A `///` that none of these follows
is refused**: at the end of a file or a block, before a statement or before a
parameter it documents nothing
([ADR-grammar-syntax-v1](adr/adr-grammar-syntax-v1.md) D19). A note there is
written `//`; `////` is an ordinary comment everywhere. An ordinary comment
standing between the run and the item does not end it. A doc
comment is prose: the compiler reads no directive, no `@param` and no link out
of it. The compiler does not copy it into
`nikaia.contracts` (Part III, 13.5; [ADR-251](adr/adr-251.md) D2).

### 2.1. Variables and Assignment
A **variable** is a named storage location that holds a value. A variable is
declared with `let`.

**Immutability**
A variable is **immutable** unless it is declared otherwise. Once a value is
assigned to an immutable name, the name cannot be assigned again.

```nika
let x = 10
// x = 20  <-- This would cause a Compiler Error
```

**Mutability**
A variable that may change is declared **mutable** with the keyword `mut`.

```nika
let mut y = 10
y = 20     // This is allowed
```

**Deep immutability: `immutable`**
`let` promises that the name is not assigned again; a `SharedMut` it holds can
still change through another owner. `immutable` promises more: neither the name
nor anything reachable from its value ever changes ([ADR-389](adr/adr-389.md)).
A value whose type reaches, through fields, elements, variants or captures, a
`SharedMut`, a `Locked`, a channel end or another handle to storage changeable
through another owner is refused (`NK1331`). Nothing is moved out of it and no
`mut self` method is called on it. A task may read it, captured or handed
over, without a copy or an owner count (8.3).

```nika
fn main() {
    immutable limits = load_limits()
    let a = async fn { check(limits) }   // no copy, no count
}
```

Where an item stands, `immutable X = f()` is evaluated on first access, exactly
once, even when several tasks reach it together; every later access reads the
same value. Nobody can change it, so it is not global state. Its initializer may
not throw; a value that may be missing is a `T?`. A cycle among item-level
`immutable`s is refused (`NK1331`). A value known at build time is a `comptime`
(Part II, 10.2).

```nika
immutable DUMP_DIR: String? = env::var("NIKAIA_DUMP_ACCEPTED")
```

**Taking a tuple apart.** `let (a, b) = pair()` binds each name to the part at its position. The names may nest as the tuple does, `let (a, (b, c)) = (1, (2, 3))`: a `let` takes a name, `_`, or a parenthesised list of these, as deep as it is written. A written type on a tuple is refused (`NK1136`), because one type cannot say which name it is about. A variant is refused (`NK1259`): it may not be the one the value holds, and taking it apart is a `match`'s. A **parameter** takes the same pattern, in a function, `fn dist((x, y): (f64, f64)) -> f64`, with the type of the whole after it, and in a lambda, `fn((name, v)) { … }`. It is still one parameter: callers, the function's type and its count of arguments see one tuple. `mut` before it belongs to the whole, so the parts are changeable; without it they are views. An option, which a call names, is never a pattern.

**The order of an assignment.** The parts of an assignment run as they are written, from left to right, and its target is reached last ([ADR-body-steps-v1](adr/adr-body-steps-v1.md) D14). In `v[f(0)] = f(5)` the index `f(0)` is worked out first, then `f(5)`; only then is the index checked against the list and the element written. So the right side may read or change `v`, and where it fails, `v[…]` was not touched. `+=` and its like follow the same order: in `v[f(1)] += f(6)` the old value is read after `f(6)`.

A tuple also stands on the left of `=`: `(a, b) = pair()` assigns each part to the place at its position ([ADR-tuple-assignment-v1](adr/adr-tuple-assignment-v1.md)). A position takes whatever an assignment takes (`(p.x, xs[i]) = pair()`), `_`, or a parenthesised list of these. The right side is evaluated whole before anything is assigned, so `(a, b) = (b, a)` swaps the two; then the places are assigned from left to right, each as if it stood on its own line. Only `=` takes a tuple: `(a, b) += (1, 2)` is refused (`NK1191`). A position that is no place, as in `(a, 3) = pair()`, is refused (`NK1432`), and so is a tuple of another width (`NK1283`).

**Reserved words**

A reserved word means one thing wherever it appears. A name may not be a
reserved word. The reserved words are:

```text
as        async     break     catch     comptime  continue  dsl       else
enum      extern    false     fn        for       grammar   if        immutable
impl      in        let       match     mut       null      pub       ref
return    select    self      struct    sync      test      throw     throws
trait     true      unsafe    use       while     with
```

A name that is a reserved word does not parse, and the parse error names the
word and says it is reserved.

**`ref` is reserved for the pointer an `extern "C"` declaration writes** (Part III 15.1); anywhere else it is refused (6.5).

**`comptime` is reserved for its construct**: a binding where an item stands or a statement inside a function
body (Part II, 10.2). It promises a time of evaluation, not constancy.

**`_` is not a name; it is the ignore pattern.** It stands where a name would be
bound and says that the value is ignored on purpose: a position of a
destructured tuple (`let (name, _) = pair()`), a parameter a shape dictates
(`fn handle(event: Event, _: Context)`, `fn(_, value) { … }`), and a part of a
`match` pattern (`(0, _)`, `Shape::Circle(_)`). The arm taken when nothing else
matched is `else`, not `_` (3.4). `let _ = expr` ignores a whole value: a name
on its right is read and not moved, and a value the line made ends with the line.
Where that value has a `Drop` or a `Cleanup` (6.4), as an open file has, it is a
warning (`NK1144`), since only a name holds it until the end of the block; a name
that holds such a value is never reported as unused. `_` is never a value. What
`_` ignores is not moved, so a `let` over a place stays a view of it (6.5).

**`with` is reserved for its construct**: a copy of a value with named fields
changed, `p with { x: 1 }` (4.2).

**`extern` and `unsafe` are reserved for their constructs**: an `extern`
block, and the `unsafe { … }` a call into one, and every operation on a raw
pointer, is written in (Part III 15.1).

**`select` is reserved for its construct**: the block that races several
waits and takes the first to finish (Part II, 12.4).

**`break` and `continue` are reserved for their constructs** (3.3).

**`async` is reserved for its construct**: the prefix that starts a task (8.1.2).

**`spawn` and `overlap` are names** (8.2): `async(detached) fn { … }` replaced `spawn fn { … }` and an `async` group replaced `overlap { … }`, and the removal of the forms released the words ([ADR-async-v7](adr/adr-async-v7.md) D13).

**`test` is reserved for its construct**: a `test "name" { … }` block of the
package it stands in (Part III 14.1).

**`loop`, `const`, `macro` and `quote` are ordinary names.** A declared
`loop` or `quote` is a name like any other. Where nothing declares one
of them, the refusal every undeclared name meets carries a hint: `loop { … }` is
answered with *write `while true`*, `const X = …` with *write `comptime`*, and
`macro` and `quote` with *Nikaia has no macros*.

**`seq` is an ordinary name.**

**`keep` and `from` are not reserved; each means its construct in one position**
([ADR-views-v5](adr/adr-views-v5.md) D13). `keep` is the mark only before a
parameter or `self` in a parameter list (6.5), `from` the source only after a
result type (6.6); both are names everywhere else.

Three further rules about the list:

* **A `grammar` block has its own vocabulary**, and it is not on the list:
  `rule`, `boundary`, `fold`, `par_fold` and `unchecked` are keywords *inside*
  a `grammar` (Part II, 10.1) and ordinary names everywhere else.
* **After a `::` or a `.`, a reserved word is a name.** A segment follows a `::`
  and a member follows a `.`, and no construct begins in either position, so
  `Self::dsl` (Part II, 10.5) and `h.start()` on a handle named `start` are
  what they look like.
* **`self` is on the list and is also a name**: the receiver of a method.
  A method body uses it; user code may not declare it. Declaring `self` at a
  `let`, a `for` binding, a lambda's argument or a struct field is refused with
  `NK1119`; a parameter named `self` does not parse, and the message says so.

### 2.2. Primitive Data Types
Nikaia provides basic types to represent simple values.

* **Integers:** whole numbers without fractions.
    * `int`: an integer with the values of an `i64`. It is the type of most
      numbers. It stops the program where an `i64` would, and an `int` and an
      `i64` take each other without `as`. How many bits hold it is the
      compiler's choice: fewer only where no value, no result and no abort
      changes. An `extern "C"` signature and a described Rust contract take a
      fixed width; an `int` there is refused with `NK1262`
      ([ADR-285](adr/adr-285.md) D36-D39).
    * `i64`: a 64-bit integer, exactly that width in memory and in arithmetic,
      as each fixed width below is. It is the type of a **length**:
      `xs.len()` hands back an `i64`, and an index is one.
    * `i32`: a 32-bit integer. It is written where the layout matters: a
      struct that has to be small, a wire format, a C header. An `i32` that
      meets an `i64` becomes one (below).
    * `u8`: one byte. It has the same conversion and arithmetic names as the
      other integer types. A file read whole is a `Bytes` (`fs::read`): one
      shared buffer of them, handed on by a count and not copied, and read
      as a run of bytes (2.6). `text.bytes` is a text's UTF-8 as `u8`s.
    * `u64` and `u32`: unsigned, 64 and 32 bits. They are written where the
      bits are the point: a hash, a mask, a wire format's field
      ([ADR-285](adr/adr-285.md)).
* **Floats:** numbers with decimal points.
    * `f64`: a double-precision floating-point number. A literal may carry an
      **exponent**, always written `e`: `1.5e-4`, `2e3`,
      `9.54791938424326609e-04`. `1E5` is refused.
    * `f32`: a single-precision floating-point number, for data where the size
      of a value matters more than its digits. A float literal is an `f64`
      unless its use asks for an `f32`: `let w: f32 = 0.5`. An `f32` and an
      `f64` do not mix without `as`.
* **Booleans:** logic values.
    * `bool`: `true` or `false`.
* **Text:**
    * `String`: text, and always valid UTF-8: bytes that are not are refused
      where they enter the program, with `NotText`. A file name need not be
      text, and is an `fs::Path` (Part III 17.1). Whether a value of it is a view into text that is
      already there, or text of its own, is the compiler's decision per use
      (6.6). A literal is a view of the program's own text, wherever it goes:
      where only literals and other views are put into a position, it holds
      the view and nothing is allocated; where text of its own is put there
      too, the literal is constructed there. Wherever a program declares `String` -
      a field, a result, a parameter, a `let`, the element of a list, the key
      or value of a map - it is text of its own where only text of its own is
      put there, a view where only views are, and either, per value, where
      both are; a published field or result is never the third. What a
      published field, parameter or result is - a view, and of which
      parameter, or text of its own; lent or kept - is recorded in the ledger
      (Part III 13.5).
    * `ref String`: a view of text, written only in an `extern "C"`
      declaration and on a `pub extern fn` (Part III 15.1), where it is
      required and the body is held to it.
    * `scalar`: one Unicode scalar value - a code point that is not a
      surrogate - and not a byte. It is written between single quotes, with
      the escapes a string uses: `'a'`, `'ä'`, `'\n'` (2.6). Walking a text's
      scalars yields it (`for c in name.scalars`), and a `match` over one
      compares against it (3.4). There is no `char`: what one character is
      depends on the unit, and 2.6 names the three. An integer becomes one
      by name, `scalar::from(n)`: `n` is an `i64` (a narrower integer widens
      into it), and the call's precondition is that `n` is a scalar value -
      not negative, not a surrogate (`0xD800` to `0xDFFF`), not above
      `0x10FFFF`. It is held as every precondition is (Part III 14.2): shown
      by the caller's facts, a literal, an `if` or an `assert`, or refused
      (`NK1300`). Only a `u8` becomes one by `as`, since every byte value is
      one: `b as scalar`.
* **A run of elements:**
    * `Array[T]`, with no length: a run of `T` of any length, read with
      `.len()`, `xs[i]` and `for`. Where it does not own, it is a **view** of
      the run, with the promise a view of text carries — *this points at
      elements somebody else keeps, no copy and no handle*
      ([ADR-views-v5](adr/adr-views-v5.md) D11). `Array[u8]` is the byte buffer.
    * A lent **parameter** `xs: Array[T]` is a view, and `mut xs: Array[T]` a
      changeable one; the caller hands an `Array[T, N]`, a `Vec[T]` or a piece
      of either, so `total(xs)` for a `Vec[i64]` needs no word. A copy of a
      run that no program could tell from the run is read in place, and
      warned about (`NK2310`, [ADR-views-v5](adr/adr-views-v5.md) D35). A changeable
      run, and a list of a `mut` place, change in place with `xs[i] = v`,
      `swap(i, j)`, `sort()`, `sort_by_key(f)`, `reverse()` and `fill(v)`;
      while a part `xs[a..<b]` is handed out as `mut`, the list is not read or
      changed otherwise (`NK2305`), so two changeable parts of one list never
      overlap. Two changeable parts of one list at once are not decided. **A
      part on the left of `=` is written into**: `xs[a..<b] = src` copies the
      items of `src` (a list, an `Array[T, N]`, a part of either, or a `Bytes`
      part where `xs` holds `u8`) over the ones the part names, keeps nothing
      of `src`, and never changes the list's length; a `src` of another length
      stops the program, as an index out of range does
      ([ADR-collections-v4](adr/adr-collections-v4.md) D44). A `keep`
      parameter owns what it is given and is generic over its length: the call
      says which, and two such arrays in one signature are two lengths.
    * A **field**, an **element** or a **result** of type `Array[T]` is a view
      where what flows into it is a piece of a buffer, tethered as text is
      (6.6). Where it would have to own, it is `NK1182`, and the message names
      the ways out — `Vec[T]` to own and grow, `Array[T, N]` to write the
      length down. A run the program builds while it runs is a `Vec[T]`;
      `NK1179` refuses a field declared as a view that is given a run the body
      owns.
    * A `comptime` declared `Array[T]` is a view of data the build fixed, the
      form a `Vec[T]` **crosses as** when a build hands one to the program
      (10.2): a `const` the program reads, and nothing allocates. `windows`
      and `chunks` yield `Array[T]` views.

**A number may carry a digit separator, a radix prefix or a scale, and nothing
else.** `1_000_000`, `0xFF`, `0b1010` and `0o17` are the four forms, beside the
exponent above. A decimal whole number may end in a **scale**: `K`, `M`, `G`,
`T` and `P` are 10³ to 10¹⁵, `Ki`, `Mi`, `Gi`, `Ti` and `Pi` are 2¹⁰ to 2⁵⁰
([ADR-322](adr/adr-322.md)). `1G` is `1000000000` and `4Gi` is `4294967296`. A
radix-prefixed number and a float take no scale. An underscore stands **between** digits and nowhere else. A
float takes the separator (`1_000.5`) and no prefix. A digit the radix does not
have (`0b1210`, `0o19`) is refused. A **leading** underscore is not one of the
four forms: `_000` is a name.

**The radix is a spelling, and a literal is a value.** `0xFF` is `255`, and it
takes the first type that holds it exactly as `255` does. So `let mask = 0xFF`
is an `i32` and `let mask: u8 = 0xFF` is a `u8`. The width is never read off
the digits. The separator and the scale are not part of the value: `1_000` is `1000` and
`1K` is `1000` to the checker, to the ledger and to a diagnostic's text.

**There is no type suffix.** `1i64` is a number beside a name, and the name
beside it is refused with `NK1117` because nothing declares it (Part III, C.3).
A word that stands on its own is read as a name, so `assert c` is refused the
same way.

**A number too wide for a `u64` is refused** (Part III C.1), and one above
an `i64` is a `u64`'s: `let basis: u64 = 0xcbf29ce484222325`.

**These are the integer types a program writes:** `int`, and the five fixed
widths `i64`, `i32`, `u8`, `u64` and `u32`. A fixed width is written where the
width is the point; neither is a warning anywhere. The specification does not
offer others: a written `usize`,
`isize`, `i8`, `i16`, `u16`, `i128` or `u128` is refused with `NK1135`, and so is
`str`, outside an `extern "C"` declaration (Part III 15.1). Each integer type
names its limits, `T::MIN` and `T::MAX`, values of type `T`: `i64::MIN` is
`-9223372036854775808`, `u8::MAX` is `255`, and `int::MAX` is `i64::MAX`. A **length** is an `i64`:
`for i in 0..<xs.len()` gives an `i64`, `xs[i]` takes one, and neither
conversion is written, because the compiler emits both. A negative index
reports as an access out of bounds (Part III, A.2). An index whose value comes
from outside the program and that the compiler does not prove in bounds is
refused (`NK1302`, Part III 14.2, [ADR-prover-refusals-v1](adr/adr-prover-refusals-v1.md)): the guard that
keeps it in bounds is written where the value arrives.

**An integer that does not fit aborts, at every build.** An `i32` holds what an
`i32` holds. An arithmetic result that does not fit is an inconsistent program
state, like an index past the end of a list or a division by zero (Part III,
A.2), and the program stops. The rule is the same at every number of threads
and in every build (1.2).

Three cases abort although the code looks harmless:

* `-x` and `x.abs()` on the **smallest** value of a signed type, because there is
  no matching positive one;
* the smallest value divided by `-1`, for the same reason;
* shifting by more places than the type is wide.

**Where a program means to wrap or to stop at the limit, it says so by name.**

```nika
let h = h.wrapping_mul(31).wrapping_add(c)        // a hash, wrapping on purpose
let volume = level.saturating_add(increase)       // stops at the maximum
let n = a + b                                     // aborts if it does not fit
```

The names are `wrapping_add`, `wrapping_sub`, `wrapping_mul`, `wrapping_div`,
`wrapping_neg`, `wrapping_abs`, `wrapping_shl`, `wrapping_shr`, and the same
names with `saturating_`, except that there is no `saturating_shl` and no
`saturating_shr`. They exist for `i32`, `i64`, `u8`, `u32` and `u64`; an unsigned
type has no `_neg` and no `_abs`. There is no operator for either.

**The bits of an integer are reached with operators**
([ADR-285](adr/adr-285.md)): `&`, `|`, `^`, `<<` and `>>`, and `!`, which on
an integer flips every bit. Both sides are one integer type, except a shift's
count, which may be any. A shift loses the bits it moves out of its type (a
shift of numbers alone takes the type that holds its exact value, 2.4), and a
count as large as the type is wide aborts; `>>` fills with zeros on an unsigned type and
with the sign on a signed one. They bind tighter than a comparison, and one
written beside a comparison is written in parentheses (`NK1197`), because C
reads `a & mask == 0` the other way:

```nika
fn fnv(key: String) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325
    for b in key.bytes() {
        hash ^= b as u64
        hash = hash.wrapping_mul(0x100000001b3)
    }
    return hash
}

fn main() throws {
    let h = fnv("hello")
    println(f"{h >> 32} {(h & 0xff) == 0x0b}")
}
```

On a `bool` they are refused (`NK1198`): `&&` and `||` join two `bool`s.

**A rotation puts the bits it moves out back in at the other end**:
`x.rotate_left(n)` and `x.rotate_right(n)` exist for `u8`, `u32`, `u64`, `i32` and `i64`. The
count `n` may be of any integer type and is taken modulo the type's width, so
no count aborts: `w.rotate_right(-1)` is `w.rotate_left(1)`.
`x.low_bits(n)` is `x` with only its `n` lowest bits kept, for `u8`, `u32` and
`u64`: none where `n <= 0`, all where `n` is at least the width; no `n` aborts.
**A number names the byte order of its bytes** ([ADR-377](adr/adr-377.md)
D13): `x.to_be_bytes()` is its bytes most significant first and
`x.to_le_bytes()` least significant first, an `Array[u8, N]` of its width, for
`u32`, `u64`, `i32` and `i64`; `u32::from_be_bytes(b)` and
`u32::from_le_bytes(b)` read one back. There is no form in the machine's order.

**One integer type becomes another without `as` where no value can be lost**
([ADR-285](adr/adr-285.md) D32). Two integer types have a **common type** when
one type holds every value of both:

| | `u8` | `u32` | `u64` | `i32` | `i64` |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `u8` | `u8` | `u32` | `u64` | `i32` | `i64` |
| `u32` | | `u32` | `u64` | `i64` | `i64` |
| `u64` | | | `u64` | none | none |
| `i32` | | | | `i32` | `i64` |
| `i64` | | | | | `i64` |

* A place whose type is stated takes a value of a type it holds: a `let` with
  an annotation, an argument, a `return` or a body's last expression, a field
  in a struct literal, an assignment, an element of a list whose element type
  is stated.
* An operator over two integer types computes in their common type, and a list
  literal of two integer types holds their common type. Where there is none,
  the operator is refused (`NK1199`) and so is the list (`NK1154`).
* A comparison of two integer types compares the numbers, for every pair.
* A list that already exists is not converted: a `Vec[u32]` is not a
  `Vec[i64]`.

```nika
fn area(x: i32, y: i32) -> i64 {
    x * y                       // computed in i64
}

let total = count + offset      // u32 + i64 is an i64
let n: u64 = xs.len()           // a length is never negative
```

**A stated type reaches through `+`, `-`, `*`, `/`, `%` and a negation to the
operands**, each widened before the operation: `x * y` above is computed in
`i64`, and does not stop where an `i32` would. It does not reach into what a
name was given, into a call's arguments, a method's receiver or an index. It
stops at `&`, `|`, `^`, `!`, `<<` and `>>` and at the `wrapping_`,
`saturating_` and `truncating_` names, whose result depends on the width: a
computation of them in a narrower type, put where a wider one is stated, is
refused (`NK1215`), and the program writes `(a as i64) << 3` or
`(a << 3) as i64`.

**A value the compiler shows is not negative goes into an unsigned type
without `as`**: a length, and a value after `if k >= 0` or `assert k >= 0`.
Where nothing shows it, `k as u64` is refused with `NK1241`, and the program
writes `k.checked_u64()` or `k.bits_as_u64()`.

**Widening plays no part in deciding a type.** A number without an annotation
(2.4) and a type parameter (4.6) take the type their uses ask for, and two uses
asking two types are refused (`NK1200`) though one would widen into the other.
`pick(a, b)` for `fn pick[T](a: T, b: T)` over an `i32` and an `i64` is
refused; `pick(a as i64, b)` is not.

**A conversion is written `as` where it always fits, or where the compiler shows it does.**

```nika
let average = (total as f64) / (count as f64)     // widening, always fits
let small = big as i32                            // only where `big` is shown to fit
```

A conversion that can lose a value - a wider integer to a narrower one, a
signed one to an unsigned one or back, an `f64` to an integer or to an `f32` -
is written `as` only where it is shown to fit. A constant that does not fit is
refused with `NK1116`. A value the compiler proves within the destination's
range converts. Any other such `as` is refused with `NK1241`, and the program
says by name what it means: the low digits, or whether it fits. This does not
depend on a build option. An integer becomes a `scalar` by `as` only from a
`u8`; from any other integer type, a variable or a literal alike, `as scalar`
is refused with `NK1241`, and the program writes `scalar::from(n)` (2.2) or
the character, `'\u{8}'`.

**Where a program means to keep only the low digits, it says so by name**, as
it does for wrapping. The name carries the type it converts to:

```nika
let small = big.truncating_i32()                  // keep the low digits, on purpose
let floored = measurement.truncating_i32()        // a float, toward zero, clamped
let n = text.bytes.len().truncating_i32()         // a count that may not fit
```

The names are `truncating_i32`, `truncating_i64`, `truncating_u8`,
`truncating_u32` and `truncating_u64`. Each converts out of every integer type
wider than its own, signed or unsigned, and out of an `f64`: the low bits of
its width, read as its type. None converts out of a type of the same width.
`rounding_f32` is the nearest `f32` out of an `f64`, and an infinity beyond
the `f32` range.

**Where a program means to read the same bits with the other sign, it says
that by name**:

```nika
let word = b.u32_le(0).bits_as_i32()              // 0xFFFFFFFF is -1
let key = offset.bits_as_u64()                    // -1 is 18446744073709551615
```

`bits_as_i32` converts out of a `u32`, `bits_as_u32` out of an `i32`,
`bits_as_i64` out of a `u64` and `bits_as_u64` out of an `i64`, and out of
nothing else. Every bit stays where it is; no value is checked. A number that
fits both types keeps its value, and one that does not comes out on the other
side of zero. A same-width `truncating_` name is refused (`NK1210`), naming
the `bits_as_` one.

**Where a program means to ask whether it fits, it says so by name too**
([ADR-315](adr/adr-315.md)), and the answer is optional:

```nika
let sum = a.checked_add(b) ?? return null         // null where it does not fit
let small = big.checked_i32() ?? 0                // null where an i32 does not hold it
```

The arithmetic names are `checked_add`, `checked_sub`, `checked_mul`,
`checked_div`, `checked_rem`, `checked_neg` and `checked_abs`, for the five
types the wrapping names have and without `_neg` and `_abs` on an unsigned one;
a division by zero is `null` too. The conversions are `checked_i32`,
`checked_i64`, `checked_u8`, `checked_u32`, `checked_u64` and `checked_f32`, out of an
integer type that has values the destination lacks and out of an `f64`. A
value that is not a number fits no integer; an infinity and a value that is
not a number carry over into an `f32`.

**Where a program goes on with both answers, it asks for them**: whether the
step overflowed, or the whole of a product (#1555). A wider type than `i64` is
taken only for a measured reason ([ADR-270](adr/adr-270.md) D11), and these
are the means instead:

```nika
let (sum, overflowed) = a.overflowing_add(b)      // wrapped, and whether it wrapped
let (low, high) = a.widening_mul(b)               // high * 2^64 + low is the product
```

`overflowing_add`, `overflowing_sub` and `overflowing_mul` give the result the
`wrapping_` name gives, with `true` beside it where it wrapped. `widening_mul`
gives the exact product in two halves: the low one in the unsigned type of the
same width (`u64` for an `i64`, `u32` for an `i32`), the high one in the
receiver's type. Both are on the five types the wrapping names have. The
compiler reads them as it reads a `checked_` answer: past `if !overflowed`
the result is the exact value, and past `high == 0` with the low half within
the receiver's type it is the product, so an index computed from it is proved
there.

`narrowing_div_rem` is the way back (#2013): `high.narrowing_div_rem(low,
divisor)` divides the double-width value `high * 2^w + low` (the halves as
`widening_mul` gives them) by a `divisor` of the receiver's type and gives
`(quotient, rest)?`, rounded as `/` and `%` round: the quotient toward zero,
the rest with the sign of the dividend. It is `null` where the divisor is `0`
or the quotient does not fit the receiver's type; the rest always fits, it is
smaller than the divisor. It is on the same five types.

```nika
let (q, r) = high.narrowing_div_rem(low, d) ?? return   // q * d + r == high * 2^64 + low
```

**A computation that goes on in double width holds a `Wide[T]`** (owner,
2026-11-21): std's exact value of twice the width of `T`, for the same five
types, built from the methods above so that a program does not carry two
halves, a carry and a sign by hand.

```nika
let t = Wide::product(a, x).add(Wide::product(b, y)) ?? return  // a*x + b*y, exact
let r = t.rem(g) ?? return                                      // t mod g, in T
let (q, _) = t.div_rem(g) ?? return                             // Wide[T], T
let n = q.narrow() ?? return                                    // back in T where it fits
```

* **Made**: `Wide::of(v)`, `Wide::product(a, b)` (what `widening_mul` gives),
  `Wide::from_halves(low, high)`; read back with `halves()`, `narrow() -> T?`
  and `sign() -> i64`.
* **Exact or `null`, never wrapped**: `add`, `sub`, `neg` and `mul(k: T)`
  give `Wide[T]?`, `null` only where the value leaves twice the width;
  `div_rem(d: T)` gives `(Wide[T], T)?` and `rem(d: T)` gives `T?`, rounded as
  `/` and `%` round, `null` for `d == 0`; `abs` on a signed `T` gives the
  magnitude as `Wide` of the unsigned type of the same width. `==` and the
  comparisons are a `Wide[T]`'s with another of the same `T`.
* **Not a number type**: no literal, no operator, no `as`, no `T` of more than
  64 bits. Part I 2.2's types stay as they are ([ADR-294](adr/adr-294.md));
  `Wide[T]` is a value the program reaches only through these methods, and
  `narrow()` is the way back.
* **No cost a program did not write**: the lowering gives `Wide[T]` the native
  type of twice the width where the target has one (`i128` for an `i64`, as it
  already does for `widening_mul`), so `add` is two instructions and `product`
  one multiply; `div_rem` by a `T` is the two-step 128-by-64 division, not a
  general wide one. It is a copy, 16 bytes at most. Values are still held in
  `T` and taken into `Wide` only for the step that may leave it
  ([ADR-270](adr/adr-270.md) D11).

**A computation that may outgrow any fixed width holds a `BigInt`** (owner,
2026-11-22, [ADR-270](adr/adr-270.md) D11): std's exact signed integer of
any size, a sign and a list of 64-bit digits, written in Nikaia on the
methods above (`widening_mul` for a digit's product, `overflowing_add` for
the carry, `narrowing_div_rem` for a digit's quotient).

```nika
use std::bigint
let t = bigint::BigInt::of(a).mul(bigint::BigInt::of(x))
    .add(bigint::BigInt::of(b).mul(bigint::BigInt::of(y)))
let g = t.gcd(bigint::BigInt::of(d))
let (q, _) = t.div_rem(g) ?? return   // (BigInt, BigInt), null for a zero divisor
let small = q.narrow()                 // i64? where it fits
```

* **Named** `bigint::BigInt` after `use std::bigint`, as `HashMap` (1.3):
  it is not in the prelude.
* **Made** with `BigInt::of(v)` from any integer type of Part I 2.2 and
  `BigInt::from_wide(w)`; read back with `narrow() -> i64?`, `sign() -> i64`,
  `bits() -> i64` and its decimal text, `to_text()`. `BigInt::parse(text) ->
  BigInt?` reads that text back: the digits as `text::parse_i64` reads them,
  with no limit on their number, and `null` where they write no number.
* **Exact, never wrapped, never `null` for size**: `add`, `sub`, `neg`, `mul`,
  `abs` and `gcd` give a `BigInt`; `div_rem` and `rem` round as `/` and `%`
  round and give `null` only for a zero divisor. `==` and the comparisons are
  a `BigInt`'s with another.
* **Not a number type**, as `Wide[T]`: no literal, no operator, no `as`
  ([ADR-294](adr/adr-294.md)). A program pays nothing for it unless it names
  it; a value that fits `i64` is held in `i64`, and a `BigInt` is taken only
  where a fixed width has already overflowed.

Two conversions lose digits without anything failing:

* **An `f64` to an `f32`** rounds to the nearest `f32` where it is within the
  range. An `f32` to an `f64` always fits.
* **An integer to an `f64`** is **not** checked. Digits are lost at large values
  without anything overflowing: `9007199254740993` through an `f64` comes back
  `9007199254740992`. This is a limit of the language, not an abort.

**An `as` names one of the types above and nothing else.** `n as u128` and
`n as usize` are refused with `NK1122`, naming the type.

**Where the backend wants a machine-width number, the compiler writes the
conversion.** A length comes back as an `i64` and an index goes in as one. A
**count** goes in as one too, so `"  ".repeat(indent)` is written with no
conversion. A negative count aborts with *"a count cannot be negative"*.

**A literal that does not fit its type is a compile error, not an abort.**
`let x: i32 = 3000000000` is refused with `NK1116`, and so is a sum of literals
that cannot fit. `NK1116` fires wherever a type stands beside the constant: an
annotated `let`, a `return` against a declared result, or an argument whose
parameter says what it takes.

The compile-time check reaches a **sum**. `let b = a + 1`, where `a` is a
constant an annotation declared an `i32`, is folded and refused with no
annotation on the `let` line: the operand's declaration gives the arithmetic
its type. `+ - * / %` and a negation fold, through any number of immutable
`let`s, in a magnitude and a sign (65 bits), each step held to the type a declared operand gives it, so that the message can name what
the expression comes to. A `mut` local, a parameter, a `for` binding and a cast
stop the fold. An expression that does not fold is never refused.

A division whose divisor is a constant zero is refused with `NK1118`. Every
other division by zero is unrecoverable at run time and names its line
(Part III A.2).

A literal that nothing constrains, `let big = 3000000000` on its own, is not
refused: it takes the first type that holds it (2.4).

### 2.3. Nullable Types (Null Safety)
A type is **non-nullable** unless it says otherwise. A variable of type
`String` always holds a string and is never `null`. A type that admits the
absence of a value is written with a trailing question mark `?`.

```nika
let strictly_string: String = "Hello"
// strictly_string = null // Error!

let mut maybe_string: String? = null     // Valid
maybe_string = "World"             // Valid (`mut`, as in 2.1)
```

A literal is a **view** of text the program was compiled with (6.6), and it
stays one wherever a `String` is wanted. Where the use only **reads** it, or
**keeps** it in a position - a field, an annotated `let`, a `return`, an element
of a list, an argument the callee keeps - into which only literals and other
views flow, nothing is allocated: the position holds the view, and static text
outlives every name. Where text of its own (an `f"…"`, a `.clone()`, a `String`
handed over that no view still reads, 6.6) flows into the same position, the literal is constructed there, as
`[1, 2]` is a `Vec` where one is wanted. A literal in a `String` that is changed, or handed on to
what takes text of its own (a `mut` or owning parameter, also through a
`match` binding or a lambda's last expression), is text of its own:
`let mut y: String = "hi"` then `y.push_str("!")` needs no copy written. A **view** of text the program *has* is not a literal,
and where it is kept `.clone()` makes the copy, written where it happens. A view
in a published `String` slot that text of its own also flows into is refused without it (`NK1106`); any other `String` slot takes the view (2.2). **`.clone()` is the one
word for a copy**, of text and of everything else: a copy of text is text of its
own. `.to_owned()` is refused naming it (`NK1189`). `.to_string()` is the text
form of a value, but **not written on text** (`NK1301`, [ADR-text-representation-v2](adr/adr-text-representation-v2.md) D8): a view is a
`String` already, and the compiler decides whether text is a view or text of
its own, so the call has no job; where a copy is meant, `.clone()` is the word.
The refusal goes by the receiver's written type: on a type parameter that is
`String` at a call, `x.to_string()` is the text itself, and nothing is copied.
On a plain text literal neither `.to_string()` nor `.clone()` is written: the
literal is the text (`NK1301`).

**A copy is written, a give is not** ([ADR-text-representation-v2](adr/adr-text-representation-v2.md)). A view that is
changed (assigned to, `+=`, a `mut` method, handed to a `mut` or `keep`
parameter, kept in an owned slot) is text of its own, and takes its source's
buffer where the source is owned here and no other view of it lives past the
change: a cut becomes a `truncate` or a `drain` of the source, and nothing is
written for it. The source is then gone; a later read of it is the error of a
use after a give, whose help writes `.clone()` on the cut. A view of a lent
parameter cannot be given: it needs `.clone()`, or the parameter says `keep`.
`replace` on a source that is not read afterwards works in that source's
buffer, which changes nothing the program prints.

**`T?` lowers to the backend's `Option<T>`**, the mapping Part III 15.2 writes
the other way round, and `null` is a reserved word (2.1) that lowers to `None`.
The `?` comes last, after the type's arguments: `Vec[i64]?` is a nullable list
and `Vec[i64?]` is a list of nullables. A tuple takes it too: `(String, String)?` is a pair that may be missing, and `p?.0` is its first part as a nullable.

**A plain value stands where a nullable one is wanted.** That is the one
widening the language has, and the compiler writes the constructor. There is no
`Some` in Nikaia. The constructor is written wherever a plain value meets a
nullable slot: an annotated `let`, an assignment, a `return`, a struct-literal
field, and a call argument. Where the compiler cannot work out the value's type,
it writes a conversion instead, which is right whether or not the value is
already nullable.

**A test that proves a `T?` is not `null` makes it a `T`** where the proof
holds ([ADR-382](adr/adr-382.md)), for a local, a parameter, or a path of
fields from one (`p.name`, `self.cache`):

```nika
if x != null && x > 3 { use(x + 1) }   // `x` is an i64 on the right and in the body
if x == null || x > 3 { … }            // and on the right of `||`
if x == null { return }                // and in the rest of the block
while x != null { x = next(x) }        // and in the body, up to the write
```

The proof holds in the operand after `&&` (what the left proves true) and
after `||` (what the left proves false), in the branch the condition leads
into (the `else` branch gets what it proves false), in a `while` body, and in
the rest of a block after an `if` whose branch leaves with `return`, `break`,
`continue` or `throw`, and in the body of a `match` arm whose guard proves it
(`(x, _) if x != null => x`; no other arm sees that proof). `!` swaps true
and false. Elsewhere the name is the
`T?` it was declared. An assignment to the name after the test ends the proof
there, and a loop inside the proven region that assigns it ends it for the
whole loop; a use that needs a `T` after that is `NK1102`, naming the
assignment.

A path of fields is proved like a name, at any depth. Its proof ends at an
assignment to the path or to a path it is part of (`p.name = …`, `p = …`), at
a `mut` hand-over of either (a `mut self` method called on it, a `mut`
argument), and at a lambda or a task (an `async` form, a `par_iter` element, a `select` arm) that sees
the root; a write to a sibling (`p.age = 3`) and a call that only reads keep
it. A read through an index or a call (`v[i].f`, `f().x`) is not a path and
proves nothing. A binding in a condition (`if let v = x`, `if x is Some(v)`)
is refused: `match` binds the value an enum or a `T?` holds.

A `let` of `null` takes its type from a later use: `let mut m = null` followed
by `m = "hi"` is a correct program. Where no use says a type, the compiler
refuses the `let` with `NK1342`, and the type is written on it:
`let m: String? = null`.

### 2.4. Type Inference
Nikaia is **statically typed**: the type of every variable is known at compile
time. A type is rarely written. The compiler uses **type inference** to deduce
the type from the value.

```nika
let name = "Nikaia"  // Compiler knows this is a String - a view of static text
let count = 42       // an i32, because nothing here asks for anything else
```

**A number takes the type its use asks for. Where nothing asks, it takes the
first type that holds it** — `i32`, and `i64` where an `i32` is too small:

```nika
let count = 42          // an i32: nothing asks, and an i32 holds it
let big = 3000000000    // an i64: nothing asks, and an i32 does not
let m = 3000000000      // also an i64 - here because the line below asks
println(f"{wide(m)}")   // fn wide(n: i64) -> i64
let small = 42
println(f"{wide(small)}")  // an i64 here: the use decides, and 42 holds in one
```

The use is asked first and the size second. So `small` may still become an
`i64`, and `big` never has to be annotated to be one. An integer `comptime` is
such a number whatever computed it, and each use may take it in its own type
(Part II 10.2). A number too large for an
`i64` is refused unless a use asks for a `u64`.

**A use is anything the function does with the name**: the parameter it is
handed to, a typed value it meets in an operation or a comparison, an annotated
`let`, a field or a `return` it goes into, a value assigned to it or from it,
and an index, which asks for an `i64` only where nothing else asks. The compiler
reads every use in the function and writes down the type it decides, among all
five integer types. Two uses that ask for two types are refused (`NK1200`), with
the annotation to write. Where no use asks, what the name is given decides:
`let mut n = 1` followed by `n = 3000000000` is an `i64`, and a value it is
given that the decided type does not hold is `NK1116`, naming the use.

**A sum of numbers is a number**, so the same rule decides it. So are a
product and a shift: the value is computed exactly, and a shift loses bits only
in a type a use asks for (2.2):

```nika
let c = 2000000000 + 2000000000   // an i64: nothing asks, and an i32 does not hold it
let small = 2 + 3                 // an i32, the same as any number that fits
let k = 1 << 40                   // an i64: 1099511627776
let top = 1 << 31                 // an i64: 2147483648
let bit: i32 = 1 << 31            // -2147483648: the i32 is asked for
```

**A name is where the widening stops.** A name already took a type, and
arithmetic happens in the type of its operands where no wider type is stated
for it (2.2):

```nika
let a = 2000000000        // an i32 - the first type that holds it
let c = a + a             // refused: this comes to 4000000000, which an i32 does not hold
let b: i64 = 2000000000   // say so, and the sum is an i64
let d = b + b             // 4000000000
```

The way out is the annotation on the third line.

The question is about the **value**, not the digits: `-2147483648` is an `i32`.
`NK1116` answers the case where a type **stands beside** the literal (an
annotated `let`, a `return` against a declared result, an argument whose
parameter says what it takes) and is silent otherwise (Part III, C.4). An
operation over names whose type is pinned is asked wherever it stands - in an
`f"…"` hole, a condition, a list - and refused once, at the innermost operation
that overflows. A
constant is widened where an `i64` holds it and refused with `NK1116` where no
type does or where a name pinned a narrower one. Two positions take their type
from **where they stand** and are left alone: a sequence index and a repeat
count, both counted by the machine.

### 2.5. Strings, Plain and Interpolated
There are two string literals, and the difference is one character at the front.

```nika
let name = "Nikaia"

println(f"hello, {name} - {name.to_uppercase()}")   // f"…" - the braces are code
println("hello, {name}")                              // "…"  - the braces are braces
```

**`"…"` is text.** A `{` in it is a brace and nothing else, so a program that
writes JSON, CSS or a regular expression writes the braces as they are:

```nika
print("{}")               // prints {}
print("\\d{3}")            // a regular expression, written as one
print("{ margin: 0 }")    // a rule, not a hole
```

**`f"…"` has code in it.** Between `{` and `}` stands an expression: a name, a
field, a call, an index. It is written as code is written anywhere else, so a
string inside a hole has plain quotes: `f"{greet("Ada")}"`. What follows a `:` inside a hole says *how* to write
the value rather than which value. The first colon that is not inside a call or
an index separates the two, so `move(by: 1)` in a hole keeps its own colon.

**The format after the colon is a closed set**, as in Rust and Python, in this
order, each part optional: a fill character and an alignment, a `0`, a width, a
precision, a base.

| written | what it does |
| :--- | :--- |
| `<` `>` `^` | left, right or centred in the width; a character before it is the fill (`{s:*^9}`), a space where none is written. Without one, a number stands right and text left |
| `0` | a number is filled with zeros after its sign: `{n:05}` is `-0042` for `-42` |
| a width | the least number of scalars written, as decimal digits: `{s:>8}` |
| `.` and digits | a float's digits after the point, rounded: `{x:.2}` is `3.14` |
| `x` `X` `b` `o` | an integer in hexadecimal (lower or upper case), binary or octal, with no prefix: `{h:016x}` |

The width and the precision are literal digits. A base on a value that is not an
integer, a precision on one that is not a float, a `0` on one that is not a
number, and anything outside the table are refused (`NK1332`), and the message
names the table.

**A hole is written as its value's text, and so is what a print call is
handed.** Text, a number, a `bool`, a `scalar` and an error (whose text is its
message) have one. A list, a map, a set, a range, a tuple, a value behind a
lock, and a struct or `enum` of the program that is not an error have none:
`f"{p}"` and `println(p)` are refused alike (`NK1201`), and the help names the
parts to write instead, such as `{p.name}`.

Inside an `f"…"`, two braces stand for one: `{{` is a literal `{` and `}}` a
literal `}`. An escape is not a hole: the `{` in `"\u{0041}"` belongs to the
escape. A `}` on its own is an error. **A plain string needs none of that**: it
has no holes, so `"{"` is a brace and `"{{"` is two.

The `f` and the quote are **one token**. `f"x"` interpolates; `f "x"` is a
variable named `f` beside a string. Whitespace never decides what a program
means. An `f"…"` is not a constant: it cannot stand as a default, a `match`
pattern or a grammar's literal. Inside a hole, `\"` is refused - a hole is
code, and a string in it has plain quotes.

**A newline is an ordinary character in a literal.** Nothing ends a literal but
the closing `"`. A literal left unterminated runs on to the next `"` in the file
or, if there is none, to the end of the file.

**A `\` introduces an escape, and the set is closed:**

| written | what it is |
| :--- | :--- |
| `\n` `\r` `\t` | newline, carriage return, tab |
| `\0` | the zero character |
| `\\` `\'` `\"` | the backslash and the two quotes, standing for themselves |
| `\xNN` | two hexadecimal digits, naming a byte: below `\x80` in text, any byte in a `'…'` that is a `u8` |
| `\u{…}` | up to six hexadecimal digits, naming any scalar: `\u{1F600}`; a surrogate is refused |

The same set holds in a `'…'`, in an `f"…"` and in a template. A `\` in front of
anything else is refused (`NK1184`), naming the set; a literal backslash is
written `\\`. A character above `\x7F` is `\u{…}`. The set is the backend's,
and a literal is written into the generated file as it stands.

**The type follows the syntax and the use, never the contents.** `"…"` is a
view of static text and `f"…"` builds a `String`, whether or not it has a hole
in it. Adding a brace to a piece of text cannot change its type. Where the use
asks for an `fs::Path`, an `f"…"` builds one, and its holes may be a path, text
or a number (Part III 17.1); a `let` without a type takes it from the binding's
first use. A path in a hole of an `f"…"` that is text is refused (`NK1201`): the text is
written `p.to_text()` or `p.display()`. Handed to `print` or `println`, a path
in a hole is written as its bytes are. `print`, `println`, `eprint` and `eprintln` also take `Bytes` and write them unchanged, `println` with a `\n` after them ([ADR-019](adr/adr-019.md) D7); `Bytes` in a hole of a text `f"…"` is refused.

**A template's holes need no `f`.** `dsl html { <p>{name}</p> } eod` (Part II)
marks the construct as a place where code appears.

### 2.6. Text: Bytes, Scalars and Graphemes

Text is UTF-8 ([ADR-320](adr/adr-320.md)), and a position in it is a
`text::Pos` ([ADR-text-positions-v3](adr/adr-text-positions-v3.md)). A text is read through a **view** that names what
it counts:

| view | an element | reads |
| :--- | :--- | :--- |
| `s.bytes` | `u8` | `s.bytes[i]`, `s.bytes[a..<b]`, `s.bytes.len()`, `s.bytes.find(…)`, `s.bytes.iter()`, `for` |
| `s.scalars` | `scalar` | `take(n)`, `skip(n)`, `count()`, `for` |
| `s.graphemes` | `String`, a view of one grapheme | `take(n)`, `skip(n)`, `count()`, `for` |

`s.bytes` is a `Bytes` (Part I 6.6) over the text's own buffer, borrowed: it
costs no copy unless it is kept beyond the text. There is no `s.len()` and no `s[i]`. `s.is_empty()` needs no view. `split`,
`lines`, `trim`, `starts_with`, `ends_with`, `contains`, `==` and `find` work
on the text itself.

```nika
let preview = title.graphemes.take(10).collect()   // ten things a reader sees
let field = record.bytes[0..<8]                     // eight bytes of a fixed format
for c in name.scalars { if c == 'ä' { … } }
```

**A position in a text is a `text::Pos`, a boundary in that one text.** It
comes from the text: `s.start()`, `s.end()`, a match, a move, a grammar run
over the text. No number becomes one, and it takes no arithmetic; two
positions of one text compare with `<` and `==`. Below the language it is a
byte offset. **A position reads as a number in a unit it names**
([ADR-text-positions-v3](adr/adr-text-positions-v3.md) D11): `p.bytes()` is the
number of bytes from the start of its text up to it, `p.scalars()` the number of
scalars, both `i64`; they are `t.before(p).bytes.len()` and
`t.before(p).scalars.count()` for the text `t` it belongs to, written where that
text has no name, as in a grammar's action. `bytes()` costs nothing;
`scalars()` counts, one pass over the scalars before `p`. No number becomes a
position again.

**A search gives a match.** `s.find(needle; from: text::Pos) -> text::Match?`
finds the first match at or after `from` (default `s.start()`), `s.rfind(needle)
-> text::Match?` the last. A match has `start` and `end`, positions of `s`, and
`m.text()`, the matched text. A needle is a text or one scalar, `s.find(',')`,
as the pattern of `contains`, `starts_with`, `split` and `replace` is (#877).

**A pattern is searched with `std::regex`** ([ADR-regex-v2](adr/adr-regex-v2.md)).
The dialect is RE2's, as Rust's `regex` crate writes it: no backreference, no
lookaround, a search in time proportional to the text times the pattern. A match
is the leftmost one, among those the one the pattern prefers. Text is matched by
scalar, and `\d`, `\w`, `\s` are Unicode classes; `(?:…)` does not capture.
A regular expression is a `regex::Regex[E]`, `E` its engine, a type implementing
`regex::Engine`: `regex::Literal`, `regex::OnePass`, `regex::Dfa`,
`regex::TaggedDfa`, `regex::BitNfa`, `regex::FlatNfa`, or `regex::Dynamic` for a
pattern compiled at run time. `regex::compile(comptime pattern) ->
regex::Regex[E]` takes a pattern the build knows - a literal, a text composed of
`comptime` values, `asset("…")` - and the build chooses `E` from it; a type
written where the result is received is held to, and a pattern that does not
parse stops the build (`NK1244`). `regex::dynamic(pattern) ->
regex::Regex[regex::Dynamic] throws regex::Error` takes a pattern known only at
run time. `regex::Any` holds a regular expression of any engine (`re.any()`).
`re.is_match(s) -> bool`, `re.find(s; from: text::Pos) -> text::Match?`,
`re.find_all(s) -> Seq[text::Match]` (not overlapping), `re.captures(s; from:
text::Pos) -> regex::Captures?` with `c.group(i)` and `c.named(name)`, each a
`text::Match?` (group 0 the whole match), `re.replace_all(s, with) -> String`
(`$1`, `${name}` in `with`) and `re.split(s) -> Seq[String]`. Every position
is a `text::Pos` of `s`. `--comptime` prints for each known pattern its engine
and what the calls on it became.

**A text is cut by name, at its own positions:** `s.before(p)`, `s.after(p)`,
`s.between(p, q)`, and `s.split_at(p)` for the first two at once. Each is a
view of `s`. A text takes no `[…]`. `between` with `q` before `p` stops the
program.

```nika
let m = line.find(";") ?? return
let name = line.before(m.start)
let rest = line.after(m.end)
```

**A position moves only in a unit it names:** `p.forward(scalars: n)`,
`p.forward(graphemes: n)`, `p.forward(bytes: n)`, and `back` with the same
options. Each gives a `text::Pos?` of the same text, `null` past either end
and, for `bytes:`, inside a scalar. Exactly one option is written (`NK1285`).

```nika
let s = "abcdefg"
let m = s.find("ab") ?? return
let q = m.end.forward(scalars: 4) ?? return
println(s.between(m.start, q))                    // abcdef
```

A number is reached through a view: `s.before(p).bytes.len()` is the byte
offset of `p`, `s.before(p).scalars.count()` its scalar count.

**A position cuts, moves and searches only the text it came from.** The
compiler keeps which text that is as it keeps a view's sources (6.6), through
parameters and results. A position of another text, or of a text chosen at
run time, is refused (`NK1214`); so is a number, and the help names
`forward` and the view. A position of `row = t.between(k, e)` is one of
`row`, not of `t`. A cut at positions is not checked when the program runs.

**A position parameter belongs to the text parameter its body uses it with:**
a cut of that text at it, a search in that text from it, a comparison with a
position of that text, or a call the callee's answer ties to that text. With
one text parameter it is that one, and a position handed back takes the text
of the position it was moved from. Where the body uses it with none of
several text parameters, the signature says which, with the spelling 6.6 gives
a source:

```nika
fn two(a: String, b: String, p: text::Pos from a) -> text::Pos? {
    return p.forward(scalars: 1)
}
```

Without `from` there, the function is refused (`NK1214`), and the help writes
the line for each text parameter. A written `from` is held to: a use of the
position with another text is `NK1214`, and so is a call that hands it a
position of another text than its argument for `a`. The source is decided from
the function alone, so a published function's ledger carries it
([ADR-text-positions-v3](adr/adr-text-positions-v3.md) D10).

**While a position is used, its text stays as it was**, as a view's source
does (6.6): changing the text in place while a position of it is still used
is refused (`NK2305`). The text may be given up: `t = other` is allowed, and
the old text lives on while the position is used, but the position stays one
of the old text, so `t.after(m.end)` after it is `NK1214`
([ADR-text-positions-v3](adr/adr-text-positions-v3.md) D9).

**A position is kept in a `text::Cursor`, never in a field** (`NK1284`). A
cursor is a text and a position in it: `text::Cursor(t)` stands at
`t.start()`; `c.at()` is the position, `c.go(p)` sets it to one of the same
text; `c.until(needle) -> String?` is the text from the position to the
next `needle` and moves past it, or `null` without moving where none follows;
`c.rest()` is the text from the position, `c.text()` the whole text.

```nika
let mut c = text::Cursor(t)
while true {
    let row = c.until("\n") ?? break
    let (name, temp) = row.split_once(";") ?? continue
    …
}
```

**A `Bytes` is one run of bytes, whatever holds its memory:** what it allocated, a `Vec[u8]` handed over with `Bytes(v)`, which copies nothing, or a mapped file (`fs::Mapped` is a `Bytes`, Part III 17.2). It reads the same in each case and is handed on by a count. A `Bytes` parameter, lent, takes any of them, and a text's `s.bytes`.

**A `Bytes` is read as a run of bytes:** `b[i] -> u8`, `b[a..<b]`, `b.len()`,
`b.find(byte; from: i64) -> i64?`, `b.iter()`, the bytes one at a time as a
list's `iter` gives its elements, `b.starts_with(prefix)` and
`b.ends_with(suffix)`, each a `Bytes` compared byte for byte,
`b.eq_ignore_ascii_case(other) -> bool`, true where both have the same length
and each pair of bytes is equal once `A`-`Z` read as `a`-`z` (every other byte
compares exactly, with no locale or Unicode folding), and
`b.text()`, which checks UTF-8 and is
`NotText` where it fails, and `b.text_lossy()`, an owned copy in which each
run that is not UTF-8 is U+FFFD. An index outside stops the program, as a list's does.
**A `Bytes` parameter, lent, takes a `Vec[u8]`, an `Array[u8, N]` or a part of
either** ([ADR-views-v5](adr/adr-views-v5.md) D11, D15): `f(b: Bytes)` called as
`f(data)` or `f(data[a..<b])` reads a changeable `data: Vec[u8]` in place, and
while the call runs the caller cannot change it. A function that keeps its `Bytes` is handed one: `Bytes(v)`.
**A `Vec[u8]` becomes text without a copy:** `text::from_utf8(v) -> String`
takes the vector over, checks once that its bytes are UTF-8 and keeps its
memory as the text; where they are not, it throws `NotText` at the earliest
byte that is not, as `b.text()` does ([ADR-373](adr/adr-373.md) D5).
**A `Bytes` searches for a set of bytes** ([ADR-375](adr/adr-375.md)):
`bytes::ByteSet([';', '\n'])` is such a set, of any bytes, built once. A set
written empty is refused (`NK1287`); one empty at run time finds nothing.
`b.find(set; from: i64) -> i64?` is the first byte of the set at or after
`from`, `b.find_all(set; from: i64) -> Seq[i64]` every one, rising, and
`b.split(set) -> Seq[Bytes]` the pieces between them by text's `split`
rules: neighbouring bytes of the set give an empty piece, one at the end an
empty last piece, an empty `b` one empty piece. `b.find_all(set).count()` counts without making a position. Each position `find_all` yields is at least `from` and below `b.len()`, and a proof may use it (Part III 14.2). `find_all` takes `scan: bytes::Scan`: `Scan::ByBlock`, the default, reads the next block when the hits of the last one are spent; `Scan::AfterHit` looks for each hit in the half block right after the one before it, which costs a compare a hit and is predicted where hits lie mostly within half a block of one another. Both yield the same positions.
**A word is read at a position, in the order its name says:** `b.u32_le(i)`
and `b.u64_le(i)` read 4 or 8 bytes from `i`, least significant first, as a
`u32` or a `u64`; `b.u32_be(i)` and `b.u64_be(i)` read them most significant
first. Each reads what `b[i..<i + n]` reads and stops the program where that
cut would. No read goes past the end: a loop that reads whole words up to its
last row runs over a copy of the last bytes with zeros behind them,
`Bytes(tail)` ([ADR-320](adr/adr-320.md) D13).
**Vectors are `std::simd`'s** ([ADR-377](adr/adr-377.md)): `simd::Lanes[T]`
holds as many lanes as the build's widest vector register (`Lanes[T].count`, a
constant of the build), `simd::Fixed[T, N]` holds `N` lanes on every target, `N`
a literal power of two from 2 to 64 (`NK1297`); `T` is `u8`, `i8`, `u16`, `i16`,
`u32`, `i32`, `u64`, `i64`, `f32` or `f64`; `i8`, `u16` and `i16` are lane types only. Both are
made by `simd::load(b, at)`, which reads what `b[at..<at + count]` reads and
stops the program where that cut would, or by `simd::splat(x)`, each taking its
type from what receives it (`NK1245` without one); `v.count()` is the lane
count. They offer lane by lane `wrapping_add`, `wrapping_sub`,
`wrapping_mul`, `saturating_add`, `saturating_sub`, `min`, `max`, `& | ^ !`,
`<<` and `>>` by a constant, `simd::select(mask, a, b)`, the comparisons `eq`, `ne`,
`lt`, `le`, `gt`, `ge`, which answer a `simd::Mask[T]` (a `Fixed[T, N]`'s is `simd::Mask[T, N]`), and the reductions
`wrapping_sum`, `min_lane` and `max_lane`. `+ - * / %` are not operations of integer lanes
(`NK1296`); a lane shift's count is a literal below the lane's width (`NK1299`). Only a `Fixed` offers `lane(i)`, checked as an index,
`simd::Fixed::from([…])`, `shuffle(of)` by constant indices within its lanes
(`NK1298`), `a.shuffle_with(b, of)`, whose constant indices read `a` and `b` written one after the other, `0..<N` a lane of `a` and `N..<2N` one of `b`, each below `2N` (`NK1298`, [ADR-377](adr/adr-377.md) D12), and on `Fixed[u8, N]` `lookup(idx)`, lane `i` its lane `idx.lane(i)`, each index proved below `N` (`NK1298`), or `lookup_or_zero(idx)`, which answers 0 for an index outside ([ADR-377](adr/adr-377.md) D10), `dot_pairs(w)`, which multiplies lane by lane and adds each
neighbouring pair into one lane of twice the width (`u8` by `i8` into `i16`,
saturating, `i16` by `i16` into `i32`, wrapping), `widen` and `narrow_saturating`. A mask is read as
positions: `first() -> i64?`, `last() -> i64?`, `positions() -> Seq[i64]` rising, `count()`,
`any()`, `all()`, and combined with `& | !`; each position is at least 0 and
below the lane count, and a proof may use it. **Float lanes** (`f32`, `f64`, [ADR-377](adr/adr-377.md) D9) offer `+ - * /` lane by lane with the scalar's IEEE meaning, `sqrt`, `abs`, `min`, `max`, `select`, the comparisons, `min_lane` and `max_lane`, and on a `Fixed` `lane(i)`, `simd::Fixed::from([…])`, `shuffle(of)` and `shuffle_with(b, of)`, which move each lane's bits unchanged (D16), and `sum()`, which adds neighbouring pairs to one lane in a fixed order; the integer operations are not theirs.

**A `'…'` is a `u8` or a `scalar`, by its use.** One ASCII character is either;
`'\xNN'` above `\x7F` is only a `u8`; one scalar that is not ASCII is only a
`scalar`. A literal its uses do not type is a `scalar`. A `let` of one without an
annotation is typed by its uses, as a number's is (2.4): `let c = ';'` then
`b.find(c)` is a `u8`, and uses that ask both are `NK1200`. A surrogate is
refused (`NK1184`).
Several scalars that normalise (NFC) to one are that one, with the warning
`NK1213`; anything else is refused with `NK1212`, which hands over the text
literal: `"👍🏽"`.

**A grapheme is the standard library's.** `s.graphemes` follows Unicode's
segmentation rules in the version of the `std` the program is built with. A
grapheme is a view of text, compared with a text literal.

**`==` compares bytes, and so does a hash.** A precomposed and a decomposed `ä`
differ. `s.normalized(text::Form::Nfc)` - or `Nfd`, `Nfkc`, `Nfkd` - makes a
text that compares as its form says.

**`s.quoted()` is the text as source writes it.** It returns the text between double quotes, written exactly as Rust's `{:?}` writes a string: `\"` and `\\`, `\n`, `\t`, `\r` and `\0`, `\u{…}` for the other control characters and for characters that do not print, and every other character, `ä` among them, as it is. Read as a literal (2.6), the result is the same text.

---

## Chapter 3: Control Flow

Control flow is the order in which statements and calls are executed.

### 3.1. Expressions and Blocks
Nikaia is an **expression-oriented language**: almost every construct has a
value. A **block** is a group of statements surrounded by curly braces
`{ ... }`. The last line of a block is the value of that block.

```nika
let result = {
    let a = 5
    let b = 10
    a + b  // Returns 15
}
```

**A statement begins a line.** Two statements on one line are a parse error: `println!("hi")` is not `println` and then `!"hi"`, and `let a = 1 2` is not `let a = 1` and then `2`. The first statement of a block may stand on the line of its `{` (`{ return 0 }`), and a jump's trailing condition (`return 0 if done`) is part of its statement. A `-` that begins a line begins an expression and never subtracts from the line above it, as a `[` or a `(` there does ([ADR-390](adr/adr-390.md)); a subtraction broken over lines keeps its `-` at the end of the line.

A block's last line is the **block's** value; `return` is the **function's**.
A `return` written at the end of a block that is itself a value (a `match` arm,
3.4; an `if` branch whose value is taken, 3.2; a `catch` handler, 7.1) leaves
the enclosing function rather than handing that block a value. The one block
that is its own function is a lambda, whose `return` leaves the lambda (5.3).

### 3.2. Conditional Logic (if / else)
The `if` expression tests a condition of type `bool`. Where the condition is
true it evaluates the first block; otherwise it evaluates the `else` block.
`if` is an expression, so its value may be bound to a variable.

```nika
let age = 18

let status = if age >= 18 {
    "Adult"
} else {
    "Minor"
}
```

After `else`, an `if` may stand where the block would stand: **`else if`**. A
chain is one `if` inside another with the inner braces left out, so every rule
of `if` holds at every link:

```nika
let grade = if score >= 90 {
    "A"
} else if score >= 80 {
    "B"
} else {
    "C"
}
```

**A condition is an ordinary expression.** Every expression the language has
may stand there, with the same operators, the same precedence and the same
associativity as anywhere else. `&&`, `||`, `!`, `??`, `as`, `null`, a tuple and
a range are all conditions.

**One rule concerns the brace.** The `{` after the condition opens the
**body**, so an expression that *starts* with a brace is parenthesised:

```nika
if p == (P { x: 1 }) {          // the parentheses say which `{` is which
    …
}

if (match n { 1 => 10, else => 20 }) > 15 {
    …
}
```

That is the whole of the difference between the head of an `if`, a `while` or a
`for` and any other position. Every expression is reachable.

**A jump may carry its condition after it** ([ADR-276](adr/adr-276.md)).
`return`, `throw`, `break` and `continue` take an `if` on their own line, and
the line means `if cond { jump }`:

```nika
fn limit(speed: i64) -> i64 {
    return 250 if speed > 250
    return speed
}

fn first_even(numbers: Vec[i64]) -> i64 {
    for n in numbers {
        continue if n % 2 != 0
        return n
    }
    return 0 - 1
}
```

`throw TooFast(speed) if speed > 250` reads the same way. Nothing but a jump is
guarded like this, and an `if` that begins a line is a statement of its own.
`return if c { a } else { b }` is still a `return` of an `if` expression.

### 3.3. Loops
A loop repeats code.

**The `while` Loop**
A `while` loop repeats its body as long as its condition is true. The condition
is worked out before every turn, the first one included: where it is false at
the start, the body never runs.

```nika
let mut count = 0
while count < 5 {
    println(f"Count is {count}")
    count += 1
}
```

**The `for` Loop**
A `for` loop iterates over a sequence, such as a range of numbers or a list.

```nika
// Iterates from 0 to 4: `..<` stops before its end.
for i in 0..<5 {
    println(f"Index: {i}")
}
```

**`a..=b` includes its end and `a..<b` excludes it.** The spelling is the same
in a `for`, in a slice, as a value and in a pattern. A bare `a..b`
includes its end as `a..=b` does, and is warned of for not saying so; `nikaia fix`
writes the `=` ([ADR-patterns-v1](adr/adr-patterns-v1.md) D28, D29, `NK1434`). A range is an
ordinary expression: it may be given a name, passed, or indexed with. A range
binds **looser than every operator in it**, so `0..<n - 1` is a range ending
below `n - 1`, not a range with something subtracted from it.

**A range is a value, and walking it does not use it up.** A range kept in a
name is walked as often as a program likes, from either end, and in steps:
after `let days = 0..<n`, both `for d in days` and
`for d in days.step_by(7).rev()` walk it, the second every seventh day counted
back from the last. A sequence something **produces** — `keys()`,
`io::lines()`, `xs.iter().map(…)` — is walked once, and a second walk is refused
(`NK2702`, Part III C.3). Whether one can be walked from its back end is known
to the compiler: a range, a list's `iter()`, `scalars` and a `map` over any of
them can; `io::lines()` cannot, and `rev()` on it is refused. A program's own
type joins them with `impl Iterator` (4.7): a `for` walks it, once unless its
`impl` says `replays`, from the back only where it says `ends`
([ADR-iterator-v2](adr/adr-iterator-v2.md)). A range in a
list's brackets reads a **run** of it, a view, whether the range is
written there or kept in a name.

A `for` over a list **lends** it: the elements are looked at, and the list is
still there when the loop is over. Only where the list is a variable of the
function's own (a `let`, or a `keep` parameter) and nothing reads it after the
head, its last use, does the loop **take** the elements: each binding is then
the element itself, which the body may keep without a copy (6.5). Changing the list inside the loop is refused with `NK2305`; what the loop wants to add is collected and added after it. A binding is a view of its element, so an
element kept past the turn, text in a field for instance, is kept as a copy,
`.clone()`; a number, a `bool` and a `scalar` are the element itself. A map is
walked as pairs, `for (key, value) in scores`. A `for` head takes the pattern a `let` takes, nested tuples and `_` included, `for (name, (line, col)) in places`, and no variant (`NK1259`). Taking the elements out of a field, a `mut` parameter or
another place is written, `for x in xs.drain()` (6.5). A `ref` written in front of the list is refused with
`NK1137` (6.5).

**A `for` binding changes only with `mut`, and `mut` means what it means on a
`let`** ([ADR-views-v5](adr/adr-views-v5.md) D24, D25). A change to a binding without it is
refused with `NK1139`. `mut` stands in front of the whole head,
`for mut p in team`, `for mut (a, b) in pairs`, as in front of a `let`'s, and
marks every name in it. In front of one name of a tuple, `let (tx, mut rx) = …`
or `for (k, mut v) in m`, it marks that name alone, as `let mut` on it would;
over a map, `for (k, mut v) in m` changes the values in place, and a `mut` on
the key is `NK1306`. In a lambda's tuple parameter one marked name is not
supported yet, `NK1307`. Over a
list or an array that the function may change, the binding is a view of the
element, and a change reaches the list:

```nika
struct P { pub n: i64 }

fn main() throws {
    let mut v: Vec[P] = [P { n: 1 }, P { n: 2 }]
    for mut p in v {
        p.n = p.n + 1                // changes `v`
    }
    let mut counts = [1, 2, 3]
    for mut n in counts { n = n * 2 }   // `counts` is [2, 4, 6]
    for mut i in 0..<3 {
        i = i * i                    // a range's number is the turn's own
        println(f"{i}")
    }
}
```

Over a list the function may not change, `mut` is `NK1139` at the list. Over
elements the loop owns - `xs.drain()`, a range - the binding is the turn's own,
as `let mut y = x` is. A map's **key** and a set's element take no `mut`,
`NK1306`: the key decides where the entry stands, so it is taken out and
inserted again after the loop. A map's values are not changed by a loop over
the map yet (that needs the one-name `mut` above); a value is changed by key,
`m[k]`. While the element is a view the body uses the
list neither to change nor to read it (`NK2305`); what it needs of the list is
read into a name before the loop. The view is given back whole at the end of
each turn (6.5).

**Leaving a loop early: `break` and `continue`**

`break` leaves the loop. `continue` skips the rest of this turn and starts the
next one. Both act on the **innermost** loop around them:

```nika
let mut first_even = 0 - 1
for n in numbers {
    if n % 2 != 0 {
        continue                 // not this one; take the next
    }
    first_even = n
    break                        // found it; stop looking
}
println(f"{first_even}")         // the loop is over, the program is not
```

A `break` leaves the **loop** and a `return` leaves the **function**. After the
`break` above, the `println` runs.

Three rules govern them:

* **Neither takes a value.** A loop is a statement and hands back nothing.
  `break n` is refused rather than read as a `break` followed by a statement
  `n`:

  ```
  error[NK1133]: Nothing after `break` in the same block can run.
  ```

* **There is no label.** `break` acts on the loop it is written in, and there
  is no way to name an outer one. A program that leaves two loops at once
  leaves the inner one and tests outside it, or `return`s where the function
  has nothing left to do.

* **A jump does not leave a function.** A `break` whose loop is outside a
  **lambda**, a **task** (an `async` form, 8.1.2) or a DSL fold's step
  is refused. Each of those is a function of its own, and a jump is a jump to a
  place in the same function:

  ```nika
  for x in xs {
      let each = fn (n) {
          break                  // error[NK1132]: the nearest loop is
      }                          //               outside this lambda
  }
  ```

  Such a lambda hands back a `bool`, and the loop tests it. A `catch` handler
  is **not** a function of its own: a `break` in one leaves the loop around it:

  ```nika
  for p in paths {
      let text = fs::read_to_string(p, fs::Root::Anywhere) catch { break }
      seen += text.bytes.len()
  }
  ```

**A loop can fail.** Some sequences a `for` walks are read *as it goes*, such
as standard input's lines. Getting the next element can fail. When it does, the
loop stops and **the failure leaves the function**, exactly as a failing call
would (Chapter 7). The function declares it:

```nika
use std::io

fn tally() -> i64 throws {           // without `throws`: error[NK2701]
    let mut n = 0
    for line in io::lines() { n += 1 }
    return n
}
```

Nothing marks the loop, as nothing marks a call that can fail. The same rule
applies at the *end* of a block, where a resource's cleanup can fail and the
function that owns it declares it (6.4).

A program that wants to handle a failed step and read on writes a `catch`
right after the loop's closing brace ([ADR-loop-failure-v2](adr/adr-loop-failure-v2.md) D8). It
runs when getting the next element fails, not for a failure in the body, and
its arms match the step's errors, as a `catch` over a call does (7.1). The
error's type says how the loop goes on: after an error the sequence names in
`resumes` (3.3) it is past the bad element, and an arm for it reads on by
itself; after any other error the sequence has ended, and an arm for it leaves
the loop, where `continue` is `NK2706`:

```nika
use std::io

fn main() throws {
    let mut bad = 0
    for line in io::lines() {
        println(line)
    } catch {
        io::IoError::NotText(t) => bad += 1    // read on after the line
        else => throw error                    // the input is gone
    }
    println(f"bad: {bad}")
}
```

A `catch` without arms is allowed where every error of the step resumes, or
none does; over a step that can throw both it is `NK2707`, and the program
writes an arm for each.

Getting the next element can also **pause**, and nothing marks that either. A
loop over standard input gives its thread up between lines. The library says
which sequences are like that; a program writes `for`.

Most loops cannot fail. A range, a list, a map: nothing is read.

**There is no third loop form.** A loop that does not end on its own is written
`while true { … }`, and it is left by a `break`:

```nika
let mut n = 0
while true {
    n += 1
    if n == 5 {
        break
    }
}
```

There is no `loop` keyword. `break` hands back nothing. A function whose last statement is a `while true` that no `break` leaves needs no `return` after it, whatever type it declares: it never reaches its end ([ADR-276](adr/adr-276.md) D6).

### 3.4. Pattern Matching (`match`)
The `match` expression compares a value against a series of patterns. Every
possible case is handled.

```nika
let value = 2

match value {
    1 => println("One"),
    2 => println("Two"),
    else => println("Something else"), // `else` is the arm taken when nothing above matched
}
```

A pattern is one of seven things, and each is read the way it is written:

| pattern | matches |
| :--- | :--- |
| `else` | anything, and binds nothing: the arm taken when none above it matched. `_` in this position is refused: it is the **ignore pattern**, which stands in a tuple position, as a parameter and as a part of a pattern, `(0, _)` |
| `1`, `"text"`, `true`, `'n'` | that value |
| `Op::Times` | that variant |
| `Message::Write(text)` | that variant, binding what it carries |
| `Message::Move { x, y }` | that variant, binding its fields by name: `x` is short for `x: x` |
| `other` | anything, and **binds it** to that name |
| `null` | over a `T?`, the value that is not set; every other arm of that `match` matches the `T` inside, so a bare name binds the `T` and `0` compares with it (ADR-patterns-v1). In a tuple, a bare name at a `T?` position binds the `T` once the arms before it have taken `null` there: after `(null, null)` and `(null, y)`, `(x, _)` binds `x` as the `T` (ADR-patterns-v1 D37). Over a type that is never `null` it is refused with `NK1259` |

The last two rows are one rule: a path with `::` in it names a variant, and a
bare name binds. `Quit` is a variant *of* `Message`, never on its own.

**An enum with exactly one variant is written by its type's name**
(ADR-patterns-v1): `Exit(c)` is `Exit::Code(c)` and `Pos { x, y }` is
`Pos::At { x, y }`, as a pattern and as a value. A bare name still binds, so a
unit variant's pattern is written long, or as `else`. The short form of an
enum with more than one variant is refused with `NK1252`.

**Eight more shapes**:

| pattern | matches |
| :--- | :--- |
| `(0, 0)`, `(0, y)` | a tuple, position by position |
| `(0, y) \| (y, 0)` | either alternative; every alternative binds the **same set of names**, and alternatives that bind different names are refused with `NK1155` |
| `200..=299`, `200..<300` | a range, with its end or without it, spelled as everywhere else (3.3). One that holds no value, `9..=5`, is refused |
| `(x, y) if x == y` | a **guard**: the arm matches only where the condition holds, and the word is `if` |
| `Event::Click(Point { x, .. })` | a pattern inside a pattern, and `..` for the fields this one does not name |
| `Held::Precondition(..)`, `Held::Precondition(c, ..)` | that variant, whatever values it carries, binding none (ADR-patterns-v1); beside other parts, `..` is the values they do not name, as in `(a, ..)`. On a variant without values it is refused with `NK1255` |
| `[]`, `[x]`, `[first, .., last]`, `[h, ..rest]` | a `Vec[T]`, an `Array[T]` or a view of either, element by element (ADR-patterns-v1). `..` is the elements not named and binds nothing; `..rest` binds them as a view of the run. A pattern has at most one `..` (`NK1258`), and a `match` with a list pattern needs `else` |
| `Point { x: 0, y }`, `Move { x: px, .. }` | a field against a pattern: `x: 0` matches where the field is `0`, `x: px` binds the field to the name `px`, and `x: Op::Times` or `x: (0, y)` reaches inside it. It names every field, or ends with `..`; one that leaves a field out otherwise is refused with `NK1234`, one naming a field the type does not have with `NK1107`, a private one with `NK1110` and one field twice with `NK1172` |

**`..` in a pattern is the rest**: in a struct pattern *the rest of the
fields*, in a tuple's, a variant's or a list's brackets *the rest of its
values*. A range is `..=` or `..<`. In a call's parentheses,
`..t` is a spread (5.1, [ADR-call-spread-v1](adr/adr-call-spread-v1.md)).
The position says which.

**A `match` reads what it binds.** Over a name the function owns, an arm that
only reads a part it binds takes a view of it (6.5), and the name is whole
after the `match`: it may be matched again, printed, or handed on. An arm that
keeps the part — pushes it into a list, returns it, hands it back as the arm's
value, changes it — takes it, and the name is gone afterwards, as it is after
any hand-over. A number, a `bool` and a `scalar` are copied either way.

**Every case is covered.** A `match` over an **enum** is complete when every
variant is named (an or-pattern names each variant in it), and needs no `else`. A `match` over anything else needs an
`else`, or a bare name, which catches everything; over a **struct**, a pattern of
that struct whose every field is a binding, `_` or left to `..`, `Point { x, .. }`,
catches everything too. `bool` is the exception: `true` and `false` are two arms and a complete
`match`. An incomplete `match` is refused with `NK1151`, which names what is
missing: the variants, or `else`. A guarded arm covers nothing, so a `match`
whose only catch-all carries an `if` is refused with `NK1151`. A `match` over a `T?` with a `null` arm is complete
when an unguarded `null` arm or `else` covers `null`, and the other arms cover
the `T`: `null => …` and `n => …` are a complete `match`. `Some(…)` and `None` are not patterns of a `T?` and are refused (`NK2704` for `Some(…)`, `NK2705` for `None`), unless the subject's type declares such a variant.

An arm's body is an expression or a block. The expression may be a `throw`, a
`return`, a `break`, a `continue` or a `panic(…)`. Their type is **never**, so
an arm that throws sits beside an arm that hands back a value, and the `match`
is that value's type:

```nika
match step {
    (Op::Times, n)  => { value = value * n }
    (Op::Divide, n) => { value = value / n }
}
```

### 3.5. Null Safety Operators
A member of a nullable type is reached through an operator that handles the
`null` case.

* **Safe navigation (`?.`):** reaches a member only where the receiver is not
  `null`. Where the receiver is `null`, the expression is `null`. A **field**
  and a **method** are both members, and a method call takes its arguments
  there as it does anywhere.
* **Null coalescing (`??`):** supplies a fallback value where an expression is
  `null`. A chain may be written: `a ?? b ?? c` takes the first that has a
  value. The fallback is of the type the left side holds: `a ?? b` on an
  `a: T?` is a `T`, and a `b` of another type is refused. Where the last
  fallback may be `null` too, so may the answer: `a ?? b`
  with a `b: T?` is a `T?`. The fallback is one value - a literal, a name, a
  call, a field, a jump, or an expression in brackets - so `a ?? 0 > 3` is
  refused and `(a ?? 0) > 3` is written. There is no postfix `??`: `a??` is
  refused, naming `a ?? b`, a jump and `a ?? panic("…")`
  ([ADR-279](adr/adr-279.md) D1, D3).

```nika
// If find_user returns null, 'name' becomes null.
let name = repo.find_user(id)?.full_name

// A method is a member, so it is reached the same way.
let greeting = repo.find_user(id)?.greet("Hallo")

// If 'name' is null, "Guest" is assigned.
let display_name = name ?? "Guest"

// And a fallback may have a fallback.
let shown = nickname ?? name ?? "Guest"
```

**The result of a `?.` is a `T?`.** Where the member is itself a `T?`, the
result is flattened: `a?.b?.c` never reaches through a nullable of a nullable.
A read of a map whose values are `T?` is flattened the same way (4.5).
The compiler decides which case applies from the declared type.

**`?.` or `??` after a type that cannot be absent is a warning.** A type that
is not `T?` always has a value: `s?.is_empty()` is `s.is_empty()`, with the member's type
and the warning `NK1217`; `s ?? "b"` is `s`, its fallback never runs, and the
warning is `NK1216`.

**After a list's index they are refused.** A list's index is a `T` (4.5), so
`xs[i] ?? 0` over a `Vec[i64]` is `NK1211` and `users[i]?.name` over a
`Vec[User]` is `NK1121`: one past the end stops the program, and neither
operator guards an index. Over a `Vec[i64?]` the index is an `i64?`, and `??`
replaces a `null` element.

**`?.` takes nothing.** It reaches through a view of its receiver, so `user` is
usable on the line after `user?.name`. What comes out is a copy where the
member copies and a view of the receiver otherwise, as a field read is (6.6).
A method that changes its receiver changes it in place, and the receiver is
declared `mut` as for `.`: `v?.push("x")` pushes into the list `v` holds, and
where `v` is absent nothing runs, the arguments included.
A receiver that is a call's result is a temporary: a field reached through it
is taken out of it, and a method that hands back a view of it keeps it, to the
end of the block, in a binding the compiler writes on the line before. Where
that would change what runs (on the lazy side of `??`, `&&` or `||`, in a
`match` arm, after another call in the same statement) or where the view is
the block's value or the result, the line is refused, naming the `let` to
write ([ADR-278](adr/adr-278.md) D22).

**`??` takes its left side where the answer is kept, and lends it where the
answer is only read** ([ADR-279](adr/adr-279.md) D5), as an argument is lent or
handed over (6.6). `println(user ?? "Guest")` leaves `user` usable on the next
line; `let shown = user ?? "Guest"` takes `user`, as `let b = a` takes `a`.
The positions that only read are an argument the function only reads, an
`f"…"` hole, a comparison of text, and the receiver of a method that only
reads it. A value that is a word by its kind - a number, a `bool`, a `scalar`, an
enum whose variants hold nothing - is copied at a read rather than lent; every
other type is lent, at every size ([ADR-279](adr/adr-279.md) D8).

**A left side that is itself only borrowed, beside a fallback that jumps, is
a view wherever it stands** ([ADR-279](adr/adr-279.md) D10): over a lent
`c: Contract`, `let s = c.signature ?? return false` binds a view of the field.
Nothing can take a part of a loan, and a `return`, `throw`, `continue` or
`break` has no value of its own, so the answer can only be the left side,
lent. Kept past the loan - returned, stored, pushed - the view is refused, and
`.clone()` is the copy.

**`?.` reaches a method.** `find(1)?.greet("Hallo")` calls the method only
where there is something to call it on; the arguments reach it, and the result
is a `T?` like any other reach. It flattens where the method's own result is
already a `T?`. A method may **pause** and may **fail**, and a `?.` on one
carries both.

**A `?.` guards its own member and no more.** Where the receiver is absent, the
whole expression is `null` and what follows is never reached. A `.` written
*after* the reach is reaching into a `T?`, and is refused where it is written
with `NK1125`: `T?` is a type of its own (2.3), and a member of `T` is not a
member of it. So `a?.b.c` is refused and `a?.b?.c` is the program.

---

## Chapter 4: Data Structures

### 4.1. Structs (Custom Data Types)
A **struct** groups related values under a single name.

**Visibility and Encapsulation**
**Everything is private unless it says `pub`.** That includes a struct and its
fields.
* A struct another package may use is marked `pub`.
* The fields of a public struct stay private unless each is marked `pub`.

```nika
// file: users.nika

// The Struct is public, but fields are private
pub struct User {
    username: String,
    email: String,
    is_active: bool,
}
```

**A field may have a default**, a build-time value written after its type
([ADR-331](adr/adr-331.md) D5, [ADR-option-default-v1](adr/adr-option-default-v1.md)):

```nika
pub struct Page {
    pub size: i64 = 50,
    pub cursor: String?,
}
```

A struct literal may leave such a field out, and the field takes its default:
`Page { cursor: null }` has a `size` of 50. A literal that leaves out a field
without a default is refused with `NK1234`. The default is evaluated once,
while the package that declares the struct is built.

**A struct states its rule with an `assert` after its fields**
([ADR-contracts-v1](adr/adr-contracts-v1.md)):

```nika
pub struct Piece {
    start: i64,
    end: i64,
    assert(0 <= start && start <= end; message: "a piece ends after it starts")
}
```

The claim reads the fields by name, and it is the type's **invariant**. It
holds after every construction - a literal, a `with`, the constructor's
result - at the end of every method that changes the value, and after every
write to a field from outside such a method; inside a method it may be broken
for a while. A write to a field is any change to it: `x.f = v`, `x.f op= v`, a
method that takes `mut self` called on `x.f`, and `x.f` passed as a `mut`
argument, where the rule holds once the call returns. Each of these points is
proved, or where the compiler cannot, refused or checked as the build says, as any `assert` is (Part III 14.2). Wherever a value of the
type is read, the rule is a fact the compiler proves from. Where a struct with
private fields writes no rule, the compiler may find one its package's code
always keeps, and uses it only as a fact. A generic struct (`struct Table[K, V]`)
states its rule the same way; the rule is proved or checked once, in the
generic code, and holds for every type it is given (ADR-contracts-v1 D23).

### 4.2. Constructors and Instantiation
A struct literal `Type { field: value }` names fields, and a private field
cannot be named from another package. A type another package constructs
provides a public **constructor**.

**The Anonymous Constructor (`pub fn`)**
An `impl` block may declare one function with no name. That function is called
when the type name is invoked like a function: `User(...)`.

* **Inside the package:** code builds the value with the struct literal, because
  it may name the private fields.
* **Outside the package:** code calls the public anonymous constructor.

```nika
// file: users.nika
impl User {
    // The Constructor
    // It accepts positional arguments (Subject Zone)
    pub fn(username: String, email: String) -> User {
        // We can access private fields here because we are inside the module
        return User {
            username: username,
            email: email,
            is_active: true, // Default logic handled internally
        }
    }
}
```

**A struct literal is written with braces, and only with braces.**
`User { username: name, email: address }` is the literal. `User(a, b)` is a
**call**, of the anonymous constructor or of anything else. Where the name is a
type with fields, `Type(field: value)` is refused with `NK1146`, naming the
braces; a `std` type without them, such as `collections::BTreeSet`, has no
literal, and an option its constructor does not take is `NK1109`.

**A type is constructed by its anonymous constructor**, in `std` as in a
`.nika` file: `Vec()`, `String()`, `HashMap()`, `Stats(first)`. A written
`Type::new` is refused with `NK1149`, in a call and as a value alike; the
constructor handed over as a **value** is the same spelling,
`par_fold(M, Summary, …)`. The ledger writes `Type::new`, the name the lowering
uses.

**Room ahead is an option of the constructor.** `Vec(capacity: n)`,
`String(capacity: n)`, `HashMap(capacity: n)` and `HashSet(capacity: n)` build
the same empty value as `Vec()`, with room for `n` elements (bytes, entries)
held ahead, so the first `n` pushes ask for memory once. The option's default is `0`, which is `Vec()`;
a negative room stops the program, as any negative count does. The compiler
never holds room ahead on its own: a capacity is a promise about memory, and
programs say their promises (ADR-149 D5). Where a `String` that starts empty
grows only by pushes of the parts of one source its loop walks, so that the
source's length bounds it, the compiler warns (`NK1385`, #1933) and its help
writes `String(capacity: s.bytes.len())`.

```nika
let n = 10
let mut squares = Vec(capacity: n)
for i in 0..<n {
    squares.push(i * i)
}
```

**A copy with fields changed: `with`.** `with` writes a copy of a value with
named fields changed, without naming the rest:

```nika
let moved = p with { x: p.x + 1 }
let stats = old with { count: old.count + 1, sum: old.sum + t }
```

The braces are the struct literal's, with its field list and its shorthand.
`with` names top-level fields only: a field of a field is
`p with { pos: p.pos with { x: 1 } }`. The fields not named are **moved** from
`p`, never copied unseen. Where one of them is a text or a list and `p` is used
afterwards, the refusal names the copy to write. Across a package, `with` names
`pub` fields only, as a literal does.

A field the type does not have is `NK1107` and a private one `NK1110`, both the
literal's own refusals. A field named twice is `NK1172`, here and in a plain
literal. A `with` that names none is `NK1174`. `NK1173` refuses the operand: an
`enum`, a **view** of a type that does not copy (there is nothing to move out of
one; a type that copies is copied out), a type with no fields, or a value whose
type the compiler did not work out.

**Usage Example**
Another package reaches `User` through its constructor.

```nika
// file: main.nika
use users

fn main() {
    // ERROR: Private Fields
    // Direct struct initialization is forbidden because fields are private.
    // let u = users::User { username: "A", email: "a@b.com", is_active: true }

    // OK: Public Factory Constructor
    // Calls the 'pub fn' defined in 'impl User'.
    // Note: Uses positional arguments as per Function Syntax.
    let u = users::User("Alice", "alice@example.com")
}
```

### 4.3. Why No Classes? (Data vs. Behavior)
In Java, C# or Python a **class** bundles three things: the data a value
holds, the methods that work on it, and a place in a hierarchy it inherits
from. Nikaia has no classes. Each of the three has its own construct:

| A class gives | Nikaia writes |
| :--- | :--- |
| fields | a **struct** (4.1): what a value is |
| methods | an **`impl` block**: what a value does |
| a base class, shared behaviour | a **trait** (4.7): what several types can do, each in its own `impl` |
| a fixed family of subclasses | an **enum** (4.4): one of a fixed set of variants |

```nika
struct Position {
    x: int,
    y: int,
}

struct Player {
    name: String,
    at: Position,          // a part, not a parent
    health: int,
}

impl Player {
    fn hit(mut self, damage: int) {
        self.health = self.health - damage
    }
}
```

**What goes wrong with classes, and what Nikaia does instead:**

* **Inheritance ties a subclass to its parent's insides.** A subclass
  depends on fields and call orders of a class someone else maintains; a
  change there breaks code that never changed (the *fragile base class*).
  Nikaia has no inheritance. A type reuses another by holding it as a field,
  as `Player` holds a `Position`, and calls its methods by name.
* **A hierarchy forces one family tree.** A value that is both a `Reader`
  and a `Closable` has to fit one tree, or the language needs multiple
  inheritance and its diamond. A Nikaia type implements any number of
  traits, each in an `impl` of its own, and no trait knows about another.
* **A virtual call hides which code runs.** `shape.area()` through a base
  reference reaches whatever subclass the value has, including ones written
  later; neither a reader nor the compiler can say which body runs. In
  Nikaia every call knows its body when the program is built. A closed set
  of cases is an enum, and `match` must handle every variant (3.4); adding
  a variant makes each `match` that misses it an error. An open set is a
  type parameter bound by a trait (4.7), and each call is resolved for the
  type it is given. So the prover reads the body or the contract of the
  function a call reaches (Part III 14.2), and no call goes through a table.
* **Objects hold hidden references to each other.** A class graph lets any
  method change state that other objects also see, which is what makes
  aliasing bugs and data races. A Nikaia struct is a plain value with one
  owner (Chapter 6); a value with several owners is written `Shared[T]` or
  `SharedMut[T]`, where the reader sees it. That is what lets the compiler
  decide which data needs protecting when work runs in parallel.

```nika
enum Shape {
    Circle { r: f64 },
    Rect { w: f64, h: f64 },
}

fn area(s: Shape) -> f64 {
    return match s {
        Shape::Circle { r } => 3.14159 * r * r,
        Shape::Rect { w, h } => w * h,
    }
}
```

A trait method has no default body and a trait is not a type (4.7): a list
of values of different types is a list of an enum, and code shared by
several `impl`s is a function they call.

### 4.4. Enums (Algebraic Data Types)
An **enum** is a type whose value is one of several distinct variants.

```nika
enum Message {
    Quit,                        // carries nothing
    Move { x: i32, y: i32 },     // named fields, read by name
    Write(String),               // positional, read by position
}
```

An enum is the type for a value that is **one of a fixed set of things**: two
operators, four directions, the three states a connection can be in. An enum is
read back with `match` (3.4): an arm per variant, and no arm for a case that
cannot happen.

**A type may hold itself.** A syntax tree is an enum whose variants hold more of
it, and a list is a node whose `next` is another node or nothing:

```nika
enum Expr {
    Num(i64),
    Add(Expr, Expr),
}

struct Node {
    value: i64,
    next: Node?,
}
```

The program writes the tree as the tree. A value that held a whole value of its
own type inline would be larger than itself, so the compiler keeps such a field
somewhere else and the program never names where: it is built, read, matched
and assigned as the type it declares (ADR-246). What that costs is one
allocation per such field built. A pattern may look one level *inside* such a
part, `Expr::Add(Expr::Num(0), b)`, and into several parts of the arm at once,
`Expr::Add(Expr::Num(a), Expr::Num(b))`, and in the alternatives of an `|` at
the top of the arm's pattern, `Expr::Add(Expr::Num(0), x) | Expr::Add(x,
Expr::Num(0)) => x`, which is then tried as one arm per alternative (ADR-246
D5). It may not yet look further, `Expr::Mul(Expr::Add(Expr::Num(x), y), z)`,
nor inside such a part from an `|` further down the pattern (3.4); both are
refused with `NK1193` (ADR-246 D4). There a name binds the part, and a `match`
in the arm asks the question.

**An enum with one variant is built by its type's name** (ADR-patterns-v1): the
variant adds nothing the type does not say.

```nika
enum Meters { Value(f64) }
enum Pos { At { x: i32, y: i32 } }
enum Done { Only }

let m = Meters(2.5)            // Meters::Value(2.5)
let p = Pos { x: 1, y: 2 }     // Pos::At { x: 1, y: 2 }
let d = Done                   // Done::Only
```

The long form stays valid. An enum with more than one variant takes the long
form (`NK1252`).

**An enum takes type parameters as a struct does** (4.6,
[ADR-generic-enums-v1](adr/adr-generic-enums-v1.md)): in brackets after its
name. The arguments of the variant that is built say what they are, and a
parameter that variant does not name comes from the type the place declares.

```nika
enum Either[A, B] { First(A), Second(B) }

let e: Either[i64, String] = Either::First(3)
match e {
    Either::First(n) => println(f"a number, {n}"),
    Either::Second(s) => println(f"a text, {s}"),
}
```

A pattern may write the arguments too, after the type's name and one for each
parameter: `Either[i64, String]::First(n)`, `Page[i64] { n, .. }`. The value's
type gives them where they are left out; over `error`, code handed in can make
them part of the question (7.1).

### 4.5. Collections
The standard library provides types for groups of values.

* **List (Vector):** an ordered sequence of elements.
    ```nika
    let numbers = [1, 2, 3, 4]
    ```
    **`[v; n]` is `n` copies of `v`** ([ADR-362](adr/adr-362.md)):
    `[0; 181]` is 181 zeros. `v` is worked out once and must be a value that
    copies (8.3); one that does not, a `String` or a `Vec`, is refused with
    `NK1280`, and `(0..<n).map(fn(_i) { v.clone() }).collect()` writes each
    copy. For a list `n` is any whole number, and a negative one aborts as an
    index out of range does. A list literal whose only element is a range,
    `[0..=181]`, is a list of one range and warned (`NK1281`): the numbers are
    `(0..=181).collect()`; a written type, `Vec[Range[i64]]`, says it is meant.
    A list keeps the order it was given, and that order can be changed:
    `xs.sort()` puts the elements in their natural order, and
    `xs.sort_by_key fn(x) { … }` in the order of what the closure returns. **Both
    are stable**: elements the key does not separate keep the order they had.
    Two passes therefore express a compound order without a comparator:
    ```nika
    names.sort()                                  // by name
    names.sort_by_key fn (name) { -(report[name]?.hits ?? 0) }   // then by hits, descending
    ```
    `xs.is_sorted()` says whether every element is at most the next in their
    natural order, and it holds after `xs.sort()`. `xs.binary_search(x)` looks
    for `x` by halving and **requires `xs.is_sorted()`** (Part III 14.2, a
    property): a call where the order is not shown is refused (`NK1300`), so a
    list whose order cannot be shown is checked once where it arrives
    (`return … if !xs.is_sorted()`) or vouched for with
    `unsafe { assume(xs.is_sorted()) }` (Part III 14.2).
    `xs.is_sorted_by_key(f)` and `xs.binary_search_by_key(k, f)` do the same
    by the key `f` hands back for each element, and the search **requires
    `xs.is_sorted_by_key(f)`** with the same `f`, a named function: no
    closure can be shown to be the one that sorted the list.
    `xs.all fn(x) { … }` says whether every element satisfies the rule and
    `xs.any fn(x) { … }` whether one does; over a range of whole numbers,
    `(lo..<hi).all fn(i) { … }` and `any` do the same for each `i`. In an
    `assert` such a rule is a claim the compiler proves (Part III 14.2,
    [ADR-prover-list-rules-v1](adr/adr-prover-list-rules-v1.md)).
    **A chain runs element by element** ([ADR-chain-loop-v2](adr/adr-chain-loop-v2.md)). A list's
    `map` hands back a list, but where its result goes straight into the next
    step - another `map`, `iter()`, a `for`, `len()` - no list is built between
    them, as none is between the steps of `xs.iter().map(…).filter(…)`. This
    holds where every lambda of the chain touches nothing (Part III 13.5) and
    changes no name outside it; a chain with a lambda that prints, reads or
    takes a lock runs step after step, as written. In a chain that qualifies,
    the order in which the lambdas reach the elements is not fixed. Where more
    than one step would panic, which one stops the task is not fixed either,
    and an overflow may stop the chain after its last element instead of at its
    own; it stops only for a reason a step has on a value the chain computes as
    written, and the message names the line that overflowed.
    A list a `let` names and one full walk reads, and nothing else does, is
    not built either: its elements are computed in that walk, where nothing the
    chain reads changes in between.
    A map has no order, so a program that prints one says which.
* **Tuple:** a fixed number of values of *different* types, with no name for
    the group and no names for the parts. It is written and read by position:
    ```nika
    let pair = ("*", 3)          // (String, i64), the text a view
    let op = pair.0
    ```
    A tuple is the type for values that belong together for one step of a
    computation: the element of a grammar rule that yields an operator and its
    operand, or the two halves of a map entry in `for (name, value) in map`.
    A group whose meaning outlives the step is a struct (4.1) with named
    fields.
* **Map (HashMap):** key-value pairs.
    ```nika
    use std::collections

    let mut scores = collections::HashMap()
    scores["Player1"] = 100
    ```
    Reading a map through the brackets gives a `T?`, because a key is data and
    may be absent: `scores["Player1"] ?? 0`, or `scores[name]?.rank ?? 0`.
    `get` gives the same. A list's `xs[i]` stays a `T`, and a wrong index
    aborts (Part III, Appendix A). A `+=` on a map slot is refused with the
    written-out form (`NK1162`).

    A map made without an annotation takes its key and value types from the
    first write that says them: after `scores.insert("Player1", 100)` it is a
    map from `String` to one number without a type, decided by its uses as a
    list's numbers are (2.4, [ADR-285](adr/adr-285.md) D43). A map nothing
    writes into or types is refused with `NK1153`.

    A set takes its element type the same way, from the first `insert`,
    `contains` or `remove` that says one, and a set nothing types is refused
    with `NK1153`.

    The value reached is a **view** of the map where it does not copy, and
    `m[k] ?? 0` on a map of numbers is the number. Kept where a `T?` of its
    own is wanted - `let k: Kind? = m[1]`, or `x = m[k] ?? return` into a
    name that owns its value - a value that copies is copied out, and one
    that does not is written `m[k]?.clone()`.

    **A map of `T?` values reads one `T?`**, as `?.` does (2.3): a key that
    is absent and a key that holds `null` both answer `null`, and
    `m.contains_key(k)` tells them apart. `m[k] = null` **stores** `null` - the
    key is there afterwards - and `m.remove(k)` removes it
    ([ADR-collections-v4](adr/adr-collections-v4.md)). A map whose keys it
    **owns** — a `HashMap[String, V]`, a `HashMap[i64, V]` — takes a key
    written into it as its own and is lent one it is read with; `m[k] ?? "-"`
    over a map of text is a view of text.

    **A key is hashed from what it holds.** A number, text, a `bool`, a
    `scalar`, and a tuple, list or option of such is a key; a `struct` or an
    `enum` the program declares is one where every field is, hashed from its
    fields as `==` compares them. A float is not, nor a type with an
    `impl Eq` of its own unless it also has an `impl Hash` (`NK1260`).

    A map's hash function follows where its keys came from. Keys derived from
    data a remote peer supplied are hashed with a random per-run key. Keys from
    data the program supplied are hashed with the fast function. Maps that one
    value passes between are hashed the same way, decided for the whole
    package, and a map in a `pub` signature or type is hashed as each use's
    map is. User code does not configure this; Part III, 17.1 names the cases
    where a program decides it. **The iteration order of a map is not guaranteed** and may differ
    between runs.

**A list is written `[1, 2, 3]`.** The elements are expressions, a trailing
comma is allowed, and the type is `Vec[T]` where `T` is what the elements agree
on. Elements that do not agree are refused with `NK1154`. Code that pauses
beside code that does not is code that may pause, whichever stands first, and
so with code that fails ([ADR-135](adr/adr-135.md) D1). Elements written only
in number literals are one number without a type, decided as a `let`'s is
(2.4): by the uses, and where none asks, `i32`, or `i64` where an element does
not fit an `i32`. An item a walk of the list hands a lambda is that number too, and a use of it inside the lambda is a use of the list's number: `xs.iter().filter(fn(v) { byte(v) })` makes `xs` a `Vec[u8]`. `[]` is the empty
list and **takes its element type from the first use that says one**:
`let xs: Vec[i64] = []`, or a `push`. Where nothing ever says the type, `[]` is
refused with `NK1153`, asking for the type, and so are `Vec()` and
`Shared([])`. A `[` at the **start of a line**
begins a literal and never an index of the line above it, so an index is always
written where its subject is. The list *type* is written `Vec[T]`; there is no
second spelling `[User]`.

**A list has no operators**, and neither has a map or a set: `a + b` on two
lists is refused with `NK1191`. One list's elements join another with
`a.extend(b)`, which grows `a` in place ([ADR-253](adr/adr-253.md)).

A `[]` whose only uses cannot give it an element type (`xs.len()` and nothing
else) is not refused by the compiler, and the backend reports it
([Part III C.4](30-nikaia-tooling.md)).

**A fixed-size array is `Array[T, N]`**, in the bracket generic every other
parameterised type is written in; `N` is a number rather than a type, and it is
the one place a type argument is one. It is `N` elements **inline**: in a
struct it is part of the struct, as an argument it is passed as a value, and
nothing is allocated. It is indexed as a list is, an index out of range aborts
(Appendix A), and `len()` is the `N` it was declared with, known while the
program is built.

```nika
struct Vector3 { parts: Array[f64, 3] }

let origin: Array[f64, 3] = [0.0, 0.0, 0.0]
```

The literal is the list literal: **it takes the array type where the use asks
for one**, and a literal with no use to constrain it is a `Vec`. A use is an
annotated `let`, an argument, a declared result or a struct literal's field,
and the answer descends with the literal, so `Vec[Array[f64, 2]]` and
`Array[Array[i64, 2], 2]` take their shape too. The length is part of the type,
so `Array[f64, 3]` and `Array[f64, 4]` are different types and a literal whose
length does not match `N` is refused with `NK1157` naming both numbers.
`[v; n]` (4.5) is such a literal too: `let buf: Array[u8, 4096] = [0; 4096]`,
where `n` is a number the build knows and equal to `N`.

**An array is walked as a list is** ([ADR-collections-v4](adr/adr-collections-v4.md)):
`for x in a` lends it (3.3), and `a.iter()`, on an array and on a run of one,
is the sequence a list's `iter()` is, so `a.iter().zip(b.iter())`, `map`,
`filter` and `enumerate` follow. Nothing is copied.

### 4.6. Generics (Type Parameters)
A **generic** declaration is written once for several types. A type parameter is
declared inside square brackets `[...]`.

```nika
struct Box[T] {
    item: T,
}

impl Box[T] {
    fn get(keep self) -> T {
        return self.item
    }
}

fn hand[T](x: T) -> T {
    return x
}
```

A type parameter is written, never inferred. **Inside the body it is a type**:
`x` is a `T`, and a `T` is not an `i64`, because the caller picks what `T` is.
**At the call it is filled in from the arguments**: `hand(n)` where `n` is an
`i64` hands back an `i64`, and `Box { item: n }` is a `Box[i64]`. A result
that is a parameter no argument names, `fn make[C: Made]() -> C`, is of the
type its place declares: `let a: A = make()`, and so is a method's, `let a: A =
s.pick()`. The type is held to the parameter's bound, in a part of a result too:
the `C` of `-> Vec[C]`. Where the place declares none, the call is `NK1245`. A parameter
list may hold the type itself, `fn schema[T](T)`; the call then writes a type
there, `schema(User)`, and the function needs no value of it (Part II 10.3).
An `impl` bounds a parameter in the slot that declares it, `impl Table[K: Hash, V]`, and its methods reach what the bound declares ([ADR-295](adr/adr-295.md) D20). A call may also name a function's type arguments in brackets, `parse[Config](text)`;
the types fill the type parameters in order. The call is warned with `NK1233`
([ADR-type-kinds-v1](adr/adr-type-kinds-v1.md) D9) where a value argument's type could have said
the type, and not where the brackets are the only place that says it,
`json::read[Contact](bytes)` ([ADR-grammar-typed-read-v2](adr/adr-grammar-typed-read-v2.md) D11).

**A type may take values as well as types in its brackets** ([ADR-333](adr/adr-333.md)), as
`Array[f64, 3]` takes its length. A value parameter is marked `comptime` and written with its
type; those after a `;` are named at the use and have a default, as a function's options do (5.1):

```nika
pub struct Decimal[comptime precision: i64, comptime scale: i64; comptime rounding: Rounding = Rounding::HalfEven] { … }

let price: Decimal[10, 2] = …
```

An argument is a build-time value (Part II 10.2), refused with the codes a `comptime` is refused
with where it is not one. Two uses name the same type when their arguments are equal. Inside the
declaration a value parameter is a constant: `precision` is an `i64` known while the program is
built.

**A function's parameter may be `comptime` as well.** The call writes its argument as any other,
and the argument must be a build-time value; inside, the parameter is a constant, and the function
is emitted once per value:

```nika
pub fn get[F: Fn](self, comptime path: String, handler: F) -> Server { … }

server.get("/orders/{id}") fn(id: i64) { … }       // "/orders/{id}" is read while building
```

A caller that passes its own parameter on declares it `comptime` too.

**A parameter marked `comptime?` may be a build-time value** ([ADR-specialization-1](adr/adr-specialization-1.md)):
a call whose argument is one calls a copy of the function made for that value,
two calls with equal values share it, and any other call calls the function as
written. `self` may be marked. A call to another package's function gets its
copy as well, made in the calling package. A value is a build-time value by rule: a
`comptime` binding, a literal, a `comptime` or `comptime?` parameter inside its
copy, a field, element or part of one, a call the build may run over them
(Part II 10.2); a `let` is not one. Inside the function, the parameter may not
stand where only a build-time value is allowed (`NK1305`), since the function
as written receives run-time values. **A result type may be computed** from
the function's `comptime` parameters by a call the build may run:
`fn compile(comptime pattern: String) -> Regex[engine_for(pattern)]`.

**A `comptime` parameter in a function's brackets is read off its arguments' types**, as `T` is:

```nika
fn reversed[comptime N: i64](xs: Array[i64, N]) -> Array[i64, N] { … }
fn dot[comptime N: i64](a: Array[f64, N], b: Array[f64, N]) -> f64 { … }

dot([1.0, 2.0], [3.0, 4.0])          // N is 2
dot([1.0, 2.0], [3.0, 4.0, 5.0])     // refused: N cannot be 2 and 3
```

The call writes nothing for it; inside it is a constant, and a result type may name it.
`Array[T]` as a `keep` parameter (2.2) is such a length that nobody names.

A `T` on its own has no members:

```nika
fn shout[T](x: T) -> String {
    return x.to_uppercase()   // error[NK1126]: `T` stands for a type the caller
}                             // picks, and nothing says it has a method
                              // `to_uppercase`
```

A bound, `[T: Summarize]`, is 4.7's subject.

### 4.7. Traits (Defining Behavior)
A **trait** declares a set of methods that different types can share.

```nika
trait Summarize {
    fn summary(self) -> String
}

impl Summarize for User {
    fn summary(self) -> String {
        return f"User: {self.username}"
    }
}
```

A trait's methods are **signatures** without a body. The declaration says what
a type must have, and the `impl` says what it does.

**A type's own methods are its declarer's.** An `impl` without a trait works
only on a `struct` or an `enum` the program declares. One on a built-in type,
a `std` type or any type written with a module in front is refused with
`NK1209`. To give such a type a method, declare a trait and implement it for
the type:

```nika
use std::time

trait Doubled { fn doubled(self) -> time::Duration }

impl Doubled for time::Duration {           // not `impl time::Duration`
    fn doubled(self) -> time::Duration { return self * 2 }
}
```

A type parameter may be **bound** by a trait. The bound is what gives a generic
body something it may do (4.6):

```nika
trait Summarize {
    fn summary(self) -> String
}

fn shout[T: Summarize](x: T) -> String {
    return x.summary()     // `Summarize` says there is one
}
```

The bound answers the whole call: how many arguments `summary` takes, what
they have to be, what it hands back, and whether it can fail or pause all come
from the declaration. A function the trait declares without `self` is called on
the parameter, `T::empty()`, and its `Self` is the `T`. Several bounds are written `[T: Named + Aged]`. A bound
may take a path, `[H: http::Handler]`, and the ledger records a trait and each
`impl` where they were written. Whether a type implements a trait is the union
over every ledger the program reads plus its own. A call that passes a type with no `impl` of the bound's trait is refused at the call, with `NK1164`.

**A trait may take type parameters** ([ADR-generic-traits-v1](adr/adr-generic-traits-v1.md)), in
brackets as a `struct` does; inside its signatures a parameter is a type:

```nika
trait Store[T] {
    fn put(mut self, keep item: T) sync
    fn count(self) -> i64 sync
}

struct Shelf[T] { items: Vec[T] }

impl Store[T] for Shelf[T] {
    fn put(mut self, keep item: T) sync { self.items.push(item) }
    fn count(self) -> i64 sync { return self.items.len() }
}

fn fill[S: Store[String]](mut s: S) {
    s.put("a")                  // takes a `String`
}

fn size[S: Store[T], T](s: S) -> i64 {
    return s.count()            // `T` is read off the `impl`
}
```

Such a trait is always named with its arguments, in a bound and in an `impl`'s head; one named
without them, with too few or too many, or a trait without parameters named with brackets, is
refused with `NK1399`. An argument is a type, or a type parameter declared in the same brackets
of the function, or in the slots of the `impl`'s target; any other name is `NK1135`, so an `impl`
whose target is a bare parameter, `impl Store[T] for T`, is refused. **A type implements a trait
once**, whatever the arguments: a second `impl Store[i64] for Shelf[i64]` beside the one above is
refused with `NK1398`. A parameter of the trait may carry a bound, `trait Indexed[K: Hash]`, which
every argument written for it has to meet. Through a bound the body sees the trait's methods with
its parameters replaced by the bound's arguments. At a call, a type parameter named only in a
bound's arguments, `T` in `size` above, is read off the one `impl` of the trait for the type the
call passes. A call whose type has no `impl` of the trait, or one with other arguments than the
bound's, is refused with `NK1164`. A generic trait lowers to Rust's generic trait.

**A trait method reads like any signature.** Without `sync` it may pause;
without `throws` it cannot fail. An implementation is checked against the
declaration: a body that pauses under a `sync` declaration is refused, and a
body that does less than the declaration allows is accepted. A trait can
therefore describe I/O, `fn load(self) -> String throws`, and a call
through its bound pauses where the declaration says it may.

An `impl` owes its trait the declared methods and no others: a method the trait
does not declare, or one it declares that the `impl` leaves out, is refused
with `NK1130`. A method whose implementation **pauses** where the declaration
says `sync` is refused with `NK1129`. A trait method has no **default body**,
and a trait is not a type: there is no `dyn` and no `fn f(x: Summarize)`.

**A trait may require other traits.** They stand after a colon, several joined
with `+`:

```nika
trait Named {
    fn name(self) -> String sync
}

trait Greeter: Named {
    fn greeting(self) -> String sync
}

struct Host { id: i64 }

impl Named for Host {
    fn name(self) -> String sync { return f"host {self.id}" }
}

impl Greeter for Host {
    fn greeting(self) -> String sync { return "welcome" }
}

fn welcome[G: Greeter](g: G) -> String sync {
    return f"{g.greeting()}, says {g.name()}"
}
```

What a type parameter's bound may name may stand there, with its arguments
(`trait Cache[K]: Store[K]`), except `Struct`, `Enum` and `Fn`. A bound on the
trait gives the body everything the required traits give, through any number of
steps, and meets a bound of each of them. A type implements each trait in an
`impl` of its own. An `impl` for a type that lacks a required trait is refused
with `NK1435`, which lists every missing trait with the way to it and the
methods to write; where the `impl` has type parameters, the required trait has
to hold for every type the `impl` holds for. A trait that requires itself,
directly or through others, and one that requires `Struct`, `Enum` or `Fn`, is
refused with `NK1436`. A method name stands once in a trait and everything it
requires: a second declaration of it is refused with `NK1437`. A trait reached
on two ways is one trait.

**`Eq` and `Ord` are traits of the language**, in scope everywhere (a program that declares a trait or an enum of the same name keeps its own): `Eq` has `eq(self, other: Self) -> bool sync`, `Ord` has `compare(self, other: Self) -> Ordering sync`, and `Ordering` is the enum `Less | Equal | Greater`, with Rust's methods: `x.then(y)` is `y` only where `x` is `Equal`, `x.then_with(f)` runs `f` only there, `x.reverse()` swaps `Less` and `Greater`, and `is_eq`, `is_ne`, `is_lt`, `is_gt`, `is_le` and `is_ge` test it ([ADR-traits-order-v1](adr/adr-traits-order-v1.md) D7-D9); they are the standard library's `Eq`, `Ord` and `std::cmp::Ordering` in the Rust a program lowers to, so a type with an `impl Ord` is an `Ord` type to Rust code. A bound `[T: Eq]` gives the body `==` and `!=` on two `T`; `[T: Ord]` gives `<`, `<=`, `>`, `>=`, `compare`, and also `==` and `!=`, because an ordered type is an `Eq` one. An operator on a type parameter that no bound allows is refused with `NK1248`. A bound is answered by an `impl`, and where there is none by the language: the numbers except the floats, `bool`, `scalar`, `String` and `Bytes` are `Eq` and `Ord`, a float is neither, and a container is when what it holds is, and so is a view of a run: two views of `u8` runs are equal where their bytes are. A `struct` or an `enum` the program declares is `Eq` where its parts are, and `Ord` only where the program writes `impl Ord` for it. `impl Eq` and `impl Ord` are written for a type the program declares, and `impl Ord` only for a type that is `Eq`; any other is `NK1249`. An `impl Eq` replaces the equality the type would have had, and a body of either that can pause is `NK1129`. The laws are the program's: equality is reflexive, symmetric and transitive, the order is total, and `compare` is `Equal` exactly where `eq` is `true`. The compiler does not check them. **`Hash` is a trait of the language too**: `hash(self, mut into: Hasher) sync`, where the body hands the parts that make a value what it is to `into.add(x)`, each of a type that hashes; it is Rust's `Hash`. `impl Hash` is written for a type the program declares and that is `Eq`, any other is `NK1249`; it replaces the hash the type would have had, and a type with an `impl Eq` is a hash map's key only through one. Its law is the program's as well: two values `eq` calls equal feed `add` the same values. **`Hash` is a standard bound** beside `Eq` and `Ord` ([ADR-010](adr/adr-010.md) D13): `[T: Hash]` gives the body `==` and `!=`, as `[T: Eq]` does, and lowers to Rust's `Hash + Eq`; until a program's own type can hash, the language answers it for the types it hashes itself (the numbers except the floats, `bool`, `scalar`, `String`, `Bytes`, and a tuple, list or option of those). A type parameter in a hashed position (a hash map's key, a set's element, or an argument to a parameter bounded by `Hash`) needs `[T: Hash]`, and `[T: Eq]` alone is `NK1248`, whose help writes `[T: Hash]`. **`Clone` is a trait of the language too**: `clone(self) -> Self sync`, Rust's `Clone`. A bound `[T: Clone]` gives the body `.clone()` on a `T`. The language answers it, and an `impl Clone` is not written: a clone is always the copy of the parts. The numbers, `bool`, `scalar`, `String`, `Bytes` and a view copy; a container, a tuple and an option copy where what they hold does, and a `struct` or an `enum` the program declares where its parts do. A task's handle and a lock do not copy, and a call that passes one where `[T: Clone]` is wanted is `NK1164`.

**`Iterator` is a trait of the language too**: `next(mut self) -> T?`, where each call hands the next element and `null` says the sequence is over; `T` is read off the return type ([ADR-iterator-v2](adr/adr-iterator-v2.md) D1). A type with an `impl Iterator` is walked by `for`, by the chains (`map`, `filter`, `take`, …) and by the consumers (`collect`, `count`, `sum`, …) like a sequence `std` produces, as one loop; whether its walk is `sync`, pauses or throws is read off the body of `next`, and a `next` that throws makes the `for` a place that throws (D2). `impl Iterator` is written for a `struct` or an `enum` the program declares, any other is `NK1249`; a missing `next`, or one of another shape, is `NK1130`. What else holds for the sequence the `impl` says with words after the type, which the compiler checks and then relies on (D3): `impl Iterator for Lines replays ends sized { … }`. Without **`replays`** a walk uses the value up and a second walk is `NK2702`; with it each walk walks a copy, so the type has to be `Clone`, otherwise `NK1249` (D4). **`ends`** says the sequence has a back end: the `impl` then also writes `next_back(mut self) -> T?`, `rev()` is allowed, and `rev()` on a type without `ends` is `NK2703`; `next_back` without `ends`, or `ends` without it, is `NK1130` (D5). **`sized`** says the length is known before the walk: the `impl` writes `len(self) -> i64`, which may neither pause nor throw, and the word is three claims the prover checks like asserts: `len` is never negative, a `next` (or `next_back`) that hands an element leaves `len` one less, and `next` hands `null` exactly where `len` was `0`. A claim it cannot prove is `NK1300`, as an assert is (ADR-contracts-v1 D29), and the help names the `assert` on the type (ADR-contracts-v1) that would carry it; a proved `len` is what the prover knows about the turns of a `for`, the length of a collected list and `count()` (D6). After an error, `next` is asked again only where the `impl` names that error in **`resumes(…)`**: `impl Iterator for Lines resumes(io::IoError::NotText) { … }` lists variants of the error enum `next` throws, or a whole error type, and says the sequence is past the element that failed; the prover proves it, with `sized` as a resumable throw leaves `len` one less, without it as `next` changes a field of `self` before it throws (`NK1300` where it cannot). A name `next` cannot throw is `NK1130`. Only a `catch` at a loop's end reads the word (6.3); a chain and a consumer stop at the first error of any kind (D9). The standard library writes its own sequences the same way (D7), and each lowers to Rust's `Iterator`, with `DoubleEndedIterator` for `ends` and `ExactSizeIterator` for `sized` (D8).

---

## Chapter 5: Functions & Argument Architecture

### 5.1. The "Subject ; Config" Protocol
A function signature separates the data a function operates on (its subject)
from its configuration options with a **semicolon separator (`;`)**.

**Zone 1: Subject (Positional)**
Parameters *before* the semicolon are the data the function operates on.
* **Syntactic rule:** arguments here are positional.

**Zone 2: Configuration (Named Only)**
Parameters *after* the semicolon are options, flags, or modifiers.
* **Syntactic rule:** arguments here are named. A positional argument in this
  zone is refused.

```nika
// Definition
fn request(url: String; timeout: time::Duration = 30.seconds(), method: String = "GET") { ... }

// Valid calls
request("https://api.com")                                        // both options defaulted
request("https://api.com"; timeout: 60.seconds())                 // one of them named
request("https://api.com"; method: "POST", timeout: 5.seconds())  // in any order

// Invalid calls
// request("https://api.com", 60.seconds())      // a positional argument in the named zone
// request("https://api.com"; timout: 5.seconds())  // error[NK1109]: no option `timout`
```

**The `;` stands between the two zones, and where one zone is empty it is not
written.** A function whose parameters are all options is declared
`fn execute(target_age: i64 = 0)` and called `execute(target_age: 30)`.
`execute(; target_age: 30)` is refused. A mixed call keeps its `;`, and the `;`
is required there. A **method** call takes the same form. A driver's deferred
parameters (Part II 10.5) write no `;` either, because a receiver stands
outside the parentheses.

**A call's `(` is on the line of what it calls** ([ADR-317](adr/adr-317.md)),
as an index's `[` is: a `(` at the **start of a line** begins what is written
there - a tuple, a parenthesised expression - and never the arguments of the
line above it.

**Every configuration parameter has a default.** A caller may leave an option
out, and the call then takes the default. A parameter that has to be passed
belongs before the `;`. An option without a default is a parse error that says
so.

**A default is a build-time value** ([ADR-option-default-v1](adr/adr-option-default-v1.md)): a literal,
or anything a `comptime` may hold (Part II 10.2), such as
`timeout: time::Duration = 30.seconds()`. It is evaluated once, while the
package that declares the function is built, and every call that leaves the
option out receives that value, in the form a `comptime` crosses in. One default
is the call's own: `at: meta::Place = meta::here()` is the place of the call that
leaves `at` out (Part II 10.3). A default
that cannot be evaluated or cannot cross is refused with the codes a `comptime`
is.

**Order is the declaration's**, not the call's: `method` written first above is
still passed second. The ledger records an option's name, type *and* default,
the default as its value (Part III, 13.5).

**A call may spread its arguments** ([ADR-call-spread-v1](adr/adr-call-spread-v1.md)).
`..t` before the `;` passes the values of the tuple `t`, in order, as that many
subjects at that place: `f(a, ..t)` with `t: (String, Vec[String])` is
`f(a, t.0, t.1)`. `..s` after the `;` passes each field of the struct `s` as
the option of the same name; an option the struct has no field for takes its
default. An option written by name in the same call wins over the spread's
field of that name, wherever it stands:

```nika
struct Opts { timeout: time::Duration, method: String }
let o = Opts { timeout: 5.seconds(), method: "POST" }
request("https://api.com"; ..o)                  // timeout: o.timeout, method: o.method
request("https://api.com"; ..o, method: "PUT")   // the written name wins
```

The call is checked as the call written out, with that call's codes: a tuple
of the wrong length `NK1101`, a wrong type `NK1102`, a field naming no option
`NK1109`. A zone holds at most one spread; a second one, or a spread of a value
that is not a tuple (before the `;`) or a struct (after it), is refused with
`NK1355`. The spread value is evaluated once, before the call.

**Optional Parentheses**
A function declared without parameters may omit the parentheses, matching the
block lambda style.

```nika
fn init { 
    // No args, no parentheses required
}
```

### 5.2. There Is One Lambda Form
A lambda is written `fn { … }`, and 5.3 describes it. There is no second,
shorter form for single-line bodies.

Naming the arguments, `fn(user) { … }` (5.3), is the same form spelled out: the
body is a block either way, and both spellings stand in all the same places.

**The arguments are the ones the lambda names.** A lambda that names none takes
none, so `fn { … }` is a lambda of no arguments. A body that uses `a`, `b` or
`c` without declaring it is refused with `NK1117`.

`fn: expression` is refused with a message that names the block form.

### 5.3. Lambdas (`fn { ... }`)
A block lambda holds any number of statements. Its arguments are the ones it
names.

* **Syntax:** `fn(name) { ... }`, and `fn(first, second) { ... }` for more than one;
  a parameter in brackets takes the one tuple it is handed apart,
  `fn((name, v)) { ... }` (2.1, *Taking a tuple apart*). Two names are two
  arguments, never the parts of one tuple (`NK1101`)
* **Arguments:** as many as the list says; the list is the only thing that says so
* **Their types:** written, `fn(x: i64) { … }`, or taken from the first place of a
  known function type the lambda is handed to, written in place or bound by `let`:
  a parameter, or a field of a struct literal (`let g = fn(x) { 5 }` then
  `H { f: g }` with `f: fn(i64) -> i64`). These are uses as 2.4 lists them;
  where none says a type, `NK1245` names the argument ([ADR-lambdas-v2](adr/adr-lambdas-v2.md) D5).
  An `if` or a `match` between lambdas bound by `let` takes its type the same way,
  from the function's result, a `let` that writes its type and an assignment too
* **A lambda that names none takes none**, so `fn { ... }` is the zero-argument
  form, which is what `.or_insert_with fn { Stats(0) }` takes

```nika
let complex = users.map fn(user) {
    let bonus = calculate_bonus(user)
    // Implicit return of the last line
    user.score + bonus
}

let ids = users.map fn(user) { user.id }
```

**There are no automatic argument names.** A local inside a lambda may be
called anything. A body that uses `a`, `b` or `c` without declaring it names
something nothing declares:

```text
error[NK1117]: `a` isn't declared anywhere.
```

**Trailing Syntax**
A lambda that is the last argument may stand *outside* the parentheses. Where
there are no other arguments, the parentheses are omitted with it:

```nika
let ids = users.map fn(user) { user.id }
let sum = numbers.reduce(0) fn(acc, n) { acc + n }
```

A block ends at its `}`, so a chain continues after it and means what it reads as:

```nika
Routes()
    .get("/x") fn { first() }
    .get("/y") fn { second() }
```

```nika
// The count comes from the list, so a local may be called anything
users.map fn(user) {
    if user.is_guest() {
        return "Guest"
    }
    return user.name
}
```

A trailing lambda may follow a method call with or without other arguments, a
plain call, or a path: `users.map fn(user) { … }`,
`numbers.reduce(0) fn(acc, n) { … }`, `access_all(a, b) fn(x, y) { … }`
(Part II, 12.3), and the chain above.

**A lambda directly after `async` is run, not bound.** `let x = async fn { … }`,
`async fn { … }` and the handle forms `async(handle) fn { … }`,
`async(deferred) fn { … }` and `async(detached) fn { … }` run the lambda's body
as a task (8.1.2); `return` in it ends the task with its value. A task whose
value is a function is written `let f = async fn { fn { … } }`.

**A lambda carries no effect marker.** A parameter list is followed by the body
and by nothing else; `fn(info) sync { … }` is not one construct (7.2).

### 5.4. Contextual Capture (The Lifecycle Rule)
Whether a lambda borrows or moves the variables it uses is inferred from the
context the lambda is used in. The rule is the same at every number of
threads.

#### A. Immediate Context (`@immediate`)
A function that runs the callback to completion before it returns is an
**immediate context**.
* **Behavior:** implicit borrow (a view).
* **Examples:** `map`, `filter`, `for_each`, `sort_by`.

```nika
let prefix = "User: "
let names = ["Alice", "Bob"]

// 'map' is @immediate. It executes completely within this stack frame.
// 'prefix' is implicitly borrowed.
let formatted = names.map fn (name) { prefix + name }

// 'prefix' is still valid here because it was only borrowed.
println(prefix)
```

#### B. Detached Context (`@detached`)
A function that stores the callback, runs it later, or hands it to another
thread or task is a **detached context**.
* **Behavior:** implicit move (ownership transfer) for ordinary data. A handle
  on a shared value is **duplicated** rather than moved, so the name outside
  stays usable (6.2).
* **Examples:** `async(detached)`, `defer`, `set_timeout`, `channel.on_receive`.

```nika
let prefix = "Log: "

// 'async(detached)' is @detached. The lambda might outlive the current function.
// 'prefix' is implicitly moved into the background task to ensure safety.
async(detached) fn { println(prefix + "System started") }

// Compiler Error: 'prefix' has been moved!
// println(prefix)
```

#### C. Where the Distinction Lives

The context belongs to the **function that takes the lambda**, not to the call.
`map` is immediate for every caller and `async(detached)` is detached wherever it is written,
so the capture is decided where the lambda is written.

**A function in user code declares a code parameter with a function type.** The
type is spelled the way a signature is, `handler: fn(Request) -> Response`,
with `sync` or `throws` after the result where a declaration puts them. A
parameter the code changes carries `mut`, and one it keeps `keep`, as in a
signature: `f: fn(mut S)`
lends the argument at each call as a `mut` parameter of a named function is
lent, and both `fn bump(mut s: S)` and the lambda `fn(mut s) { … }` fit it. Without
`sync` the code may pause; without `throws` it cannot fail. A lambda that does
less fits a type that allows more. A pausing lambda handed to a `fn() sync` is
refused.

The context of such a parameter is **inferred**, not written. A parameter the
body only calls is immediate and borrows. Where the body calls it one call at
a time, the lambda may change what it captures, with nothing written for it; a
body that calls it from tasks that run at once refuses such a lambda with
`NK2104`, naming the binding ([ADR-views-v5](adr/adr-views-v5.md) D17). A parameter the body keeps (stores,
hands back, gives to a task) says `keep`, as every kept parameter does (6.5),
and is detached and moves; there is no `@detached` to write. An `if` or a
`match` that chooses between lambdas where a parameter only calls its code is
lent as one lambda is, `go(if up { fn(x) { x + n } } else { fn(x) { x } })`: it
borrows what they capture and may change it, and what decides is evaluated once,
where it is written. For an immediate
parameter the lambda's `touches` count for the callee, while
whether the call may pause, and the shape it is lowered to, follow the
parameter's type. `std`'s own lambda-taking entries, such as `map`, are written
by hand and follow the lambda in everything. For a kept parameter the
callee's promises about pausing follow the type, so a `listen` that calls a stored
`fn(Request) -> Response` may pause. The capture at an `async(detached)` is reported with
`NK2101` (8.3).

**A function type stands wherever a type does**: a struct field, a result, a
`let`, an element of a list. A function value in any of them is **kept**: the
lambda moves what it captures, and a copy of the value shares the one closure.
So a kept lambda that changes a binding it captures from the function around
it (an assignment, `+=`, a `mut` method) is refused with `NK2101`, naming the
binding: the change would reach only the lambda's own copy, never the binding
the reader sees (#2047). A kept lambda that only reads what it captures, or
changes its own locals, is unchanged, and so is a lambda run in place, which
changes the binding itself ([ADR-views-v5](adr/adr-views-v5.md) D17). A field that holds one is called like a method, `button.on_click(4)`, where the
struct has no method of that name. Any other expression of a function type is
called where it stands, its `(` on its line, `adder(3)(1)` or `fs[0](2)`
([ADR-callable-v1](adr/adr-callable-v1.md)). A named function stands where a function
value is wanted, and its options take their defaults: a function type has no
options, so who wants another value writes the lambda, `fn(n) { kept(n; by: 5) }`
([ADR-option-default-v1](adr/adr-option-default-v1.md) D9). A kept value handed to a parameter that only runs it is lent.
Two values of a type that holds a function are not compared (`NK1188`).

```nika
struct Button { label: String, on_click: fn(i64) -> i64 sync }

fn adder(n: i64) -> fn(i64) -> i64 sync {
    return fn(x) { x + n }
}

fn main() throws {
    let b = Button { label: "ok", on_click: fn(x) { x * 2 } }
    let add = adder(3)
    println(f"{b.on_click(4)} {add(1)}")
}
```

#### D. A Lambda That Runs at Most Once

**A lambda handed to a parameter that runs it at most once may give away what
it captures** ([ADR-lambdas-v2](adr/adr-lambdas-v2.md)). Inside any other lambda,
handing a captured value to something that keeps it is refused (`NK2105`,
6.5), because a second run would find it gone. A lambda that runs at most once
has no second run: it may put a captured value into a field, a container or a
kept argument, and after the call the value is gone, as a kept argument is,
whether or not the lambda ran.

```nika
let t: Vec[i64] = [1]
m.entry("k").or_insert_with fn { H { a: "x", t: t } }   // `t` moves into the new `H`
// println(t.len())   // NK2105: `t` was handed over in the lambda above
```

In `std` these parameters are `Entry::or_insert_with`'s and
`Entry::and_modify`'s lambda and the block of
`Locked::access` and `SharedMut::access`; the contract says so with `once`
(Part III). `update` is not one: its block may run again (Part II 12.2). For a
code parameter of user code the answer is **inferred**, as the context is (C):
it is *once* when the body calls it at most once on every path and hands it on
only to a parameter that is once. A call in a loop, a second call, or keeping
it makes it *many*. For a function with a body nothing is written in the source. Where `NK2105` refuses a
hand-over inside a lambda, it names the parameter that may run it again, or
the second call in the callee that made it *many*.

**A trait method without a body writes `once`** before such a parameter, as it
writes `keep` before one it keeps (6.5), because there is no body to infer it
from ([ADR-lambdas-v2](adr/adr-lambdas-v2.md) D6):

```nika
trait Scoped {
    fn with_it[R](mut self, once body: fn(mut n: i64) -> R sync) -> R sync
}
```

A call through a bound reads the word, and every impl is held to it: one whose
body makes the parameter *many* is refused with `NK2738`. `once` before a
parameter of a function with a body is refused with `NK2739`, and so is `once`
beside `keep` or before a parameter that takes no function.
Everywhere else `once` is an ordinary name.

### 5.5. `main`'s Parameters Are the Command Line

A program starts at `main`. `main` may take parameters; they are the words the
program is started with ([ADR-cli-v1](adr/adr-cli-v1.md)).

```nika
/// Multiplies a positive number.
fn main(a: int; times: int = 4, verbose: bool = false) throws {
    assert(a > 0)
    let b = times * a
    if verbose {
        println(f"{times} * {a} = {b}")
    } else {
        println(f"{b}")
    }
}
```

`prog 5`, `prog 5 --times 3`, `prog --verbose --times=3 5`.

* **Subject parameters are positional**, in order, each required unless its
  type is `T?`: such a subject may be left out at the end and is then `null`.
  **Options
  are named**: `--name value` or `--name=value`, the default where one is left
  out, an `_` in the name written `-` (`max_depth` is `--max-depth`). An option
  of type `bool` is a bare `--name`, which sets it to `true`; `--name=false`
  sets it to `false`. Named words may stand anywhere among positional ones;
  `--` ends them, and every word after it is positional. A word that is `-`
  followed by a digit is a value, never a name.
* **A parameter of `main`** is `int`, a fixed-width integer, `f64`, `bool`,
  `String`, or one of these behind `?`; the last subject parameter may be a
  `Vec[T]` of one of them, which takes every positional word left, none
  included. A number is read in the shape `std` reads one from text (Part III
  17.1) and must fit its type. A subject of type `T?` stands after every
  required subject and before a last `Vec[T]`. Another type, a required subject after a `T?` one, and a parameter of `main` on
  a target with no command line (`wasm32-unknown`) are refused (`NK1273`); so
  is an option named `help` (`NK1274`).
* **A parameter of `main` that nothing reads is a warning** (`NK1430`), since
  the program accepts a word and does nothing with it: read it, remove it, or
  ignore it with `let _ = stats` in the body, which leaves `--stats` and
  `--help` as they are (2.1). A parameter whose name starts with `_` is refused
  (`NK1431`): the name is what the program's user sees, and `_stats` would be
  `---stats`.
* **`main`'s preconditions are derived as every function's are** (Part III
  14.2): a claim carried back to `main`'s entry that reads only its parameters,
  subjects or options, at least one of them; one that reads none the prover
  decides.
  They are checked after the words are read and before the body runs, and in
  the body each is a fact.
* **A wrong word ends the program with exit status 2**: a word missing, left
  over, not of its type, or a precondition that does not hold. One line on
  standard error names the parameter, the claim as written and the value
  given, followed by the short usage. Nothing of the body has run.
* **`--help` and `-h`** print the program's name, the `///` lines above
  `main`, and each parameter with its type, default and preconditions, and end
  the program with status 0.
* **A call to `main` inside the program is an ordinary call**, and
  `cli::args()` still returns every word the program was started with.
* **`main` hands back nothing, or is `-> never`** ([ADR-never-v1](adr/adr-never-v1.md)
  D11): a `main` that never comes back, a server's loop or one that ends
  through `process::exit`, may say so, and is checked as every `never`
  function is. Any other result is refused (`NK1393`); the exit status is set
  by a fatal error or `process::exit` (Part III A.2).
* **An option whose type is a struct is flattened**: each field is a named
  argument of its own, by the field's name and with the field's default
  (`global: Global` with a field `verbose: bool = false` is `--verbose`). The
  option's default is the struct with every field at its default; another
  default, or a field of a type a word cannot be, is refused (`NK1273`).

**A program with several commands** takes one subject `Command[f, g, …]`, a
type of the prelude naming functions of the program
([ADR-cli-v1](adr/adr-cli-v1.md) D9-D12):

```nika
/// Options every command takes.
struct Global {
	/// Prints each step.
	verbose: bool = false,
}

fn main(command: Command[run, focus_next]; global: Global = Global {}) throws {
	command.run(..command.args; ..command.options, global: global)
}

/// Builds the next issue of the lane.
fn run(; global: Global = Global {}) throws { … }

/// Moves FILE's focus to the next area.
fn focus_next(file: String, skipped: Vec[String]; global: Global = Global {}) throws { … }
```

`prog --verbose focus-next areas.md parser`.

* **The first positional word picks the function** whose name, with `_`
  written `-`, it is; the words after it are read into that function's
  parameters as `main`'s are. A first word that names no function is a wrong
  word. The value has the fields `run` (the function picked), `args` (a tuple
  of its subjects) and `options` (a struct of its options), and
  `command.run(..command.args; ..command.options)` calls it with the words
  given (5.1, spread). `Command` elsewhere than as `main`'s one subject is
  refused (`NK1273`).
* **`args` and `options` fit only the `run` of the same value**: they are
  spread only into a call of `run` of the same, unchanged `command`
  parameter. A copy of them, a spread into a named function and a
  `mut command` are refused (`NK1358`).
* **A name `main` declares is `main`'s**: `--verbose` is read into `main`'s
  `global`. A function the `Command` names may declare the same option, for a
  test or another caller; it receives `main`'s value only through the call in
  `main`'s body, which must name it. A `command.run` call that leaves out an
  option `main` and the picked function share is refused (`NK1356`). Two
  parameters that flatten to the same name inside `main`, inside one
  function, or in `main` and a function with another type, are refused
  (`NK1357`).
* **The help lists the commands**: `prog --help` prints
  `prog [OPTIONS] COMMAND …`, `main`'s options and each command by its
  command-line name with the first `///` line above it; `prog COMMAND --help`
  prints that function's help followed by `main`'s options.

---

### 5.6. Inlining and Branch Weights

**`@inline` asks that a function's body be copied to where it is called**
([ADR-370](adr/adr-370.md)). It stands before a function or a method:
`@inline` is a hint, and lets another package inline a `pub fn`;
`@inline(always)` asks it of every call, and `@inline(never)` of none, for a
cold path; it stands once, and not before a trait's method, which has no body. None of them changes what a program means. A function that calls
itself is never inlined into itself. Where the compiler sees a hot call the
backend would leave out of line - what a `fold`'s or `par_fold`'s step calls
(Part II 10.7) - it adds the hint itself; a written `@inline(never)` wins.
So it does before a small `pub fn` of a dependency, which the backend would
otherwise leave a call; a written `@inline(never)` or `@cold` wins there too.

```nika
@inline
fn digit(b: Bytes, i: i64) -> i64 {
    return (b[i] as i64) - 48
}
```

**`@cold`, `@likely` and `@unlikely` say which way the code usually goes**
([ADR-370](adr/adr-370.md) D3). `@cold` stands before a function or a method
that is rarely called; a branch that leads to its call is laid out as the
unlikely one. `@likely(c)` and `@unlikely(c)` are `bool` expressions whose
value is `c`'s and which say that `c` is usually `true` (`false`); they count
where they are a condition. None of them changes what a program means. Where the
compiler knows a weight itself - a `throw`'s path - it adds it; a written one wins.

```nika
@cold
fn bad_row(line: i64) -> i64 {
    return -line
}

fn checked(rows: Vec[i64]) -> i64 {
    let mut total = 0
    for row in rows {
        if @unlikely(row < 0) {
            total += bad_row(row)
        } else {
            total += row
        }
    }
    return total
}
```

### 5.7. A Call to Itself That Takes No Stack

A function or method that calls itself runs as a loop in three forms. The depth of
such a recursion is not limited by the stack, in any build.

**The call is the last thing done.** Its value is the function's value,
unchanged: `return f(x)`, the last expression, the arm of a returned `match` or
`if`, or the last statement of a function without a value.

```nika
fn down(n: i64) -> i64 {
    if n == 0 { return 0 }
    return down(n - 1)
}
```

**The call is one field of the returned value.** The function returns a struct
or an enum variant, and one field of it, of the function's own type, is the
call. A field written after the call is a name, a field or a literal.

```nika
struct Cell { value: i64, next: Cell? }

fn up(c: Cell?) -> Cell? {
    if c == null { return null }
    let x = c ?? Cell { value: 0, next: null }
    return Cell { value: x.value + 1, next: up(x.next) }
}
```

Where a later step fails, the error leaves the function and the part already
built is freed.

**The call's result is added to, or multiplied.** The function returns a whole
number, and each path that calls it returns `e + f(…)` or `f(…) + e`, with the
same operator, `+` or `*`, on every path. What is written after the call is made
of names, fields, literals and comparisons.

```nika
fn length(of: ref Cell) -> i64 {
    let next = of.next ?? return 1
    return 1 + length(next)
}
```

The loop adds from the first call on, the calls would add from the last. Where
the loop's order overflows, the function is computed again as calls, which take
stack: it ends with the sum, or with the overflow (2.2) where that order
overflows too. Where only the calls' order would overflow, the sum is right. So
the loop is taken only where running a step twice cannot be seen. It is ordinary
calls where the function has a `mut` parameter or owns one that is no number,
where it writes, reads or waits for something outside, takes a lock, or calls
what does, and where a type of the program does so in its own `Drop`,
`Cleanup` or comparison and the function calls another or makes a value.

The call is an ordinary call, and takes stack, where something is left to do
after it:

* a value of the function with its own `Drop` or `Cleanup` (6.4) ends after it;
* it stands inside a `catch`, or in a block that does something when it ends;
* an argument lends a value the function made itself. The fallback of a `??`
  whose left side is proved not `null` (2.3) is never made.

It is also an ordinary call where the type arguments differ, where the function
is reached through a function value or a trait value, and where two functions
call each other.

## Chapter 6: Memory and Ownership

Memory is managed by **ownership and borrowing**, which the compiler enforces.
There is no garbage collector, and user code frees no memory.

### 6.1. The Concept of Scope
When a variable goes out of **scope**, at the end of the block `{}` where it
was created, its memory is released. User code frees no memory.

### 6.2. Unified Types
Three shared types carry a value that has more than one owner.

**`Shared[T]` is written in the source; it is not inferred.** The compiler
decides **which owner count each value gets**: one a second thread may safely
touch where the value may reach one, and a cheaper one where it may not.
Whether a `Shared` may be handed to a task (Part II, 11.2) is decided from the
type and from where it is going, whatever number of threads runs the program.
The count follows that answer.

**Where the compiler proves that a value never leaves the thread that made it,
it uses the cheaper count.** This never changes meaning. **Where nothing proves
it, the value gets the safe count**, and there is no way to ask for the other
one.

**The number of threads does not change a count.** A value that the program
text lets cross keeps the safe count even when the program runs at one worker,
and a value that nothing lets cross keeps the cheaper one at every number
([ADR-threads-v3](adr/adr-threads-v3.md) D3). A `Shared` may not be handed to
code nothing written down describes. What a program passes out of itself is what is **inside** the `Shared`, a view or a copy; a foreign library
that keeps a value puts it in a hull of its own.
`nikaia lower x.nika --sharing` prints which count each value got, why, and
what would have changed it. It changes no decision.

* **`Shared[T]`**: a value several parts of the program own at once and nobody
  changes. The memory is released when the *last* owner is finished.
* **`SharedMut[T]`**: a value several parts own at once and any of them may
  change. The lock that keeps the changes apart is part of the type; there is
  no second wrapper around it. The value is changed through the four doors of
  6.3.
* **`Locked[T]`**: an individually locked field inside a shared structure, one
  lock per field rather than one lock around the whole. It is the same lock as
  the one inside `SharedMut[T]`, opened by the same four doors.

**The second owner arises without a written step.** Where a handle on a
`Shared[T]` or a `SharedMut[T]` is handed on **by value**, passed to a function
that keeps it, stored into a field or a list, or used by a task (Part II,
11.2), and its name is read again after that, the handle is **duplicated**. At
its last use it is **moved**, as any value is (8.3). No method is called. A duplicated handle copies no data: one value, one more owner. The rule
is the same for both shared types; a `SharedMut[T]` may go into a task of the program's own, and not into code nothing written down describes
(Part II, 11.2).

**Lending the inner value out duplicates nothing.** A lent parameter handed a
shared value is a view of the value *inside* it, so a function that only uses the value takes an
ordinary view and never mentions sharing:

```nika
fn serve(db: Connection) { … }

let db = Shared(postgres::connect("…"))
serve(db)              // a view; no handle is made, and the count is untouched
```

A signature names the shared type only where the function **keeps** the value
past the call, `keep db: Shared[Connection]`: puts it in a structure, gives it to a task, hangs it on
something that outlives the call.

**A `SharedMut[T]` is opened, and the opened value is an ordinary view.** There
is no view straight through a lock. The caller opens the lock with one of the
four doors of 6.3 and passes the borrowed value in. The called function sees a
plain value and obeys the rule for an open lock: it may not pause, and it may
not touch a lock of its own (Part II, 12.2).

```nika
let db = SharedMut(postgres::connect("…"))
db.access fn(open) { serve(open) }    // `serve` must be `sync` and lock-free
```

**The first handle is written in the source.** Each of the three shared types
makes one by being **called with the value that goes in it**:

```nika
let db = Shared(postgres::connect("…"))
let counter = SharedMut(0)
let frei = Locked(0)                    // a field's lock, one per field
```

One rule decides every hull in the language:

> **A hull you cannot see, the compiler writes. A hull you can see, you write.**

The compiler puts a plain value into a `T?` (2.3). A shared type is written
where the value is put into it.

**A constructor stands wherever an expression may:**

```nika
keep(Shared(connect(url)))                      // an argument
let p = Pool { db: Shared(connect(url)) }       // a field of a literal
fn shared(url: String) -> Shared[Connection] {
    return Shared(connect(url))                 // a result
}
```

A plain value where a shared one is wanted is refused with `NK1115`:

```text
error[NK1115]: `serve` takes a shared value, but `db` isn't one.
   --> main.nika:11:5
    |
 11 |     serve(db)
    |     ^^^^^^^^^
    |
    = note: It's declared as `serve(db: Shared[Db])`.
    = help: Wrap it: `Shared(db)`.
```

A shared value may be returned, and a number may be shared: `SharedMut(0)` is a
call, and the call gives the number its type as any other argument does.

**Only the handle is duplicated.** Ordinary data (a string, a number, a struct
of those) is **moved** where it is handed on to something that keeps it (6.5,
8.3). For data, the `.clone()` is written in the source.

**A duplicated handle lives to the end of its own block; a moved one as long
as what it went into** (ADR-312 D3). The value is cleaned up when its last
handle goes: where a handle was handed on at its last use, that is when the
callee, the struct or the task that took it ends. `--sharing` names each
duplication site that remains beside the count it printed for that value; a
handover at a last use is a move and is not listed.

**`SharedMut[T]` is one name and two hulls.** Which hull a value gets is
decided per value, as the owner count is. A message, a printed type and a
ledger entry say the name the program wrote. **`Shared[Locked[T]]` is
refused** with `NK1123`, and the message names `SharedMut[T]`.

**No cycle of handles is built** ([ADR-shared-handle-cycles-1](adr/adr-shared-handle-cycles-1.md)). A
cycle is closed only by a write after construction: a handle stored, through a
door of `SharedMut[T]` or into a `Locked[T]` field, into a value its target
already reaches. A type that reaches no `SharedMut` and no `Locked` is
therefore free of cycles, and so is every `immutable` value; only a type that
reaches itself through them can form one. A store that can close such a cycle
is refused with `NK1352`; the message names the line, the cycle and the index
form. Where the compiler proves that a field points back to the value's owner,
a parent link or the back link of a doubly linked list, the store is accepted
and the field is not counted; the program writes the ordinary field. A graph
in which no node owns another is built with indices into a list. Nothing
detects cycles at run time.

### 6.3. Changing Shared Data: The Four Doors
A value behind a lock is not changed by assignment. The lock is opened first,
and the shape of the change decides which door opens it:

```nika
let kasse: SharedMut[i32] = ...

let stand = kasse.get()              // take a copy out
kasse.set(hole_neuen_stand())        // replace it; the new value comes from outside
kasse.update fn(mut v) { v += 100 }   // change it, under the lock

// Where the value is large, `update` changes it where it lies, and `access` reads it there.
let protokoll: SharedMut[Log] = ...
protokoll.update fn(mut log) { log.add("gebucht") }
let n = protokoll.access fn(log) { log.len() }
```

* **`get` and `set` take no block.** `get` copies the value out. `set`'s
  argument is computed *before* the call, including any wait for I/O, and the
  lock is open for one store.
* **`update` is handed the value as `mut v` and changes it.** It returns
  nothing (4.3). Whether `v` is a copy of a small value or the address of a
  large one is the compiler's decision. An `update` block may be run more than
  once, so it may not do I/O or take another lock.
* **`access` hands the block the value where it lies, to read.** The block may
  not change it. It is for a value too expensive to copy.

`update` and `access` run user code while the lock is open, so that code runs
straight through: no I/O, and no second lock. The compiler checks both
(Part II, 12.2 and 12.3).

**A value whose updates may come in any order says so where it is made.**
`SharedMut::any_order(v)` makes the same value as `SharedMut(v)`; only the
check of tasks differs: two tasks may `update` or `set` it in any order, and a
`get` or `access` beside them is still refused (8.1.2,
[ADR-races-v1](adr/adr-races-v1.md) D4).

**A value a crashed task left is never read** ([ADR-327](adr/adr-327.md)). A task
that panics while it holds a lock poisons the value. An `update` or
`update_all` whose changed values all copy - numbers, `bool`s, `scalar`s - works on
a copy and puts it in place when its block ends, so a panic in it leaves the
value as it was and poisons nothing; an `update_all` puts both copies back
together, and where one of its two values does not copy, neither is copied and
a panic poisons both. `access` and `access_all` cannot change a value, and a
panic in them poisons nothing. A change an earlier door made stays: values that
must agree are changed in one `update_all`. A door to a poisoned value panics in the
task that opens it. A value made with
`SharedMut::supervised(fn { … })` is rebuilt instead: the runtime calls the
function again, puts its result in place, and the holders keep their handle; how
often is bounded as a supervisor's restarts are (Part II 12.8).

**A value taken out of a lock is stamped.** `kasse.get()` is a `Seen[i64]`,
and so is what `access` computes. A `Seen` reads like the value it carries: a
program prints it, compares it, sends it in a response, and hands it to any
function that touches no lock. The stamp goes with it through arithmetic,
calls, struct fields declared `Seen[…]`, and time. A stamped value may not go
back into a lock **blind**: `kasse.set(stand + 100)` is refused wherever
`stand` was read, and so is `if stand > 100 { kasse.set(0) }`. The doors for
what was seen are `update`, which decides inside the lock, and
`set(neu; after: stand)`, which stores only if the lock still holds what was
seen and throws `Overtaken` otherwise. There is no word that removes the stamp.

Three mistakes are refused by name. Assigning to a `SharedMut` directly,
`kasse = 0`, is refused, and the message names `set`. A `set` given a stamped
value, or standing under a stamped condition, is refused, and the message names
`update` and `after:`. An `update` block that assigns to `v` without reading it
is refused as a `set`.

### 6.4. Resource Cleanup (RAII)
Resources are cleaned up deterministically, following the **RAII** principle
(Resource Acquisition Is Initialization). There is no garbage collector.

**Automatic Destruction**
When a variable goes out of scope, at the closing brace `}`, its memory is
released.

**Custom Cleanup (`impl Drop`)**
A struct that manages an external resource (a file handle, a socket, a C
pointer) may implement the `Drop` trait. The `drop` method is called when the
value is destroyed. `drop` is **synchronous**: it runs straight through and
never pauses. It is for teardown that is pure memory work or a cheap native
call. `drop` **cannot fail**: it is the one teardown that also runs while a
panic unwinds or a task is cancelled, where no failure can come out, so a
`drop` that says `throws` is refused, and a call in it that can fail (a
`println`, [ADR-392](adr/adr-392.md)) is caught there. Teardown that can fail
is a `Cleanup`, below.

```nika
struct FileHandle {
    fd: i32
}

impl Drop for FileHandle {
    fn drop(mut self) {
        eprintln(f"closing descriptor {self.fd}") catch { }   // nowhere to report it
        // Native close call would go here
    }
}
```

**Cleanup That Needs I/O (`impl Cleanup`)**
A resource whose teardown needs I/O (a buffered file flushing, a transaction
rolling back, a TLS connection closing) implements `Cleanup`. I/O may pause
(Chapter 8), and `drop` cannot pause.

```nika
use std::fs

struct BufferedFile {
    path: String,
    held: String,
}

impl Cleanup for BufferedFile {
    // Pausable teardown. May pause, may fail.
    // Runs where the value dies - on normal exit AND while an error is
    // bubbling up.
    fn cleanup(mut self) throws {
        fs::write(self.path.clone(), fs::Root::Anywhere, self.held.clone(); append: true)
    }
}
```

`impl Cleanup` has the one method, `fn cleanup(mut self)`, with `throws`
where it can fail. A type that also needs a synchronous last resort writes it
as its own `impl Drop`: `drop` runs after `cleanup`, or alone where `cleanup`
cannot run (below). Anything else written in `impl Cleanup`, a `drop`
included, is refused with `NK2601`, and the message points at `impl Drop`.

User code never calls `cleanup`. **The value dies where ownership says it
does**: at the closing brace of the block that owns it, or in the function it
was handed to when that function's parameter is `keep` (6.7). The compiler runs `cleanup` there:
the end of that block is a place where the function may pause and where a
failure surfaces. Values that die together are cleaned up in the order they
die, the last one bound first. What holds such a value (a struct field, a list
element) has its cleanup too, because the value dies with it.

`std` has one of its own: `fs::create(path, root)` hands back a buffered
`fs::Writer`, whose `write` holds the text and whose cleanup writes what it
holds.

```nika
use std::fs

fn report(lines: Vec[String]) throws {
    let mut out = fs::create("report.txt", fs::Root::Anywhere)
    for line in lines {
        out.write(f"{line}\n")
    }
}   // `out` dies here, and what it holds is written
```

**A cleanup error is an error.** The cleanup is a call the compiler writes, and
it is answered like one. If `cleanup` declares `throws`, the function where the
value dies can fail, and one that does not declare `throws` is refused with
`NK2605`, the code of every call that can fail there. The message names the
resource:

```text
error[NK2605]: This function can fail, because cleaning up `f` can fail.
  --> report.nika:2:5
   |
 2 |     let f = fs::create("report.txt", fs::Root::Anywhere)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: `f` is a `fs::Writer`. Its cleanup runs at the end of this block and can fail, so the function can fail with it.
   = help: Declare the function with `throws`, or close it yourself where you want to handle the failure: `f.close() catch { … }`.
```

Two refinements:
* If a value dies **while an error is already propagating**, the cleanup error
  does not replace it. It is attached to the original error as a *secondary
  error* (7.1).
* A program that handles the close error specifically calls **`close()`**.
  `close()` consumes the resource, runs its cleanup there and hands the error
  back at the call, and no implicit cleanup runs afterwards.

**Where nothing may pause, nothing with a pausable cleanup may die.** The
cleanup is a pause, and the rules for pauses apply to it as written: a value
that would die inside a door's block is refused with `NK2202` (Part II 12.2),
inside a `par_iter` lambda with `NK2209`, and inside a lambda handed to a
`sync` function type with `NK2206`. The message names the cleanup of the
value; the way out is binding it outside, where it dies after the lock is
released, or closing it there.

**When `cleanup` cannot run.** When a task is *cancelled* (it lost a `select`
race, or a supervisor restarts it), what died in it and was not yet cleaned up
is adopted by the runtime, which finishes it in the background before the
program exits ("parked cleanup"). The runtime configuration `cleanup-deadline`
bounds them (Part III 13.3b). A cleanup the deadline cut off is a failure of
the program: exit status 70, with the resource named on the panic path. A
**panic** runs no pausable cleanup: during panic teardown only the synchronous
`drop` runs, and **on a target that traps rather than unwinds, a panic ends the
process immediately, so no destructors run at all** (Part III, Appendix A). The
**panic hook** (7.2) runs on every panic. A panic is for an unrecoverable bug;
a recoverable failure uses `throws`, where full cleanup is guaranteed.

There is no `defer` keyword. Cleanup happens at the end of the block through
`Drop`. A lock's `.access()` releases the lock; there is no manual
`lock/defer unlock` pair. A `throws` unwinds the stack and runs `drop` for
every variable in scope.

### 6.5. References and Borrowing

A function that only *looks at* a value, and does not own it, takes a
**view** of it. The owner keeps the value, the borrower may read it, and the
loan ends on its own.

**A view is never written; the compiler infers it** ([ADR-views-v5](adr/adr-views-v5.md)
D4, D5). A parameter, a receiver, a field, an element, a local binding and a
result are declared with their type (`String`, `Vec[Row]`, `Reading`), and
whether each is a view or a value of its own is read off the program. `ref` is
written only inside `extern "C"` (Part III 15.1); a `ref` anywhere else is
refused, with a help that removes it: at a call or in an expression with
`NK1137`, `ref mut` with `NK1158`, in a declaration with `NK1333`.

**Nikaia source contains no lifetime annotations.** There is no syntax for
them. Everything described below happens inside the compiler.

> Nikaia source code contains no lifetime annotations. Ever.

Two things are guaranteed:

1.  **Borrowing inside a function**, across I/O. A function may pause at any
    I/O call (Chapter 8), and a borrowed value stays valid across the pause:

    ```nika
use std::fs

    fn report(config: Config) throws {
        let name = config.name           // a view of `config.name`
        let data = fs::read("log", fs::Root::Anywhere)    // pauses here (I/O)...
        println(f"{name}: {data}")     // ...and the view is still valid.
    }
    ```

2.  **Returning a view from a function.** `fn first_word(s: String) -> String`
    needs no annotation. Where a function takes several, the compiler reads
    off its body which one the result comes from, a caller reads it off the
    ledger, and the function may write it, `-> String from s` (6.6, 6.7).

**A borrow may not outlive its owner** (6.6).

**The caller writes nothing; the callee's declaration says what an argument
becomes** (D1). `serve(db)`, `fs::map(path, root)`, `into.merge(stats)`:
whether an argument is lent, kept or changed is read off the callee's
parameter, and the compiler writes the reference, as it writes the pause and
the failure a call carries (7.1, 8.1).

**A plain parameter is lent; a parameter that keeps its argument says `keep`**
(D2): `fn add(mut self, keep item: Item) { self.items.push(item) }`. *Keeps* means: stores it into something that outlives the call (a field of
the subject, a struct or collection handed back), gives it to a task, or
passes it to a callee whose own parameter keeps it. Moving it into a struct, a
variant's value, a tuple or a list the body builds is not keeping it, unless
that value is kept. **Handing back a *part* of it is keeping it**: a field
whose type moves, taken out of the parameter and returned, keeps the
parameter; a field that **copies** leaves it lent. A whole parameter handed
back is a view the result points into (6.6). A plain parameter is lent: the
caller's value is usable again after the call. The compiler infers keeping
over the call graph and fails closed, so a use it cannot follow counts as
keeping. It checks the signature against that: a body that keeps a parameter
not marked `keep` is refused with `NK2302`, with a help that adds the word,
and a `keep` on a parameter the body never keeps is a warning, `NK1334`. The
ledger records each parameter's `keep` (6.7). A function that rebuilds a lent
list or tree may write its result into the argument's memory where the call is
the argument's last use, and one that keeps its tree may do so at every call;
no program can tell, and nothing is written for it
([ADR-views-v5](adr/adr-views-v5.md) D36).

**The receiver follows the same rule**: `self` is lent, `mut self` is changed
in place, `keep self` consumes the object.

**A trait method's signature fixes `keep` for every implementation** (D2): an
impl that keeps a parameter its trait method does not mark `keep` is refused
with `NK1264`.

A parameter the function changes in place says `mut` in the declaration,
`fn fill(mut out: Vec[i64])` (D3); the call, `fill(xs)`, shows nothing, as
`xs.push(1)` shows nothing. A parameter the body changes without `mut` is
refused with `NK1138`. A `mut` parameter handed to another `mut` parameter is
passed straight on. While it is lent, no other argument of the call is a view
into it (`NK2305`): `rename(c.name, c)` hands a copy, `c.name.clone()`, where
`count(c.total, c)` needs none, since a value that copies by itself is read
before the call. Two fields are apart, those of one element too where both
sides reach it by the same literal or name: `add(ps[i].a, ps[i].b)` stands,
`add(ps[i].a, ps[j].b)` is refused. A `mut` parameter given away whole is `NK1131`: it stays
the caller's, so the way out is `.clone()` or taking it `keep`. A callee that
wants a changeable copy writes `let mut v = x` inside. **A `mut` parameter may
receive views of another lent parameter**, `out.push(Event { value: n })`, as a
result may be one ([ADR-views-v5](adr/adr-views-v5.md) D32): the source is
inferred from the body, the parameter it views stays lent, not `keep`, and
the caller may give its argument up but neither change it nor hand it over
while what it passed for `out` lives. Where there is no body to infer it
from, a trait's method, a function type or a foreign function, the source is
written after the parameter, `fn walk(self, n: Node, mut out: Vec[Event] from
n)`, and an implementation's body is held to it; without that `from`, such a
`mut` parameter receives nothing that views another parameter, and an
implementation that stores a part of `n` into `out` is refused with `NK2302`
(D32). A `from` that names no other parameter is `NK1335`.

**A part taken out of a `mut` parameter is given back before the function is
left**, and one taken out of a `let mut` view of a place before the view's block
is left ([ADR-views-v5](adr/adr-views-v5.md) D18, D19). A `match` arm that changes a part it binds takes it (3.4), and so does
handing a field to something that keeps it; assigning the part, or the whole,
gives it back. On every way out of the function - its end, a `return`, a
`throw` - the parameter is whole again, and between the taking and the giving
back stands no `throw` and no call that can fail. Both are refused with
`NK2108`. In `match e { E::Add(a, b) => { … e = E::Add(l, r) } … }` the arm
takes `a` and `b` out of `e`, and the assignment makes it whole again.
`mut self` is such a parameter too. A `let mut` over a place of something
the function may change, `let mut c = m[k] ?? continue`, is a view through
which a change reaches the place, and the same rule holds for it: on every way
out of its block - its end, a `continue`, a `break`, a `return`, a `throw` - it
is whole again. `let kept = pairs(c.ensures, c.from)` takes both lists out with
no copy, and `c.ensures = []`, `c.from = []` give them back. Handing the whole
view to something that keeps it is `NK1131`, as for a `mut` parameter.

A `for` **lends** its list, so the list is still there after the loop.
Where the list is a whole variable the function owns and the head is its last
use - nothing reads it in the body, after the loop, in a later round of an
enclosing loop or in a lambda that captures it - the loop takes the elements,
as any value is handed over at its last use, and the body keeps one without
`.clone()` ([ADR-views-v5](adr/adr-views-v5.md) D34):

```nika
let people: Vec[Person] = load()
let mut team: Vec[Person] = []
for p in people {
    enrol(team, p)          // enrol(mut team: Vec[Person], keep p: Person)
}
```

Read `people` after the loop and the loop lends again; `enrol(team, p)` is then
`NK1102`, whose help names that read. Taking the elements out of a place - a
field, a `mut` parameter, an entry - is written `for x in xs.drain()`, which
leaves the place empty; a list keeps its room, so filling it again to the same
length asks for no memory. A
`for mut` over a list or an array the function may change is a
`let mut` view of each element in turn ([ADR-views-v5](adr/adr-views-v5.md) D25, D28),
lowered as `iter_mut()`, and the rule above holds for each turn: a part taken
out of `p` in `for mut p in v` is given back before the turn ends, and handing
`p` whole to something that keeps it is `NK1131`. A
`let` that annotates a `for` binding with the element's type, `let copy: Row = r`,
is refused with `NK1183` where that type does not copy: the binding is a view,
so the annotation comes off, or `.clone()` makes the copy. A type that copies
is copied ([ADR-387](adr/adr-387.md) D1). A
`let` over a place (`config.name`, `totals.stations[name]`) is a view of it
where the value would otherwise have to move, and **takes** the part where
the name is kept (handed to a keeper, returned, or assigned into a place) and
the place is a part of a `mut` parameter, of `mut self` or of a `let mut`
view ([ADR-views-v5](adr/adr-views-v5.md) D23): `let outer = walk.at;
walk.at = P {..}; visit(walk); walk.at = outer` copies nothing. In a loop,
such a part is given back before the turn ends, and a refusal that comes from
the taking names the line that keeps the name.

An **element** taken out by its index, `store(w[i], all)`, is given back under
the same index, `w[i] = …`: the same number, or the same name while nothing has
changed it, neither an assignment nor a call that takes it `mut`. Until then the
list may be read only where another element is meant for sure: another number,
or the name with a number other than 0 added or taken off, `w[i + 1]`. Any other
index may be the one taken, so a read by it is `NK2105`.

**Fields, elements and local bindings are views where the code makes them
so** (D5). `let s = totals[name]` and `let n = config.name` over a place are
views, and so is an arm of their value; taking the value out is written
(`remove`, `drain`, `.clone()`). `let y = x` over a whole variable is a
rename, and a `let` whose initialiser is a call or a literal owns what it is
given. A field or an element holds a view, tethered to its buffer (6.6), where
what flows into it is a piece of a buffer, and a value of its own otherwise. A
field or an element the program changes in place, or hands to a `keep`
parameter, holds a value of its own; where a view would flow into it, the
refusal names where to write `.clone()`:

```nika
struct Expr { n: i64 }

fn pick(given: Vec[Expr], tail: Expr, c: bool) -> i64 {
    let first = given[0]                           // a view of `given[0]`
    let either = if c { tail } else { given[0] }   // a view of either
    return first.n + either.n
}
```

A value that is a word by its kind - a number, a `bool`, a `scalar`, an enum
whose variants hold nothing - and a tuple whose parts all are, is copied at a
read, so it is never a view. In an `extern "C"` declaration `ref i32` and
`ref mut i32` are the pointers C expects (Part III 15.1).

Nothing here inserts a copy. A value handed to a `keep` parameter, and used
again afterwards, is refused with `.clone()` named as the way out (8.3).

Four kinds of argument are not lent and are passed owned: one handed to a
**`keep`** parameter, a value that **copies**, an argument that is **already a
view**, and a **method's** argument.

**A view handed to a lent parameter is passed as it is**: in
`for p in team { greet(p) }` the element `p` is a view of a `Person`, and a
`greet(p: Person)` is lent that view, with no copy. A `keep` parameter needs a
value of its own, so a view handed to it is refused (`NK1102`), with
`.clone()` as the way out.

**A value used after it was handed over is refused** with `NK2105`: an argument
handed to a `keep` parameter, a key or a value written into a container, a
field, an element, a `let` that renames it, an assignment, and, inside a loop
or a lambda, the next turn's hand-over of what is already gone; a lambda that
runs at most once has no next turn (5.4 D). A loop may hand a name or a part
over each turn where every path from one hand-over to the next gives it a new
value: one given under an `if` without an `else`, past a `continue`, or in an
inner loop that may not run is not enough. Where that is missing for a part
taken out of a `mut` place, the turn leaves the place without it, which is
`NK2108` (6.5) instead. **What is gone stays gone until it is given a new
value**, over the turn's end and past the loop: a read of it, or a change of a
part of it, that some path reaches before that is refused, also where the
hand-over was in an earlier turn. `p.s = make(k)`, `store(p.s, all)` in this
order each turn is allowed; with a read of `p.s` before them it is not. A
`while`'s condition is part of each turn, and what it hands over is gone where
the loop is left. A second use in the **same**
statement is refused too. **A use of a name that keeps a lambda is a use of what
the lambda borrows** (6.6): `held` may not be handed over by `let u = held`
between `let f = fn(x: i64) { held.len() + x }` and a later `f(1)`, and the
refusal stands at the hand-over. A `Shared` handle is duplicated there instead,
as at any hand-over that is not its last use. A **part** is tracked on its own: after
`xs.push(p.name)`, `p.x` is still there and `p.name` and `p` are not. A part of
something only lent is refused where it is handed over, with `NK2106`. A
parameter whose part is handed over is kept, so it says `keep` and its caller
hands it over whole. One hand-over leaves the name readable: after
`team.push(p)`, directly or in a function whose only change of `team` is that
push, `p` is read where it landed, until `team` is changed other than by a push
at its end, is handed over, or ends ([ADR-views-v5](adr/adr-views-v5.md) D37).

### 6.6. Escaping References Are Tethered

A borrowed value **escapes** when it is returned past the scope that owns the
buffer, captured by a `@detached` lambda, or put into a collection that lives
longer than the buffer. An escaping view is **tethered**: the buffer stays
alive as long as the view does.

> **Transient = borrow. Escaping = tether. Copying = yours to ask for.**

Every view (of text, of a run) is in one of three states. The
compiler picks the cheapest one that works, and the states are never written in
the source:

| State | What it is | Cost |
| :--- | :--- | :--- |
| **Borrowed** | a plain reference into the buffer | nothing at all |
| **Tethered** | a plain reference; the buffer has moved into an anchor | nothing where a frame keeps it; one count per task, or per buffer where a container drops entries — no copy |
| **Owned** | a `String` of its own | one allocation, **only** where the program wrote `.clone()` |

**The buffer cannot die while anything still points into it.** It is kept alive
deterministically, by the frame that outlives it or, where none does, by a reference count, with no garbage collector.

Two rules keep this cheap on large data:

* **Storing a slice in a struct is not, by itself, an escape.** A struct that
  is built and consumed inside the scope that owns the buffer keeps plain
  references.
* **No handle on every slice.** When a map full of
  slices outlives its buffer, the buffer lives in the anchor of the frame that keeps the map, and its keys stay
  plain references.

**Nothing is written for a tether.** Where the buffer lives is the compiler's
decision, like which count a `Shared` gets:

```nika
struct Token {
    text: String,   // a view into someone else's buffer
}

fn tokenize(path: String) -> Vec[Token] throws {
    let source = fs::read_to_string(path, fs::Root::Anywhere)
    // The returned tokens outlive this function, so `source` lives on in the
    // caller: no lifetimes, no copies of the text, no dangling references.
    ...
}
```

**A buffer lives in the anchor of whatever holds its views**: the anchor is the
place a buffer moves to while a view of it lives, and who owns it is read off
the program:

* **the caller's frame**, wherever a frame outlives the views — handed back,
  kept in a `mut` parameter (a view of another parameter put into it is
  tethered to that argument while the `mut` one lives, the source inferred
  from the body or, where there is none, written `mut out: T from n`,
  [ADR-views-v5](adr/adr-views-v5.md) D32), or kept by a list outside a loop. This costs
  nothing, works across any number of calls, and the body may pause;
* **a handle that travels with the value**, where no frame outlives it — a task;
* **a handle per view**, where a container keeps views across a loop and drops
  entries as it goes, so that a buffer is freed when its last view leaves. A
  struct of views kept that way carries a handle on each buffer it points into,
  and is read and written through them; the struct itself is unchanged.

**What a body owns is handed out the same way**, whole or a part: a view of a
local handed back, a piece of a text the body read, puts that local in the
caller's anchor, and so does a struct, a variant's value, a tuple or a list
handed back whose views point into `s`. **A view handed back from a parameter points into the
caller's argument**, which lives as long as the result does; an argument made
in the call itself, `let r = e(name.clone())`, lives in the caller's anchor. **A
view of a parameter kept in a place another parameter holds**, such as a part of
`s` pushed into `mut v: Vec[String]`, points into the caller's argument the same
way, and that argument lives as long as the place's owner does.

A struct built and consumed inside the scope that owns its buffer is borrowed,
and costs nothing:

```nika
struct Reading { name: String, temp: i32 }   // `name` a view where views flow in
```

`--tethers` (on `nikaia build` and `nikaia lower`) prints where each buffer lives and why, and changes nothing;
a change is a ledger diff in review.
It also prints, one line per site with file and line, each cut that takes its source's buffer and
each `replace` that works in its source's buffer (ADR-text-representation-v2 D35); the language server shows
the same line as an inlay hint there.

There is no struct with lifetime parameters in Nikaia.

**A stream's buffers are not kept without a bound.** A file, a pipe or a
connection read as a stream reads into a fixed pool of buffers, and its items
view them. Such a view lives for the turn of the loop that reads it, or in a
place the compiler counts while building: a fixed number of names, a bounded
channel to another task. Kept in anything that grows across turns, a list or a
map of views, it is refused with `NK2308`, whose help names `.clone()`,
keeping only what is needed, and handing the items to a task. The pool is the
sum the compiler counted, so it never runs out, and a full channel is the only
thing that stops the reading ([ADR-stream-buffers-v1](adr/adr-stream-buffers-v1.md)).

**An escape whose buffer cannot be shared is refused.** Where a slice escapes
and its buffer lives on the stack or came from a foreign library, no tether is
possible. The compiler refuses the program and names the ways out, `.clone()`
among them. The compiler never inserts that copy. One buffer handed both to a
task and out of the function is refused with `NK2304`, and so is a container of
structs holding views that drops entries inside a loop where the container is
not a list, or a struct's views are not text.

**A lent parameter is not kept past its call**: storing it into a task or a
field is keeping it, and the parameter says `keep` (6.5, `NK2302`). A view
inside a struct carries the buffer it points into, so a function that keeps a
view, and not a copy of its text, takes the struct that holds it `keep`:

```nika
struct Reading { name: String, temp: i32 }

impl Summary {
    fn record(mut self, keep m: Reading) { … }     // and not `keep name: String`
}
```

Handing a view back out of the buffer it came from is **not** this rule:
`fn count(seq: String, k: i64) -> HashMap[String, Tally]` returns views
of `seq`, and the result points into `seq` and nothing else. The same holds for
a struct literal handed back: `fn make(name: String) -> Reading` whose body
only moves `name` into the `Reading` returns a `Reading` that points into
`name`.

**A result points where the body says, view by view.** Every way out of the
body - a `return`, the last expression - is followed back to the parameters
whose views reach what it hands back: the receiver and every lent parameter
(6.5). A literal, a buffer the body made and
a copy reach none. Each view the result holds - the result itself, or each view
in a field, an element or a variant's value - points into the parameters that
reach it, and only those. Where the body chooses at run time, by two ways out
or one value given either, the view points into each of them. Where no
parameter reaches it, it points into nothing a caller passed.

```nika
impl Checker {
    fn label(self, world: World) -> String {
        return world.names[self.at]     // points into `world`; `self` is free again
    }
}

struct Pair { left: String, right: String }

fn pair(a: String, b: String) -> Pair {
    return Pair { left: a, right: b }   // `left` points into `a`, `right` into `b`
}

fn longest(a: String, b: String) -> String {
    if a.bytes.len() >= b.bytes.len() {
        return a
    }
    return b                            // points into `a` or `b`
}
```

**The source may be written on the result with `from`** (D8):
`fn first_word(s: String) -> String from s`,
`fn longest(a: String, b: String) -> String from a | b`. Where it is written,
the body is checked against it: a way out that hands back a view of a
parameter the `from` does not name is refused with `NK1335`. It must be
written where there is no body to infer it from - a trait's method, a function
type, a foreign or Rust function - and a result there that is a view without a
`from` is refused with `NK1336`. Elsewhere it is optional. A method
implementing a trait hands back views of what the trait's `from` names.

Every argument no view of the result points into is free when the call
returns. The ledger (6.7) writes each view's sources in the same spelling
(D10): `-> String from world`, `-> String from a | b`, and for a value holding
views each by its path, `left: from a, right: from b`. Each field of a `struct` keeps its own
sources, whether the type is `pub` or not: `pair(x, y).left` points into `x`
alone. A field whose type holds several views joins their sources, and an
`enum` joins those of all its variants, since which variant a value is gets
decided as the program runs.

**While a view is used, the data it may point into stays as it was.** Giving
an argument up is not changing it: a caller may assign its variable a new
value, leave its scope, move it into another variable or into a struct, a
variant's value, a tuple or a list it builds, or pass it to a lent parameter
(6.5) while a view of it is still used, and the old buffer moves into
the anchor of whatever holds the view, to be freed with the last such view. The
place it moved into holds a view of that buffer, so a field, element or
variant's value is a view wherever such moves flow in, and holds either where
text of its own flows in too (2.2). A variable or place it moved into is held
to the same rule as the argument. A new value for a `mut` parameter is a change,
not a giving up, since the parameter is the caller's variable. Nothing is copied:

```nika
let mut y = "short".clone()
let r = longest(x, y)
y = "replaced".clone()      // the old text of `y` lives on while `r` is used
println(r)
```

**Changing that data in place while the view is still used is refused** with
`NK2305`, at the change: a method that changes the value, or an assignment to a
part of it. So is **handing the data to a new owner**, at the call: a callee
whose parameter is `keep` or `mut` (`push` on a list too), since it may change
or discard the data. So is **moving it into a place that must hold text of its
own**, at the move: a field, element or variant's value that the program,
in any function, changes in place or hands to a `keep` parameter. The
message names the view, the call that made it and the parameter it comes from,
speaks of data and never of how long anything lives; for such a move, also the place that makes
the field own its text. Use the view before the change, or take a copy of it
with `.clone()` before the change; for a hand-over, a copy may also be what is
handed over (`take(y.clone())`); for a move into a place, a copy may be what
moves (`Cursor { input: text.clone(), pos: 0 }`), or the value is built first
and the view taken from its field
(`let c = Cursor { input: text, pos: 0 }` then `parse(c.input)`):

```nika
let mut y = "short".clone()
let r = longest(x, y)
y.push_str("er")            // NK2305: `r` may point into `y` (`longest`: `return b`)
println(r)
```

**A name that keeps a lambda is such a view of what the lambda reads**: a lazy
step (`let read = xs.iter().map(fn(x) { held.len() + x })`) and a lambda bound
by a `let` run it later, so until the last use of the name, what the lambda
borrows (5.4 A) is not changed, given a new value or handed to a new owner, and
what the lambda changes is not read either (`NK2305`). A `let`, an assignment or
a literal that takes it is `NK2105` (6.5). Use the name first, or
read what the lambda needs into a name of its own before the change. What a kept
lambda takes with it (5.4 C) is free.

**What a map's `or_insert` hands back holds the map while it is used**
([ADR-views-v5](adr/adr-views-v5.md) D38): with `let id = m.entry(k).or_insert(v)`
of a value that does not copy, the map is neither changed nor read before the
last use of `id` (`NK2305`). Read what you need of the map first, or read the
value afterwards with `m[k]`. The argument `v` is read before the entry is made,
so it may read the map.

**A tether keeps the whole buffer alive**, not just the part pointed at.
`--tethers` (on `nikaia build` and `nikaia lower`) names every buffer kept this way and what keeps it;
`.clone()` keeps the part and lets the buffer go.

### 6.7. The Borrow Contract Ledger

For every function the compiler infers a **borrow contract**: which
parameters it keeps, and what each view of its result points into, such as
"the result of `checker.label(world)` points into `world`." The source writes
`keep` (6.5) and may write `from` (6.6), and the compiler checks them against
the inferred contract. Contracts are stored in a generated file,
**`nikaia.contracts`**, the ledger, which is committed alongside `nikaia.lock`
(Part III, 13.5). It writes keeps per parameter and a result's sources in the
source's spelling, `-> String from a | b`, a written `from` as written
([ADR-views-v5](adr/adr-views-v5.md) D10). A change of either on a `pub` function
is a contract change.

**The cleanup point moves with a kept value** (D6): a callee that keeps a
`File` runs its cleanup at the end of the callee, not of the caller's block
(6.4). A change to a parameter's `keep` on a type whose teardown has an effect
is a contract change the ledger names, with the callers whose cleanup moved.

The ledger has two jobs:

1.  **Cache:** if a contract did not change, none of the function's callers is
    re-checked.
2.  **Explanation:** if an edit to a function *body* changes its contract, the
    compiler compares the old and the new contract. If a caller elsewhere
    breaks, the error names the edit, the change in the contract, the caller
    that is affected, and the way out.

### 6.8. When the Compiler Says No

An ownership rule refuses a program that breaks it. **Every such refusal
explains itself in plain language and names the way out.** Reading a Nikaia
diagnostic requires no knowledge of Rust; a backend error that reaches user
code is a defect of the compiler.

The most common case is changing a collection while looping over it:

```nika
let mut users = load_users()
for u in users {
    if u.is_duplicate() {
        users.remove(u)   // bug: pulling the rug out from under the loop
    }
}
```

```text
error[NK2301]: You're changing `users` while a loop is still reading it.
  --> main.nika:4:9
   |
 2 | for u in users {
   |          ----- the loop reads `users` here
 3 |     if u.is_duplicate() {
 4 |         users.remove(u)
   |         ^^^^^^^^^^^^^^^ changed here
   |
   = note: Removing items mid-loop would lose the loop's place. In most languages that's a crash or a silent bug.
   = help: Use the method that does this safely: `users.retain fn (user) { !user.is_duplicate() }`.
```

For every known pattern of this kind, the standard library provides a safe,
named method (`retain`, `drain`, `entry`, `swap(i, j)`, …), and the diagnostic
names it.

### 6.9. Measuring Memory: `std::mem`

Whether an operation keeps a buffer or copies it is the compiler's choice, and
a program reads no address of a value ([ADR-testing-v1](adr/adr-testing-v1.md) D13). What a
program, and above all a test, can read is what the calling thread asked of
the allocator:

* `mem::allocations() -> i64` is how many times the calling thread has
  requested memory since it started (D1). A growth that has to ask for more
  counts; a shrink kept in place does not.
* `mem::usage() -> i64` is the calling thread's bytes in use: what it
  allocated less what it freed (D2). A free counts on the thread that frees,
  so on a thread that frees what another allocated the value can be negative.

Both count per thread, so `std`'s own helper threads do not change them while
a test runs. Equal counts before and after an operation mean it requested
nothing. A count is read into a `let` before anything is printed, since
printing may allocate, and compared after; an `assert` cannot hold it, since
its condition may not touch the outside world (NK1194):

```nika
use std::mem

fn main() throws {
    let mut numbers: Vec[i64] = []
    let before = mem::allocations()
    for i in 0..<1000 {
        numbers.push(i)
    }
    let grown = mem::allocations()
    let count = numbers.len()
    let read = mem::allocations()
    println(grown > before)   // true: the list asked for memory as it grew
    println(read == grown)    // true: reading its length asked for none
    println(count)

    let mut left = String(capacity: 64)
    left.push_str("left-")
    let start = mem::allocations()
    let joined = left + "right"
    let after = mem::allocations()
    println(after == start)   // true: `+` kept left's buffer, it had room
    println(joined)
}
```

### 6.10. Naming the Calling Thread: `std::thread`

A test that asks whether two calls ran on the same thread, as a library's
kept threads are meant to (ADR-284 D9), compares the threads' names
([ADR-401](adr/adr-401.md)):

* `thread::id() -> thread::Id` names the thread that calls it. Two calls on
  the same thread give equal ids; two different threads never do (D1).
* A `thread::Id` is compared with `==` and `!=` and is a key of a map or a
  member of a set. It has no arithmetic, no order and no conversion to a
  number, and it is neither the operating system's thread id nor an address:
  a thread takes it from a counter on its first call and keeps it for its
  life, and no other thread ever gets it, even after the first one ended (D2).
* It names a **thread, not a task**: a task may be resumed on another thread
  than the one it began on, so an id read before a pause may differ from one
  read after it, and state kept by thread id breaks when a task moves (D3).
  Concurrency stays with tasks (Part II); `std::thread` holds nothing else.

```nika
use std::collections
use std::thread

fn main() throws {
    let first = thread::id()
    let mut names: collections::HashMap[thread::Id, String] = collections::HashMap()
    names.insert(first, "main")
    println(thread::id() == first)              // true: the same thread
    println(names.get(thread::id()) ?? "none")  // main
}
```

---

## Chapter 7: Error Handling

Nikaia distinguishes two kinds of errors.

### 7.1. Recoverable Errors (`throws`)

A recoverable error is an expected problem: a file is missing, a connection
drops, an input does not fit the format. A function that can fail says so with
`throws`.

```nika
use std::fs
use std::net

fn fetch_config() -> String throws {
    let text = fs::read_to_string("config.txt", fs::Root::Anywhere)   // can fail
    let mut peer = net::connect("127.0.0.1:9000")   // can fail too
    peer.write(text)
    return text
}
```

**`throws` stands after the result type**, and `sync` with it:
`fn fetch_config() -> String throws`. A function *type* has the same order. A
declaration with no result type writes the word after the parameters:
`fn tick() sync { … }`. The form before the arrow does not parse; the message
names the order.

**`throws` names no types.** What a function can fail *with* follows from its
body. The compiler infers it whole-program and writes it to `nikaia.contracts`
(Part III, 13.5).

**A function value keeps its set.** A named function or a lambda used as a
value carries the set inferred for its body wherever it goes: a `let`, a
field, an element of a list or a map, a result, a parameter, called at once or
kept. A call through it can fail with that set; writing, storing, handing on
or returning it can fail with nothing. Where values with different sets meet
(the arms of an `if` or a `match`, the elements of one list or map, the values
assigned to one variable or field, the arguments every caller hands one
kept parameter), the place carries their union. A place no failing value
reaches cannot fail ([ADR-351](adr/adr-351.md)). Code that is kept lives in a value
someone holds, reached from a parameter or a result: the set belongs to that
storage, every handle to it shares it (a `Shared`, the two ends of a channel),
and it holds everything put there in the value's life. What a function puts
into such a place is in its ledger entry (Part III 13.5, `code`).

**A code parameter the body does not keep fails with what each call hands
it.** Where a function only calls its code parameter or hands it on, a call of
the function fails with the function's own errors and with what that call
passed, never with what other callers pass, `pub` or not
([ADR-error-sets-1](adr/adr-error-sets-1.md)). With
`fn retry(f: fn() throws) throws { f() }`, a `match` over `error` around
`retry(read)` is complete when it names what `read` fails with, whatever else
`retry` is handed elsewhere. Inside the body, a `catch` around `f()` sees
whatever any caller may pass, and needs `else`.

**An error type is an `enum`.**

```nika
enum ConfigError {
    NotFound(fs::Path),
    Unreadable(fs::Path),
    BadSyntax { line: i64, expected: String },
}

impl Error for ConfigError {
    fn message(self) -> String {
        match self {
            ConfigError::NotFound(p)   => f"no config at {p.display()}"
            ConfigError::Unreadable(p) => f"cannot read {p.display()}"
            ConfigError::BadSyntax { line, expected } => f"line {line}: expected {expected}"
        }
    }
}
```

An error **carries what belongs to it**: "not found" carries the path. A
`match` over an `enum` (4.4) is checked for completeness. What is thrown
implements `Error`, and the `impl` line says so; a type with parameters may,
`impl[E] Error for Mode[E]`, and the error set names it with its arguments
([ADR-generic-enums-v1](adr/adr-generic-enums-v1.md) D8). Its `message` never pauses:
one that does is refused with `NK1129`. A number, a `bool`, a
character and text are not errors, and a `throw` of one is refused with
`NK1161`.

**Raising: `throw`.**

```nika
if !fs::exists(path, fs::Root::Anywhere) {
    throw ConfigError::NotFound(path)
}
```

**A `throw` is an expression**, and so are `return`, `break` and `continue`.
Their type is **never**. A `never` fits every expected type without widening
it, so each may stand wherever an expression may:

```nika
let user = find(id) ?? throw NotFound(id)
```

A `throw` leaves the function and makes it `throws`, a `break` needs a loop,
and a statement after a `break` in the same block is refused with `NK1133`
(3.3). What a `return` written inside an expression hands back stands on its
line: `let x = y ?? return` at the end of one returns nothing, and the next
line is the next statement.

**A function that never comes back says `-> never`.** A call of it is a jump,
as a `throw` and `panic(…)` are, so it stands where they stand:

```nika
fn invalid(field: String) -> never throws {
    throw Invalid(f"{field} is missing")
}

let name = form.get("name") ?? invalid("name")
```

`never` is written as the result of a function or of a function type
(`fn(String) -> never`) and nowhere else (`NK1390`). The body does not reach
its end: its last statement is a `throw`, a `panic(…)`, a call of another
`never` function, a `while true` no `break` leaves, or an `if` with `else` or a
`match` every branch of which ends so (`NK1391`). It has no `return`
(`NK1392`). A `never` function may still fail, which its `throws` says, and may
pause ([ADR-never-v1](adr/adr-never-v1.md)).

**Propagation happens on its own, and nothing marks it.** A call that can fail
stands inside a function that declares `throws`. There is no operator and no
sigil:

```nika
fn load() -> Config throws {
    let text = fetch_config()   // if it fails, `load` fails
    return parse(text)
}
```

Four things leave the control flow of a program without the line showing it: a
call may **pause** (8.1), a block's end may **pause and fail** (6.4), a call may
**fail** (here), and a loop's step may fail.

**The declaration is required.** A call that can fail, in a function that does
not say `throws`, is refused with `NK2605`:

```text
error[NK2605]: This function can fail, because `liest` can fail.
  --> app.nika:2:23
   |
 2 | fn ruft() -> String { return liest() }
   |                       ^^^^^^^^^^^^^^
   |
   = note: `liest` can fail with `io::IoError`.
   = note: A call that can fail looks like any other call, so its failure passes straight through this function unless you handle it.
   = help: Add `throws` to `ruft`, or handle it at the call: `… catch { … }`.
```

for `fn liest() -> String throws { return fs::read_to_string("x.txt", fs::Root::Anywhere) }` one
line above. The shape is Appendix C.4's: the statement is underlined, the
first note says what the call can fail with, as the ledger the call was
resolved against records it (13.5), and the help names the two ways out.

**Handling: `catch`.** The block supplies the replacement value, or it leaves
the function.

```nika
let config = load() catch {
    eprintln(f"{error}")
    return                                // leaves the function
}

let port = read_port() catch { 8080 }     // replacement value
```

Inside the block the error is named **`error`**. A handler that passes the
error on writes `throw error`. A `catch` over an expression that cannot fail
is refused (`NK1134`): the expression is the value, and the handler goes.

The `catch` has the type of the value it guards, or that type with `?` where
the block hands back `null`: `config` above is what `load()` hands back, and a
member of it is reached as on that value. A `null` from the block widens a `T`
to `T?`, the way a `??` fallback or an `if` arm with `null` widens (3.5); a `T`
that is already `T?` stays `T?`, there is no `T??`. A block that hands back a
value of another type is refused (`NK1103`).

```nika
let port = read_port() catch { null }                // i64?
match parse(line) catch { null } {
    v => use(v)
    null => {}
}
let fine = (parse(line) catch { null }) != null      // bool
```

**Telling failures apart.** `error` is the sum of the errors that can arrive at
this point, as the compiler inferred them. A handler tells them apart with the
patterns of 3.4, where a path with `::` names a variant:

```nika
let config = load() catch {
    match error {
        ConfigError::NotFound(p) => Config::default()
        ConfigError::BadSyntax { line, .. } => {
            eprintln(f"config broken at line {line}")
            return
        }
        else => throw error
    }
}
```

A `match` over `error` is **complete when it names every type that can arrive**: each variant of it, or the type by a bare name. A fatal type need not be named, since it passes on unless named. Where the set holds something the compiler cannot name - a call into code no ledger describes - the `match` needs `else` (`NK1151`). Outside a `match`, such an `error` is known by what every member has: `Error`'s methods, `f"{error}"` and `throw error`. What only one member has is reached through the `match`. A library's error type arrives as that type: a function that reads
a file hands its failure on as an `io::IoError`. No `throw` in the program
raised it, so it has no site, and `error.full()` says so; the failures that
joined it travel with it through every caller that hands it on.

**Where code handed in decides what arrives, an arm writes its error's type
arguments** ([ADR-generic-enums-v1](adr/adr-generic-enums-v1.md) D9):
`Mode[E]::Back(_)`, `Slow[E] { n }`, or `Slow[E]` for the whole type. The arm
takes that type and no other, so with `E` bound to `i64` a `Mode[String]` goes
to `else`; the bare name is refused there (`NK2737`).

```nika
pub enum Mode[E] { Back(E), Cut(E) }

impl[E] Error for Mode[E] {
    fn message(self) -> String { return "no match" }
}

pub struct In { at: i64 }

pub fn alternative[O, E](mut input: In, rule: fn(mut input: In) -> O sync throws) -> O? sync throws {
    let start = input.at
    return rule(input) catch {
        match error {
            Mode[E]::Back(_) => {
                input.at = start
                null
            }
            else => throw error
        }
    }
}
```

Where the compiler knows the set, the bare name stays and its arguments come
from the set; one written with arguments is that member alone.

**A `catch` block that begins with an arm is that `match`** ([ADR-catch-1](adr/adr-catch-1.md)):
`f() catch { regex::Error => { … } else => throw error }` means `f() catch {
match error { regex::Error => { … } else => throw error } }`, under the same
rules - patterns, a type by its name, completeness (`NK1151`), a fatal error
taken only by name - and its value is the arm's. A block holds statements or
arms, never both; a block of statements is a handler as above.

**Fatal errors.** An error type is fatal where `impl Fatal for T` says so,
beside its `impl Error for T`. `Fatal` has no methods.

```nika
enum Abort { Now(String) }
impl Error for Abort { fn message(self) -> String { return "aborted" } }
impl Fatal for Abort {}
```

A `catch` takes a fatal error only in a `match` arm over `error` whose pattern
names a variant of its type. A handler without such an arm, an `else` arm, a
bare name and `throw error` do not take it: it passes the `catch` as if no
`catch` stood there, the handler does not run, and the error leaves the
function, which declares `throws` (`NK2605` otherwise).

```nika
let n = run() catch { 0 }                    // an `Abort` passes on
let m = run() catch {
    match error {
        Abort::Now(why) => {
            eprintln(why)
            1
        }
        else => 0                            // not for `Abort`
    }
}
```

A call through a bound (4.7) runs an implementation the function does not
name, and the rule holds there too: what passes is every fatal error the
trait's implementations in the package throw.

`process::exit(code)` throws `process::Exit(code)`, which is fatal
(Part III 17.1). At the end of `main` it ends the program with `code`; every
other error that leaves `main` ends it with `1` (Part III A.2).

**When a set grows.** The variants of an error type and the set of error types
arriving at a `catch` are both closed: a `match` that names all of them is
complete, and a new one makes it incomplete. When a callee gains a failure, a
`match` that named every type without `else` is refused (`NK1151`), and the
message names the new type and the call that brings it in. A handler with
`else`, or one that does not match on `error`, takes the new error as it takes
everything, and **is named once in the build output** (`NK2402`, given at the
call inside the handler). Under `--locked` the build fails until the ledger is
regenerated and committed. The author of a `pub` function whose set grows is
warned (`NK2404`): callers that name every type will stop building.

**Every error carries its site and its chain.** The **site** is where the error
was raised. The chain holds every error that joined on the way: a cleanup that
failed while the stack was unwinding is attached to the original as a
*secondary* error rather than replacing it (6.4), and so are the failures of
tasks nobody read when their group ends (8.1.2). The joined errors are kept in the order they
joined, each with its own site, and a log, an uncaught failure and
`nikaia explain` show them under the first. They are a diagnostic, not a value:
a program does not read them, and `throw error` hands them on. A `catch`
catches one error and chooses by its type. The site costs nothing at run time:
the compiler writes it into the binary as text.

**An error that crosses an `async` boundary carries where it crossed.** Beside
its site (where it was **raised**), it records where the child was
**started** (the `async` form) and where the error **arrived** (the wait
point or the `join`, 8.1.2). A chain of bindings gives one started and arrived pair per
crossing, in order, and each `secondary` error carries its own. Like the site,
both are text the compiler writes into the binary, and nothing is recorded
where nothing fails. The long form shows them as lines under the message:

```text
raised   at fetch.nika:12:9
started  at main.nika:4:5
arrived  at main.nika:9:5
```

**A stack trace is not carried.** `NIKAIA_TRACE=1` asks for one; without it
there is none, and the long form says so. Under it, the trace of an error that
crossed an `async` boundary is the child's trace, a line
`── started at <site> ──`, and the trace of the code that waited, for each
crossing.

**Printing it: short is the default.**

```nika
eprintln(f"{error}")           // the message, and nothing else
eprintln(f"{error.full()}")    // the site, the chain, and a trace if one was captured
```

`{error}` is the message the author wrote. A failed HTTP handler answers with a
generic 500 and logs the rest.

> The form you type without thinking is the one you may show a stranger.

`full()` is an ordinary call: a hole holds an expression (2.5), and a method
call is one.

Every error knows the **site that raised it** and has a short form of it a
person can read out. `nikaia explain NK-2C7` leads from `(NK-2C7)` to the line
that threw it, with no log file, also when the working tree has moved on.

**A call the language performs can fail.** Two places perform a call user code
did not write: the end of a block, where a resource is cleaned up (6.4), and a
loop's step over a fallible stream (`NK2701`). In both the enclosing function
declares `throws`, and the compiler names the resource or the loop.

**It is one rule with two codes.** Where a call can fail, written by user code
or performed by the language, the failure fails the enclosing function, the
function declares `throws`, and the compiler names the call that is the
reason. `NK2605` is the written call and the cleanup at a closing brace, which
the message names as the cleanup of the value; `NK2701` is the loop's step.

### 7.2. Unrecoverable Errors (`panic`)
An unrecoverable error is a logic bug, such as reading the tenth item of a
list of five. A panic in a task ends that task, and the program goes on; a panic
in `main` ends the program (Part III A.2). Where the machine cannot unwind, the
process ends.

**The Panic Hook (`std::panic::on_panic`)**
An abort runs no normal cleanup. Before the process dies, or before the crashed
task is isolated where the program survives, the runtime calls one registered
function: the **panic hook**. It is the place for a crash dump, a crash report,
or flushing a diagnostics log.

```nika
use std::panic

fn main() {
    // Global, one per application. Set it early.
    // The hook may not pause — mid-panic there is nothing to pause on — and
    // that promise is on `on_panic`'s parameter type, not on the lambda:
    // a lambda carries no promise of its own.
    panic::on_panic fn(info) {
        // 'info' carries: message, file/line, and the stack trace.
        // Pattern: open crash resources at startup, only WRITE here.
        crash_log.write_report(info)
    }

    run_app()
}
```

The rules:
* **Global, application-only.** There is exactly one hook per program, set by
  the application. A library that calls `on_panic` is refused with `NK2604`. A
  crash-reporting library exports a function that the application's hook
  calls.
* **It runs on every panic, on every target**: before the trap where the
  machine traps, before the task is poisoned where it unwinds. A supervisor
  (Part II, 12.8) receives its crash information from the same `info`.
* **The hook may block, briefly.** Where the program keeps running, the hook
  stays short and hands heavy reporting to something started earlier.
* **Diagnosis, not cleanup.** The hook does not flush buffered files or finish
  transactions. If the hook itself panics, the process aborts immediately.

**The hook may not pause.** That promise is on `on_panic`'s parameter type, not
on the lambda; a lambda carries no promise of its own (5.3).

---

## Chapter 8: Concurrency (Doing things at the same time)

A program performs several tasks concurrently at every number of workers,
such as waiting for a download while answering input. The
mechanism is the **pause** (8.1).

### 8.1. Pausing Without Marking Functions
A function that performs I/O, such as reading a file or downloading a URL,
**pauses** without blocking the program. There is no `await` keyword.

Within one task, the order is the written order: `let a = fs::read("x", root)`
pauses, and the line after it does not run until `a` is there. What runs
meanwhile is some *other* task; a pause never starts one. A task exists only
where the program starts one: with `async` (8.1.2), as an element of a
`par_iter` chain (Part II 12.6), as a statement of `async(race) { … }` (Part II 12.4), or under a
supervisor or a server. Where the program waits for one - the first use of its
value, `h.join()`, its group's end - is where two tasks meet again. The marker
for waiting stands where something branches, and nowhere else.

### 8.1.1. Statement Order Is the Written Order

Two statements run in the order they are written, whether or not they touch
anything in common. No analysis stands between the source and the schedule. A
program that wants two things to run together says so (8.1.2).

**The parts of an expression run in the order they are written, too**, from
left to right, and before what is done with them
([ADR-body-steps-v1](adr/adr-body-steps-v1.md) D1): the two sides of an
operator, what stands before the `.` of a method and then the arguments, the
elements of a list, the fields of a struct as the program writes them. In
`f() * g()` first `f` runs, then `g`, then the product is made. The right side
of `&&`, `||` and `??` runs only where the left side has not decided (3.5),
and the target of an assignment is reached last (2.1).

The compiler may write a statement that assigns to a place before the `if`s
directly in front of it where no program can tell: none of those `if`s reads
or writes that place, the statement reads nothing they write, neither side
calls a function that is not pure, does input or output, pauses, locks or
spawns, neither side can stop the program, and the `if`s hold only such
assignments and `if`s, nothing that leaves. It does so in every build
([ADR-379](adr/adr-379.md)).

### 8.1.2. Running Work Beside the Code After It: `async`

**What a task is.** Every task is started in a **group** and lives at most as
long as the group. A **child task**'s group is a block or a call; a **free
task**'s group is the process (8.2). A task borrows what outlives its group and
takes what does not: a child task borrows what was bound outside its group, a
free task takes everything it uses (8.3). Every task allocates from a memory
block of its own (Part II, Chapter 12), and ends in one of four ways: with a
value, a failure, a crash (`task::Crashed`) or a full block
(`task::OverBudget`). That end goes to its group's receiver. Each form that
starts tasks states only its group's policy:

| Form | Its group | Policy |
| :--- | :--- | :--- |
| `async` (here) | the enclosing `async { }` or block | wait for all, keep every failure |
| `par_iter` (Part II 12.6) | the call | per element: results in input order, every failure kept |
| `async(race)` (Part II 12.4) | the block | the first to end wins, or the first value with `task::Race::FirstOk`; the rest are cancelled |
| `supervisor::run` (Part II 12.8) | the call | restart by strategy and policy |
| `serve` (Part III) | the server | one per connection, by admission |
| `async(detached)` (8.2) | the process | nobody waits but `main`'s end; a bound handle is the receiver |

**`async` starts a task.** It is a prefix of an expression: it stands on the
right of a `=`, as an argument, as an operand, or as an expression statement,
and never before a `let`, a loop or a function's declaration (`NK2115`):
whether a function pauses is inferred (8.1). The task runs beside the code after
its start, its **window**, and is waited for at its **wait point**. There is no
`await`.

```nika
let user = async db::load_user(id)
let rights = async db::load_rights(id)
let prefs = cache::load_prefs(id)      // runs while both loads are in flight
render(user, rights, prefs)            // waits for both first
```

**The value form, `async e`,** starts `e` at once and hands back its value, waited
for where the value is first needed:

* **A binding**, `let x = async e`: just before the first statement of the
  binding's block that names `x` anywhere in it: in a nested block, a loop, a
  branch whether or not it is taken, a lambda. A binding nothing names is
  waited for at the end of its group. The binding takes the patterns and the
  written type a `let` takes (2.1); the first statement naming any of its names
  waits.
* **An argument**: before the call that receives it. `f(async g(), async h())`
  runs `g` and `h` beside each other and calls `f` when both are done;
  `f(async g(), h())` runs `g` while `h()` computes on the main line.
* **An operand**: before the operation, `let t = async a() + async b()`.
* **A tuple**: `let (a, b) = (async g(), async h())` runs both.

The callee never sees a pending value: `f` is handed a plain `T`, so no
function's signature says whether its arguments were computed beside it. The
value form has no handle and cannot be cancelled. Tasks start in the written
order, left to right.

**A task with nothing beside it is refused** (`NK2110`): `f(async g())` with no
other argument computed beside it, a binding named in the very next statement,
an `async` statement that ends its group. The help removes the word.

**The handle forms.** An option after the word hands back a handle instead of
the value.

* **`async(handle) fn { … }`** starts at once and hands back a
  `task::ChildHandle[T]`, bound to the group. It borrows and needs no `Send` and
  no heap: it points at the task's slot in its group. It has `join()`,
  `join(within: d)` (8.2) and `cancel()`, which take it, and no `detach()`. A child handle that leaves its
  group - returned past it, stored in a value that outlives it - is refused
  (`NK2122`). One neither joined nor cancelled is waited for at its group's end,
  and its failure goes to the group as an unread failure does.
* **`async(deferred) fn { … }`** hands back a child handle whose task does not
  run until `h.start()`. A deferred handle not started or cancelled on some
  path, or started twice, is refused (`NK2121`), as is `start()` on a handle
  that is not deferred. `start()` changes the handle, so it is bound with
  `let mut`; `cancel()` takes it. Its window begins at `start()`.
* **`async(detached) fn { … }`** starts a free task and hands back a
  `TaskHandle[T]` (8.2). `detached` and `deferred` combine,
  `async(detached, deferred) fn { … }`.

**A task of several steps is a lambda.** `let x = async fn { … }`, `async fn {
… }` and the handle forms run the lambda's body as the task (5.3): `return` in
it ends the task with its value. A lambda that names an argument is refused
(`NK2103`): a task is handed nothing.

**`async e` as a statement** starts a task whose value nobody reads; a value it
hands back is dropped. It is waited for at the end of its group.
**`async xs.par_iter() … .collect()`** is one task that runs the whole chain
(Part II 12.6) beside the code after it.

**`async { … }` is a group**: its statements run in order, as any block's, and
its `}` waits for every task started inside it. Its value is its last
expression's, once every task has ended. An `async { }` that starts no task is
refused (`NK2111`).

**The group.** A child task belongs to the innermost `async { }` around it in the
same function, branches between them included; where there is none, to the
innermost block that holds the `async` form. **A statement `async e` inside a
loop's body starts one task per pass** into the group around the loop: the
innermost `async { }` around it in the same function, else the block that holds
the outermost loop, never the loop's body; an `async { }` in a loop's body is a
group per pass (Part II 12.7, [ADR-async-v7](adr/adr-async-v7.md) D49). The
value form, `async(handle)` and `async(deferred)` inside a loop's body are
refused (`NK2120`), and the help writes `xs.par_iter().for_each fn(x) { … }`. A
free task, `async(detached)`, is not counted: its group is the process (8.2), so
it may stand in a loop's body ([ADR-async-v7](adr/adr-async-v7.md) D42). A
lambda's body is a function of its own (5.3), so a lambda written in a loop may
hold one. What was bound inside the group, in a block that ends before the
group does, the task takes with it as a free task does (8.3). A `break`,
`continue` or `return` that would leave a task is `NK1132`.

**A task and the code beside it meet on nothing, and the compiler checks it.**
A bound task is checked against every statement of its window, other tasks'
starts included; the tasks of one call's arguments and of one operation's
operands are checked against each other and against what is computed beside
them on the main line. A pair that meets on a resource is refused with
`NK2104`, and the message names the resource: two tasks that both write a file
with `write` are refused. A binding that the window changes - a `mut` method, an
assignment, a `mut` argument - while a task names it is refused the same way,
naming the binding. Two reads meet on nothing. A pause touches nothing: a task
that waits (`time::sleep`, `task::yield`, any call that pauses) is checked like
any other, since whether a call pauses is its missing `sync` line, never its
touch set ([ADR-async-v7](adr/adr-async-v7.md) D46). A task this compiler cannot
account for is not refused (Part III C.4), and is warned with `NK2127`, naming
the call whose touches nothing describes. `--overlaps` reports each task, its
window, its wait point and its group.

**Where the order cannot change the meaning, the pair is accepted, and the
order is open** ([ADR-races-v1](adr/adr-races-v1.md)):

* **Whole lines.** `println` and `eprintln` write a line as one piece, so two
  tasks that print lines to the same stream meet on nothing; their lines come
  in any order. A file written only with `line` on a handle opened with
  `append: true` is the same. `print`, `eprint`, a file's `write` and any other
  write meet as before.
* **Updates that commute.** Two `update` calls on one `SharedMut` whose
  bodies are each `v += k` or `v -= k`, each `v = max(v, k)`, each
  `v = min(v, k)`, or each `v.insert(x)` on a set, give the same value in either
  order; the compiler checks the form, and accepts them. A `get`, an `access`
  or any other update beside them meets as before.
* **A resource that says so.** A value made with `SharedMut::any_order(v)`
  instead of `SharedMut(v)` may be updated from tasks in any order; a read
  beside the updates still meets.

```nika
let hits = SharedMut(0)
async {
    async fn {
        println("a started")
        hits.update fn(mut v) { v += 1 }
    }
    async fn {
        println("b started")
        hits.update fn(mut v) { v += 1 }
    }
}                                 // the lines in either order
println(f"{hits.get()} hits")     // after the group: always "2 hits"
```

A program whose order matters writes it: the tasks return their results and
the main line prints them after their group ends, and `NK2104` proves that nothing
else writes beside them. `nikaia build --races` lists every place a task and
its window meet, for every kind of resource, with what was decided there, and
the manifest's `[races]` table makes the accepted pairs of a kind a warning or
a refusal again (Part III 13.3, 14.1).

**A pending binding named in another task is waited for in that task.**

```nika
let a = async load(id)
let b = async enrich(a)                // b's task waits for a
show(b)
```

`b`'s task reads `a` beside a main line that reads it too; the main line
waits for `a` where it first names it. Where `b`'s task takes `a` by value,
`a` is handed over where `b` starts, and a later mention of `a` is `NK2105`.
Two tasks that read `a` read the one value. Where `a` fails, the first
mention of it in written order receives the failure, and every other task that
waits for `a` is cancelled. A later read of such a cancelled task, or of `a`
itself once that mention received its failure, throws `task::Abandoned`, which
names `a`'s failure as its cause and is not that failure again
([ADR-async-v7](adr/adr-async-v7.md) D41, D43).

**Options.** `async(limit: n, within: d, admission: s)` stands before `{` and
before the task's expression; options and the handle options are written in
one list, without a positional zone.

* **`limit: i64`** on an `async { }`: at most `n` of its tasks at once; the
  others wait, unstarted, in written order. A task is under every `limit`
  around it. Below `1` it panics, naming the option. A form that starts one
  task does not take it (`NK2112`). `limit: 1` written as the literal runs the
  tasks one at a time, in order, and they are not checked against each other.
* **`within: time::Duration`**: a deadline counted from where the form
  starts, on every form, value or handle. When it runs out, its tasks still
  running are cancelled, and `task::TimedOut` arrives where the value is first
  needed or at the join; for a statement form and a group, at the group's end.
  It is a failure and meets the handlers below, the fallback included:
  `async(within: 5.seconds()) http::get(url) catch { Page::empty() }` gives
  `Page::empty()` when the deadline runs out. A limit on one wait is `join`'s
  option, not the task's (8.2).
* **`admission: task::Admission`**: who decides when the next task starts
  (Part II, Chapter 12).

**Admission.** A child task starts only where its block fits the budget of the
task that runs the group and a descriptor is free; otherwise it waits,
unstarted, until a sibling ends. `limit:` caps on top of that. At the system's
ceiling of descriptors a task waits; it never fails for it.

**Cancelling is through a handle only.** `h.cancel()` stops the task at its
current pause; its values are torn down and its outcome, a failure included,
is dropped. It takes the handle. The group's end waits until a cancelled child
task has stopped, its cleanups included. A value form cannot be cancelled; a
program that may want to writes `async(handle) fn { e }`. `within:` cancels by
itself.

**A failure is held until it arrives, and the same handlers meet it in every
form, in this order.**

```nika
let page = async http::get(url) catch { Page::empty() }   // the fallback
let h = async(handle) fn { crawl(site) } catch { [] }     // a handle's fallback
let found = h.join() catch { [] }                          // a catch where it arrives
```

1. **In the task.** A `catch` inside the task's expression or lambda is the
   task's own and runs at once, when the task fails.
2. **Where it arrives, for a handle.** Otherwise a handle's failure is held,
   and nothing runs for it until it arrives at `h.join()`; a `catch` that
   encloses the join handles it. A value form's failure has no such place: it
   is waited for before the whole statement that first names it (above), so a
   `catch` inside that statement does not enclose the wait. Its handlers are
   the task's own `catch` and the fallback.
3. **The fallback.** Otherwise the `catch` written directly after the `async`
   expression runs, the last handler before the receiver: for the value form
   at the wait point, its value becoming the value; for a handle inside the
   join, its value becoming the join's; for a detached task nobody joins, in
   the task itself when it fails.
4. **The receiver.** Otherwise the failure leaves from the wait point or the
   join as a thrown error does, or, read by nobody, it is the group's at its
   end (below); a detached task's goes to standard error (8.2).

A cancellation the program asks for, `h.cancel()` or a `select` arm that loses,
is not a failure and runs no fallback. `task::OverBudget` is one and runs it,
and so is `task::TimedOut` from a deadline (`within:` above). The
`task::TimedOut` of a `join(within:)` whose own limit ran out is the join's
error, not the task's: it meets a `catch` around the join, and no fallback runs
for it (8.2). A handle a `join` took is used up: a later use is `NK2105`.
The function throws what the fallback throws, or the task's whole set where
there is no fallback.

**A failure nobody read is thrown at the end of the group.** It is a failure
of a statement form, of a binding nothing names, of one whose mention did
not run, or of a child handle nobody joined; a fallback runs for it there.
Where the group ends normally (its last statement, a `return`, a `break`), the
first such failure in written order is thrown, and the others travel as its
`secondary` list, in written order. Where a failure leaves the group, the
group waits for every task, and that failure leads; the unread failures are
its `secondary` list, in written order. Leaving a group waits for its tasks
and cancels none.

**A task that panics cancels its siblings**, and the group throws
`task::Crashed` where it ends. That is a failure only where a task of the group can panic: a
task whose body has no panic site, and calls nothing that can panic, adds no
failure, so nothing is asked of the code around it; one that can panic makes
the form throw `task::Crashed`, which is caught or declared with `throws` as
any failure is ([ADR-async-v7](adr/adr-async-v7.md) D35). A crash that the
task's own fallback takes is handled there and cancels no sibling (D36). The
siblings a crash cancels are those still running or not yet started when it
arrives; which those are, and what they did before, depends on timing (D47). A task whose memory block is full ends with
`task::OverBudget` (Part II, Chapter 12) and fails only itself.

**A body that holds an `async` form pauses**, so it is not `sync`, whatever
its tasks do (Part II, 12.1). At more than one worker (`user-pool`, 1.2), a task that
never pauses runs on the pool beside the main line: from its start where
its captured values can be copied, moved or shared with it for its run, or
where the main line does not pause before its value is first needed;
otherwise from the start of the part of the main line that needs its value.
Where its value is first needed, the group's thread waits for it. At one
worker, it runs when the main line next pauses or waits, so that the pausing tasks
written before that point are started first. A child task that pauses is run by its group, on the group's
thread, and is never handed to the runtime. An `async` form inside an open lock
is refused (`NK2203`).

**The meaning is the same at every number of workers; the duration
differs.** That holds for every end the program reads: a value, a failure, a
crash a fallback takes. After a crash nobody takes, the group still ends with
`task::Crashed`, but how far its siblings got is not fixed
([ADR-async-v7](adr/adr-async-v7.md) D47). At one worker, a task that computes still overlaps with another
task's *waiting*, because the waiting is not user code. Computation beside I/O
overlaps at every number; computation beside computation overlaps only at more
than one worker (1.2).

### 8.2. Free Tasks: `async(detached)`
`async(detached)` starts a **free task**: its group is the process, so it may
keep running after the function that started it has ended. It takes a lambda
holding the code to run: the one lambda form (5.3), whose body is a block
whether it holds one line or several.

```nika
async(detached) fn { println("I am running in the background!") }
```

A free task does not end the program. An error that arrives in a task ends the task, `process::Exit` (7.1) included, and every such error has a receiver ([ADR-346](adr/adr-346.md)):

* **An `async(detached)` whose result is not bound is detached:** nobody waits for it. If it ends with an error that its fallback (8.1.2) does not handle, the error is printed on standard error in the long form of an uncaught error; a fatal one (7.1) also replaces the exit status, at the end of `main` and not earlier, the first one counting (Part III A.2).
* **A bound handle is used up before it leaves its scope.** `let h = async(detached) fn { … }` binds a `TaskHandle[T]`, and on every path out of the scope it is taken by `h.join()`, `h.join(within: d)` (below), `h.detach()` or `h.cancel()`, or handed on: returned, stored in a field or a container, or passed to a function. A handle taken in only one branch is not taken; otherwise `NK2109`. A call that fails before the handle is taken is not refused: where its error leaves the scope, the task is detached.
* **`h.join()` throws what the task's body throws**, beside `task::Crashed` for a task that panicked and `task::OverBudget` for one whose block was full, and takes the ordinary way: a `catch`, or `throws` on the joiner. A fatal error nobody catches reaches `main` and sets the exit status there.
* **`h.join(within: d)` limits this wait to `d`, counted from the call.** When `d` runs out, `join` throws `task::TimedOut`, the task keeps running, and the handle stays live: it can be joined again, cancelled or detached. With **`on_timeout: task::OnTimeout::Cancel`** (`task::OnTimeout` is `Keep | Cancel`, `Keep` by default), the task is cancelled as `cancel()` cancels it, its cleanups run, the call throws `task::TimedOut`, and the handle is used up. The task's own `within:` (8.1.2) also ends in `task::TimedOut` at the join.
* **A `join(within:)` without `on_timeout: task::OnTimeout::Cancel` takes the handle only where it does not time out.** On the path where it throws `task::TimedOut`, the handle is still live and must be taken on every path out of the handler: in a `match error` arm for `task::TimedOut`, in an `else` or binding arm that can match it, and in the whole handler where it does not match on the error; otherwise `NK2109`. With `on_timeout: task::OnTimeout::Cancel` it is taken on both paths. A child handle (8.1.2) left live is waited for at its group's end.
* **`h.detach()`** makes a bound handle's task detached, as an unbound one is.
* **`async(detached, deferred) fn { … }`** does not run until `h.start()`, as a deferred child task does (8.1.2).

```nika
let h = async(detached) fn { fetch(url) }
let page = h.join(within: 5.seconds()) catch {
    match error {
        task::TimedOut => { h.cancel(); "" }   // the handle is still live here
        else => throw error
    }
}
let m = async(detached) fn { fetch(mirror) }
let copy = m.join(within: 5.seconds(), on_timeout: task::OnTimeout::Cancel) catch { "" }
async(detached) fn { log_forever() }  // detached
let w = async(detached) fn { watch() }
w.detach()                            // detached as well
```

### 8.3. Data Ownership in Free Tasks (Implicit Move)
A free task may keep running after the function that started it has
finished, so it does not borrow. Under the contextual capture rules (5.4),
`async(detached)` is a **detached context**: a variable used inside the task is
**moved** into it. There is no `move` keyword.

```nika
let message = "Hello"

// 'message' is implicitly moved into the task (detached)
async(detached) fn { println(message) }

// Compiler Error: 'message' now belongs to the task.
// println(message)
```

**The type of the value decides between two cases.** For **ordinary data** (a
string, a number, a struct or collection of those) a move is a move. A handle
on a `Shared[T]` is **duplicated** rather than moved (6.2), so the name outside
the task keeps working. `message` here is a string, so the rest of this
section is the **data** case.

A program that needs the value afterwards clones it **before** the task is
built and gives the task the copy. A `.clone()` inside the body clones the
task's own copy and leaves nothing for the parent.

```nika
let message = "Hello"
let copy = message.clone()   // made here, while `message` is still ours
async(detached) fn { println(copy) }   // the copy is what moves into the task
println(message)             // OK: `message` never left
```

Data moved into a task and used again afterwards is refused with `NK2101`:

```text
error[NK2101]: You're using `message` after a background task took it.
  --> main.nika:4:5
   |
 4 |     println(message)
   |     ^
   |
   = note: A task started with `async(detached)` may outlive this function, so it takes the variables it uses with it. `message` is a `String`, so it went to the task.
   = note: Numbers, `bool`s, views and `Shared[T]` handles aren't taken: they're copied.
   = help: Make a copy before starting the task and give the task the copy: `let copy = message.clone()`, then use `copy` inside the task.
```

**`NK2101` belongs to the data case only.** A handle on a `Shared[T]` used again
after the task is built is not refused, and no `.clone()` is written.

`NK2101` is raised only where the type is known and a move takes the value
away. A number, a `bool`, a `scalar` and a **view** are copied, so
`let message = "Hello"` is not this case and `let message: String = "Hello"`
is. An **assignment** between the task and the later use clears it. The form
above is the one spelling of a free task, the trailing lambda of 5.3. A lambda
that **names** an argument is refused with `NK2103`: a task is handed nothing.

**A task means the same thing at every number of workers.** At more than one
a task goes to a pool of futures over the `user-pool` worker count and runs on
a thread of its own; at one every task interleaves on the program's own thread
(Part II 11.2). Its future must be able to cross a thread either way, since
the check does not read the number.

### 8.4. The Runtime Sidecar Model
At one worker (`user-pool = 1`), user code runs on one thread. The runtime
uses a **hidden sidecar** to carry out heavy I/O without blocking that thread.

* **Separation of concerns:** user code runs exclusively on the main thread
  (the event loop). A heavy operation, such as an SQLite query, is offloaded to
  a runtime sidecar: a background thread on a native target, a Web Worker on
  WebAssembly.
* **Safety guarantee:** data is exchanged by message passing (ownership
  transfer). User code never accesses the sidecar's memory, so a **race
  condition** remains impossible.
* **Non-blocking:** a database call is a pause point. The main loop never
  stalls waiting for disk I/O.

**The runtime starts before the first statement of user code**, with one I/O
thread always; the pool for user code starts at the first spawn that needs it,
and never at one worker. What
runs on the I/O thread is `std`'s own code and nothing else: the boundary is a
closed list of operations, not a queue of closures. A file read is handed to
the **kernel** where the machine can complete it. A file operation is a
*slot*, on the ring or in an I/O worker's reply; asking whether it has finished
never blocks, so the main loop runs whatever else is ready and parks in the I/O
only when nothing is.

---

## Chapter 9: Project Organization and Visibility

### 9.1. Packages and Files
**A package is a directory.** The files in it see one another with no `use` at
all: they share one namespace, and a name declared in any of them can be written
in any other.

```nika
// file: src/parse.nika      (the same package as src/main.nika)
pub struct Row { pub id: i64 }

fn helper() -> i64 { return 41 }
```

```nika
// file: src/main.nika
fn main() throws {
    let r = Row { id: helper() + 1 }   // no `use`, and no prefix
    println(f"{r.id}")
}
```

Two files of one package may **not** declare the same name. A `use` naming a
file of the same package is refused.

**A package reaches another package by its name.** `use http` makes the package
`http` reachable and does nothing else. Every name from it is written with its
prefix, at every use. A package is depended on in `[dependencies]` (Part III,
13.3), and a `use` naming no dependency is refused.

```nika
use http
use request_handling as rh

fn handle(r: http::Request) -> rh::Response {
    let body: http::Body = http::read(r)
    return rh::ok(body)
}
```

The prefix falls where a name is **written**, not where a value is used:
`r.path` and `r.header("host")` carry none.

**No name is brought in**: not by a glob, not by a braced list, not one at a
time:

```text
error: `use` can't bring in single names.
  --> main.nika:1:11
   |
 1 | use http::{Request, Response}
   |           ^
   |
   = help: Write `use http`, and `http::Request` where you need it, or `use http as h` for a shorter prefix.
```

`use x as y` shortens a long prefix once, in one place.

**A prefix is introduced before it is used**: `http::Request` without
`use http` is refused. **One name per file**: two packages under the same name
in one file, by alias or by collision, are refused.

**A name denotes one thing.** A second declaration is refused with `NK1148`,
with the caret on the one that arrived. A `fn`, a `struct`, an `enum`, a
`trait` and a `grammar` declare a name. A **method** belongs to its type, so
two types may each have a `len`; a **rule** belongs to its grammar and is
reached as `Json::value`.

**A directory under `src/` that holds `.nika` files is a package of the
project**, named by its path: `src/model/` is `model`, `src/model/rows/` is
`model::rows`. It is reached with `use model` or `use model::rows` and needs no
`[dependencies]` entry; its names are written with the last segment as their
prefix, `rows::Row`. Packages of one project may use one another, in a cycle
too. Part III 13.3's `[directories]` treats a directory otherwise.

**A directory of a dependency** is reached the same way, with the dependency's
name in front: `use lib::model::rows`, then `rows::Row`. `use lib` alone reaches
the package `lib` and none of its directories. Two packages with the same last
segment are told apart with `as`: `use lib::model::rows as lib_rows`.

`use std::fs` names the standard library rather than a package. **It brings no name in either**: it names a
module and the module's items are reached through it, as a package's prefix
works. A `use` whose last segment is a **type** is refused with `NK1156`. What
needs no `use` is the list in 1.3. `HashMap` is **not** on that list: it is
`use std::collections` and `collections::HashMap`.

A diagnostic names the **package** rather than the alias: the type is
`http::Request` whatever one file calls the package. Outside a project a
`.nika` file is compiled **on its own**: a package is a directory of a project,
and a directory of loose examples is a directory of programs.

### 9.2. Visibility Rules (Privacy)
Visibility is per package.

1.  **Private to its package unless it says otherwise:**
    * A function, a struct, an enum and a `comptime` binding are visible inside
      the **package** that declares them, in every file of that directory, and
      nowhere else.
    * A struct field is the same: visible throughout the package that declares
      the struct.

2.  **The `pub` keyword:**
    * An item **another package** may use is prefixed with `pub`.
    * A field another package may reach is prefixed with `pub`.
    * A **public type may keep its fields private**; 9.3 shows the ordinary
      case.

The boundary is the package and not the file. Moving a declaration from one
file of a package to another changes no visibility.

**A package's own test programs see what the package sees**
([ADR-testing-v1](adr/adr-testing-v1.md) D14, D15): `tests/NAME.nika` of a package that `use`s
the package reaches its names that are not `pub`, by the same paths as its
public ones. Nothing else does: another package, a program outside the
package's `tests/`, and a `tests/` program of a package that depends on this
one see only `pub` names. A test reaching a name publishes nothing.

Reaching a private item or field from another package, by reading a field or
by giving one a value in a struct literal, is refused with `NK1110`, and the
message says which package keeps it:

```text
error[NK1110]: You can't use `secret` from here: it's private to `utils`.
  --> main.nika:4:5
   |
 4 |     let n = utils::secret()
   |     ^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: Everything is private to its package unless it's declared `pub`.
   = help: Write `pub fn secret` in `utils`, or use something it makes public.
```

### 9.3. Granular Control
`pub` makes an item available to every package. A private field is reached
through a constructor or a method, so a type's invariants hold outside its
package.

```nika
// file: network.nika

// Private: only usable inside its package
struct Config {
    port: i32
}

// Public: Usable by anyone
pub struct Server {
    // Private field: Can only be changed by Server methods
    config: Config,
    
    // Public field: Can be read/written by anyone
    pub name: String 
}
```

