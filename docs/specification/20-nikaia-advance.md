# Nikaia Language Specification
**Part II: Advanced Features & Metaprogramming**
**Version:** 0.0.1869 (Draft)
**Date:** 2027-01-02

---

## Chapter 10: Metaprogramming (Code that writes Code)

Metaprogramming extends the language from user code. Nikaia does not do it with text replacement, and it does not do it by writing code as data. Two mechanisms exist, and they are kept apart. A **`grammar`** reads a language the compiler does not know (10.1, 10.5). **`comptime`** reads what the compiler already knows: a type's shape (10.3). Nothing is generated behind user code.

> A piece of code can be understood by reading it, because nothing was generated behind it.

### 10.1. Parsing with `grammar` (Scannerless)
A `grammar` is a parser written declaratively. It reads a data format or a language the compiler does not know.

Nikaia grammars are **scannerless**: there is no separate tokenizer stage. A grammar consumes the raw character stream directly and tokenizes only its own body. A foreign language can therefore be embedded in a Nikaia file (10.5).

**Key features:**
*   **Commit points (`=>`)** control backtracking. Once the parser passes a commit point, it stays in that branch. A later failure is an error, not a reason to try the next alternative.
*   **Lexical and syntactic rules.** A rule whose name starts with an uppercase letter is **lexical**: no whitespace is skipped between its parts. A rule whose name starts with a lowercase letter is **syntactic**: whitespace is skipped.
*   **Typed actions (`-> { … }` after the pattern).** Each rule builds the program's own types directly. An action is a block whose value is the rule's; `return e` ends it early with the value `e`, as in a function: the rule has matched, and the parse goes on.

```nika
grammar Json {
    entry rule value -> Value =
        o:object -> { Value::Object(o) }
      | a:array  -> { Value::Array(a) }
      | s:string -> { Value::String(s) }

    // Commit point: once '{' matched, members and '}' MUST follow, or we error.
    rule object -> Object
        = "{" => members:list(pair, ",") "}"
        -> { Object { members } }

    rule pair -> Pair = key:string ":" => val:value -> { Pair { key, val } }

    // Lexical rule (uppercase): no whitespace inside a hex byte. Two hex digits
    // always fit in a `u8`, so this action cannot fail; where one can, what its
    // failure means is decided by the commit point above it.
    rule HEX -> u8 = d:hex_digit{2} -> { hex_byte(d) }
}
```

### 10.2. Dual-Mode Parsing (Static vs. Dynamic)
A grammar defined once runs at compile time and at runtime, **with the same
syntax and the same meaning**. A grammar is entered by an **ordinary call**.
Every `entry rule` in it is an entry named after the rule: `Json::value(x)`
runs the rule `value` of the grammar `Json`. One of them may be written
`main entry rule`: the one a `dsl` block runs where it names none (10.5). A rule without `entry` is the
grammar's own, and a call to it is refused. Without `pub`, a grammar is
entered only from the file that declares it; `pub grammar` offers all of its
entries to other packages at once - a rule is never `pub` on its own (ADR-grammar-syntax-v1
D6). The word in front of the binding decides
*when* the call runs.

**The separator is `::`, as it is for every other qualified name.** The dot is
for a **value's** members. `Json.value(x)` is refused with `NK1147`.
`T::fields` in 10.3 follows the same rule.

**A. Static Embedding (Compile-Time)**
In a `comptime` binding the parser runs *during the build*. Invalid input fails
the build, in the parser's own words. The result is embedded in the binary at no
runtime cost.

Three words each decide one thing. `comptime` says **when**. `asset("…")` says
**where the bytes come from**. The call says **what is done with them**.

```nika
// The compiler runs the Json grammar at build time.
// If "config.json" is malformed, the build stops.
comptime CONFIG: Json::Value = Json::value(asset("config.json"))
```

**B. Dynamic Parsing (Runtime)**
The same grammar processes user input or network data while the program runs.

```nika
fn parse_input(input: String) throws {
    let data = Json::value(input)
    println(f"Parsed: {data}")
}
```

**The `comptime` declaration.** `comptime` declares a binding whose initialiser
is evaluated while the program is built. It stands where an item stands and
inside a function body. Its type may be written or omitted. What reaches the
emitted program is the value, not the expression: `comptime LIMIT = 4 * 1024`
arrives as `const LIMIT: i32 = 4096;`. A `let` may be folded while the program
is built; a `comptime` must be. A `comptime` binding the compiler cannot
evaluate is refused with `NK1127`. It is never evaluated at run time instead.

**What an initialiser may hold:** an integer, a float, a `bool`, **text**, a **list**, an **`enum` variant**, a
**pair**, a **struct**, or a **function that captures nothing** ([ADR-http-v1](adr/adr-http-v1.md); one that captures is `NK1127`): literals, `f"… {n} …"`, arithmetic and comparisons
over them and over other constants, `+`, `==`, `.bytes.len()` and `.is_empty()` over text, `xs[i]`,
`xs[i] = …`, `xs.push(…)` and `xs.len()` over a list, a struct literal and a
field of one, an `if`, and a **call** to a function or a **method** that this
program, `std` or a dependency declares. A called body must be `sync` and must
touch nothing but the build's own parameters, as the ledger records it; a
function the ledger does not describe touches everything. For a Nikaia
dependency the build reads the entries it derives from the dependency's
sources, and refuses where they disagree with the ledger the dependency ships;
a dependency without sources runs nothing at build time. No Rust code runs at
build time but `std`'s, and no C: a function of a Rust crate or an
`extern` block is refused, and so is a function whose calls reach one. A
grammar's actions call under the same rule, its own package's functions and its
Nikaia dependencies among them. Nothing lets foreign code run while the program
is built. A callee that fails either condition is refused with
`NK1152`. `NK1127` says *not yet*; `NK1152` says *not allowed*; `NK1244`
says *it ran and stopped*.

**`comptime` marks the name.** It is not an expression: `let x = comptime f()`
does not parse, and a function is never marked. A parameter marked `comptime`,
of a function or in a type's brackets, takes an argument held to the same rule
as an initialiser (Part I 4.6, [ADR-333](adr/adr-333.md)).

**An integer `comptime` without a written type is an open number** (Part I
2.4): each use takes it in the type the use asks for, and the value is checked
against that type (`NK1116`). Two uses may ask for two types. Where no use asks,
it takes the type of its expression: a call's result type, or, for an
expression of literals alone, the first type that holds the value. A written
type, `comptime A: i64 = big(1)`, holds at every use. The body that computes the
value keeps its own types: an overflow there stops the build as it would stop
the program.

A `comptime` at item level may read one declared below it; a ring of them is
refused with `NK1168`. A `comptime` inside a function body is read in written
order, as a `let` is: one declared further down is `NK1117`. It may read an
item-level one.

**A `comptime` whose initialiser calls a function is compiled and run** on the
machine that builds, against the package's dependencies, and behaves exactly as
the same code does when the program runs: an overflow stops the build where it
would stop the program. An initialiser of literals alone is folded by the
checker. A run that stops is refused with `NK1244`, in the words the program
would print and at the line where it stopped: an index past the end, an
overflow, a `panic()`. A folded initialiser stops with the same words. An
initialiser that can **fail** is refused with `NK2605` (Part I 7.1): it runs
before the program does, so no function is there to pass the failure to, not
even one that declares `throws` around it, and a `catch` in the initialiser
handles it. The default of an option or a field is refused the same way. A
grammar the initialiser calls is the exception: input it refuses fails the
build, as above. A package's build-time code is compiled once per change and its
results are kept; an unchanged `comptime` is not run again.

**A build-time run has a step budget and a memory bound.** Each turn of a loop
and each call counts as a step, and a call into `std` counts as one; the
default budget is 10 000 000 000 steps. The bytes the run holds are counted at
each allocation, `std`'s included; the default bound is 4 GiB. Past either, the
build is refused with `NK1152`, naming the `comptime` and the call path. Both
counts are the same on every machine of one architecture. A `comptime` that
needs more raises the bound itself, at its declaration:
`comptime(steps: 50G, ram: 16Gi) TABLE = …`. Either may be left out; a name
other than `steps` or `ram` is refused (`NK1109`), and so is a bound that is
not a number the build knows, or not above 0 (`NK1102`). The call depth is
bounded as well. A run that takes more than a few seconds is reported by name
while it runs.

**What crosses from build time to run time.** A result arrives in its **view**
form: `Vec[T]` as an `Array[T]` view of data the build fixed (Part I 2.2), or as an `Array[T, N]` where the program
writes the length into the type, and `String` as a view of the program's text. A run of
`struct`s arrives as an `Array[T]` view. A value built with `push` is fixed once
it has crossed. A value that owns memory is refused by what it *is* and never by
its parse: by its **type** for a `struct`, and for an `enum` by the **variant
the value is**. `Shape::Empty` is a `const` and `Shape::Many([1, 2])` is not,
though both are a `Shape`. A `T?` crosses where `T` does: `null` is a `const`,
and any other value crosses as its `T`, so a `String?` arrives as a
view that may be missing (#1087). A value of a `std` type crosses where its ledger
entry names a `constant` (Part III 13.5): it is written as that constructor over
its parts, so `comptime T: time::Duration = 30.seconds()` is a `const`. A `std`
type without one is refused with `NK1167`. A grammar call's result crosses when it is a whole
number, a float, a `bool`, text, a list, a `struct` or an `enum` variant. A rule
that hands back a value it built into a position that views a run is refused
with `NK1179` on the action's line. A map that crosses is a **fixed** map with a
closed key set. How it is looked up is the compiler's decision.

**A map the build can see is written as a list of pairs**, and the declared type
says it is a map. There is no map literal:

```nika
comptime ROUTES: Fixed[String, i64] = [("get", 1), ("post", 2)]
```

`Fixed[String, V]` is the fixed map, a type in `std`. `ROUTES.get(k)` is a `V?`.
Keys are text; a key of any other type is refused with `NK1170`, and a key
written twice with `NK1169`. **A value may be a `struct` or an `enum` this
program declares**, and what the program reads is a **view** of the row, which
lives in the binary. `TABLE.get(k)?.field ?? …` reaches a field of one (2.3). A
list of text crosses as an array of views, `Array[String, N]`.

**Reading a file while the program is built.** A build given no allowlist reads
nothing. A file the build reads is named three times: in the source, as the
`asset("…")` literal; in an allowlist file, one path per line; and in the
invocation that puts the list in effect, `--allow-read-from-list=…`. A read
missing one of the three is refused with `NK1175`, which names the missing one.
The path may not be computed; a computed path is refused with `NK1176`. There
are no patterns. `asset("…")` yields the file's **text**, which crosses to the
program as the view of text a `const` holds; bytes that are not UTF-8 are
refused. An `asset` written outside a `comptime` is refused with `NK1177`,
naming the run-time read. The list binds the whole build, a dependency's read
included. A path stays inside the project: one with a `..` component, or an
absolute one, is refused. A list entry nothing reads is a warning at the end
of the build.

### 10.3. Generating Code from a Type's Shape
Where 10.1 reads data, this section reads **types**. A function such as
`describe` is written once and works for every struct.

**There is no macro system**: no `macro`, no code written as data, nothing
attached to a declaration. A type's shape is **ordinary data**, and a loop over
it runs while the program is built.

```nika
fn describe[T: Struct](value: T) throws {
    for field in T::fields {
        println(f"{field.name} = {field.of(value)}")
    }
}
```

**The bound makes `T::fields` exist.** `T: Struct` is an ordinary bound (4.7),
answered from the **declaration** rather than an `impl`. It says that a shape
may be asked for. A `T: Enum` has `T::variants`, the variants in declared
order. There is no builtin and no
special syntax: **reflection is reached as a member**, and `field.of(value)` is
a method on the reflected field. The separator is `::` (10.2).

A caller that passes something that is not a struct is refused with `NK1164`
**once, at the call**. What remains inside the body is per-field. A
`[T: Struct]` function whose body never writes `T::fields` is an ordinary
generic function.
Every type parameter bound by `Struct`, `Enum` or `Fn` can be walked, several
in one function, in a free function and in a method.

**The loop needs no second keyword.** `T::fields` is a list of reflected fields
known while the program is built, so a loop over it is unrolled, once per type a
call gave the function. The loop means what a loop always means: *walk these
elements*. Only the **stage** is earlier.

**The body is checked once per unrolled turn.** `field.of(value)` is a `String`
for one field and an `i32` for the next. What is emitted is one copy per type,
with no generic original: the `println` calls a program would have written by
hand, with no loop and no dispatch at run time. At build time it costs fields ×
the types actually used. An ordinary `for x in xs` over a run-time list is
checked once.

A body that is wrong for one field is wrong at one unrolled copy. The diagnostic
names the field:

```text
error: `println` cannot format a `Vec[u8]`
  --> describe.nika:3:9
     = unrolling `T::fields` for `User`, at field `avatar`
```

A reflected field answers `.name`, its name as text, `.of(value)`, what it
holds on that value, `.ty`, its type, `.doc`, the `///` lines before it as
text, `.default`, its default as a `T?`, and `.attribute(X)` and
`.attributes(X)`, its attributes of type `X` ([ADR-329](adr/adr-329.md),
[ADR-type-kinds-v1](adr/adr-type-kinds-v1.md), [ADR-331](adr/adr-331.md)). `.name`, `.ty` and
`.doc` are constants of each unrolled turn. `.doc` is empty where there is none
and where the build has no source of the type's package. A reflected variant answers `.name` and `.is(value)`,
whether the value is that variant; what a variant carries is read with a
`match`. Any other member is refused with `NK1180`. `T::fields` without a
`Struct` bound, or `T::variants` without an `Enum` bound, is refused with
`NK1171`.

**A reflected field is a `meta::Field`, and a function may take one**
([ADR-grammar-typed-read-v2](adr/adr-grammar-typed-read-v2.md) D4). `fn wire_name(f: meta::Field) ->
String?` is a build-time function over a field: its parameter is `comptime` by
its type (writing the word changes nothing), so each call is made with the
field of an unrolled turn and calls the copy made for that field
([ADR-specialization-1](adr/adr-specialization-1.md) D1), in which `f.name`,
`f.ty`, `f.attribute(X)` and the other members are what they are in the loop's
body. A field is handed over, never moved: the turn's `f` stays readable after
the call. `meta::Field` stands only as a parameter's type; as the type of a
`let`, a field, a result or an element it is `NK1320`, since a reflected field
exists only while the program is built.

**A loop over a build-time value is unrolled where `@unroll` says so** ([ADR-specialization-1](adr/adr-specialization-1.md)).
`@unroll` before a `for` makes the loop variable a build-time value in every
turn: the body is emitted once per element with the element bound, a branch on
it is decided while building, an `@unroll` over one of its parts unrolls, and it
may stand where a build-time value is required. `continue` and `break` mean what
they mean in any loop. The list must be a build-time value; one that is not is
refused with `NK1304`. A list that comes from a `comptime?` parameter (Part I
4.6) is unrolled in the copies made for known values and is an ordinary loop in
the function as written. `@unroll(up_to: N)` unrolls a list of at most `N`
elements and leaves a longer one an ordinary loop; the body is checked both
ways, and the loop variable standing where only a build-time value is allowed is
`NK1305`. A `for` without `@unroll` over anything but `T::fields` or
`T::variants` is an ordinary loop; how any loop is laid out in machine code is
not the language's. Each unrolled turn is checked with its element bound, a
message names the loop and the turn, and every turn counts against the build's
budget (`NK1152`).

**An `if` or a `match` on a value known in this copy and turn is decided while
the program is built**: only the branch taken is emitted, and the others are
checked once. Nothing asks whether a value is known: what a program computes
depends on its data, how fast it runs on the stage. `--comptime` lists each
copy made for a value, each call and the copy it calls or why it calls the
function as written, each unrolled loop with its turns or why it was not
unrolled, and the branches decided.

**A type is passed where the parameter list holds one** ([ADR-type-kinds-v1](adr/adr-type-kinds-v1.md)).
A function that describes a type needs no value of it:

```nika
fn schema[T](T) -> String {
    match T::kind {
        Text      => "\"string\"",
        List(it)  => f"[{schema(it)}]",
        Struct(s) => {
            let mut out = "{"
            for field in s::fields { out += f"\"{field.name}\": {schema(field.ty)}" }
            out + "}"
        }
    }
}

schema(CreateUser)
```

The argument is a type the call names or one the body holds: a parameter,
`field.ty`, a type a `match` arm binds. A value there, or a type where a value
belongs, is refused with `NK1230`. The function is emitted once per type, as
any shape walk is.

**In an arm of a `match` on a kind, a value of the matched type has the arm's
type** ([ADR-type-kinds-v1](adr/adr-type-kinds-v1.md) D10): in `Text` it is
text, in `Bytes` bytes, in `I64` an `i64`, in `Struct(s)` an `s`, in `List(it)` a `Vec[it]`; in
`Opaque`, `Tuple`, `Fn` and `else` it stays the parameter's type. Nothing runs
for it: the copy for a type holds only the arm it takes.

```nika
fn size[K](k: K) -> i64 sync {
    match K::kind {
        Text => k.bytes.len(),
        I64  => k,
        else => 0,
    }
}
```

**A `match` whose arms only narrow is a kind test; one that needs the type's
shape is a shape walk** ([ADR-type-kinds-v1](adr/adr-type-kinds-v1.md) D11). Where every arm
names a kind without parts (`I64`, `Text`, `Bytes`, …) or is `else`, and none
asks a member of a type, the function is written once and the arm chosen by a
test of the value's type, which an optimised build folds away. An arm that
binds a type (`List(it)`, `Struct(s)`, …), a member such as `T::fields` or
`T::name`, or a type as an argument makes it a shape walk, emitted once per
type, and so is a generic function calling one with its own type parameter.
A `pub` generic of `std` cannot be a shape walk (`NK1389`): `std` is built
before the programs that use it.

A type answers `T::kind`, its kind; `T::access`, how it is reached; `T::fields` and `T::variants`; `T::doc`,
the `///` lines before its declaration; and `T::name`, its name as the
declaration writes it. `T::kind` is a `meta::Type`, whose parts are types:

| `T` | `T::kind` |
| :--- | :--- |
| `i64`, `i32`, `u8`, `u64`, `u32`, `f64`, `bool` | `I64`, `I32`, `U8`, `U64`, `U32`, `F64`, `Bool` |
| `String`, `Bytes`, `scalar` | `Text`, `Bytes`, `Scalar` |
| `A?`, `Vec[A]`, `HashMap[K, V]` and `BTreeMap[K, V]` | `Maybe(A)`, `List(A)`, `Map(K, V)` |
| `Array[A, N]`, `(A, B, …)` | `Array(A, N)`, `Tuple(parts)`, the parts walked as `T::fields` is |
| a `struct`, an `enum` | `Struct(T)`, `Enum(T)` |
| a type whose inside the program does not see | `Opaque(T)` |

A type of `std` has the kind of what it is; it is `Opaque` only where `std`
keeps its inside its own. A type of a Rust crate and a C `opaque type` are
`Opaque`. A function type's kind is `Fn(F)`.

**A function answers its parameters** ([ADR-function-reflection-v1](adr/adr-function-reflection-v1.md) D1). A type
parameter bound by `Fn` is a function - a lambda or a named one passed as a
value - and `F::params` is its parameters in order, a list known while the
program is built, walked as `T::fields` is. A reflected parameter answers
`.name`, `.ty`, `.default` and `.attribute(X)` / `.attributes(X)`, as a field
does, and `F::result` is the result type, asked as any type is
(`F::result::name`, `match F::result::kind`). Where it is a struct,
`F::result::fields` is walked as `T::fields` is; a function that returns
anything else is refused there (`NK1171`), except inside a `Struct(…)` arm of a
`match` on `F::result::kind`. A field's type is asked the same way: inside a
`Struct(…)` arm of a `match` on `p.ty::kind`, whether the arm names the type or
not (`Struct(_)`), `p.ty::fields` is walked, and a field of another type, which
never takes the arm, is not refused there.

**A struct answers its functions** ([ADR-function-reflection-v1](adr/adr-function-reflection-v1.md) D2). Under
`[S: Struct]`, `S::functions` is a list known while the program is built, walked
as `S::fields` is: the `pub` functions with `self` in the struct's own `impl`
blocks, in declaration order. A function that is not `pub`, one without `self`
and one of a trait's `impl` are not in it. A listed function answers `.name`,
`.doc`, `.params`, its parameters after `self`, each as one of `F::params`,
`.result`, a type, asked as `f.result::kind`, `.changes` and `.attribute(X)` /
`.attributes(X)`. `f.changes` is a `bool`: `true` where the function writes to
anything but `stdout` and `stderr`, a file, a lock, a socket, or where what it
touches is not known, as for a file whose path is computed. A `comptime` in the
loop reads `f.name`, `f.changes` and `p.name`.

**A listed function is called with a lambda that gives each argument**
([ADR-function-reflection-v1](adr/adr-function-reflection-v1.md) D3):

```nika
let result = f.call(service) fn(p) { read_value[p.ty](request, p.name) }
```

`service` is a value of `S`. The lambda's body is written once per parameter,
in declaration order, and gives a value of type `p.ty`; one that gives another
type is refused with `NK1102`, naming the function and the parameter. An error
it throws ends the call before the function runs, and it is thrown where the
call stands. The result is the function's. A function that takes `mut self` or
`keep self`, or has type parameters of its own, is listed, and its `call` is
refused with `NK1180`.

A view of an `A`, a `Shared[A]` and a `SharedMut[A]` have the kind of `A`. How a value is
reached is `T::access`, a `meta::Access`: `Owned`, `Ref`, `Shared` or
`SharedMut`. `A?` is a kind, `Maybe(A)`.

**A `match` on a kind checks each arm under the kind its pattern names.** In
`Struct(s)`, `s` is a type bound by `Struct`, so `s::fields` is reached; in
`List(it)`, `it` is the element type. No arm is checked against a type it cannot
be taken for, and every arm is checked. Each type's copy holds only the arm it
takes. In an arm whose pattern names `Map(K, V)` or `List(E)`, `T()` is the
empty collection of whatever type `T` is, a `HashMap`, a `BTreeMap` or a `Vec`,
made in each copy; outside such an arm `T()` is refused with `NK1117`
([ADR-grammar-typed-read-v2](adr/adr-grammar-typed-read-v2.md) D14). A `meta::Type`
exists only while the program is built: one that would
reach the running program is refused with `NK1231`.

**An attribute says what a type does not** ([ADR-331](adr/adr-331.md)). It is a
value of an ordinary struct, written with `@` after a declaration's `///` lines
and before the declaration:

```nika
struct User {
    /// When the user was created.
    @json::Name("createdAt")
    @openapi::Example("2024-01-01T00:00:00Z")
    created_at: time::Instant,
}
```

A struct is an attribute when `@meta::Attribute(…)` marks it, naming where it
may stand: `field`, `struct`, `enum`, `variant`, `fn`, `parameter`, `trait`,
`impl`. In an attribute's arguments a variant is written by its name alone.

```nika
@meta::Attribute(field)
pub struct Name {
    pub value: String,
    pub case: Case = Case::Camel,
}
```

The arguments follow Part I 5.1: the fields without a default by position, in
declaration order, and those with one by name after `;`, as
`@json::Name("created_at"; case: snake)`. Each is a build-time value. `@` with a
struct not so marked, or before a declaration its mark does not name, is
refused with `NK1235`. An attribute stands once unless its mark says
`repeatable: true`; a second one is refused with `NK1236`.

An attribute is read as a member, with its type as the argument:
`field.attribute(json::Name)` is a `json::Name?`, and `T::attribute(X)` and a
reflected variant's `.attribute(X)` read a type's and a variant's.
`.attributes(X)` reads a repeatable one as a list, in written order. A
parameter's are read the same way, from `F::params`, and a function's from
`S::functions`. A trait's and an `impl`'s attributes are checked and carried, and
nothing reads them yet. A type's attributes, a function's and a parameter's, and
the defaults of fields and parameters are in the ledger, so a dependency's types
and functions are read as the package's own.

**A program asks where it stands** ([ADR-source-place-v1](adr/adr-source-place-v1.md)).
`meta::here()` is the place it is written at, a `meta::Place` the build fixes:

| Field | Type | Holds |
| :--- | :--- | :--- |
| `file` | `String` | the file from its package's root, `src/net/client.nika`; never an absolute path |
| `line`, `column` | `i64` | where the call begins, from 1 |
| `function` | `String` | the named function around it, a method with its type, `Client::fetch`; empty at item level |
| `module` | `String` | `net::client`; empty in the package's root |
| `package` | `String` | the package's name; empty for a file run without a manifest |

A `meta::Place` is an ordinary value, unlike a `meta::Field`: it is kept,
returned and read while the program runs, and it copies.

**As an option's whole default it is the place of the call** (Part I 5.1):

```nika
use std::meta

fn line_file(at: meta::Place = meta::here()) -> String {
    return f"Line {at.line} of file {at.file}"
}

fn main() throws {
    println(line_file())    // Line 8 of file src/main.nika
}
```

It reaches one call up; a wrapper hands its own `at` on, `line_file(at: at)`. A
default that holds `meta::here()` as a part of a larger expression is refused
with `NK1127`.

`meta::package()` is the package it is written in, a `meta::Package` with `name`
and `version` as the manifest writes them, both empty for a file run without
one. As a default it is the declaring package's.

**What cannot be read is printed.** `--comptime` (on `nikaia build` and `nikaia lower`) prints what was
unrolled, once for the program, for the types actually used, as `--overlaps`,
`--sharing`, `--tethers` and `--trust` print their own analyses. There is no
syntax for it. A function that walks a shape and is **never called** has a line
of its own.

`with` is a reserved word (Part I 2.1); `macro` and `quote` are ordinary names,
and a program may use them as names.

Capturing an *expression* as a tree is not part of the language. A query is
written in the database's own SQL and checked by the driver while the program is
built (10.5). Reflection describes types and does not capture expressions.

### 10.4. Hygiene, and Why the Question Dissolved
Nikaia has no hygiene rule. Nothing is injected from elsewhere. The loop body of
10.3 is written by the program, in place. A name bound inside that loop is bound
where it is written, as a name bound in any other block is.

### 10.5. Using DSLs (The `dsl` Keyword)
The `dsl` keyword embeds **foreign syntax** in a Nikaia file: SQL, HTML, regex, assembly. It hands a byte slice to a grammar that knows a language the compiler does not.

**The protocol:**

1.  **Explicit termination.** A DSL block ends with `} eod` ("end of DSL"). The core parser does not count braces in the body. The compiler scans ahead for the marker, skips the body, and **parses the rest of the file in parallel** while the DSL parser works.
2.  **Scannerless delegation.** The core hands the isolated byte slice to the grammar. There is no global lexer.
3.  **Hybrid binding.** A DSL author chooses per hole between a compile-time capture and a runtime parameter (below).
4.  **Subject `;` config.** Runtime parameters are *configuration*. They are passed as named arguments after the `;` (Part I 5.1).

**Hybrid Binding: immediate vs. deferred**

| Intrinsic | When it resolves | Use for |
| :--- | :--- | :--- |
| `meta::capture(id)` | compile time, from the surrounding scope | assembly operands, table names — anything meaning *this variable, here* |
| a field of the `parameters` its grammar returns | runtime, as a named argument | SQL placeholders — anything the statement should be *reusable* over |

**A statement's grammar returns a description of it** ([ADR-grammar-build-time-v1](adr/adr-grammar-build-time-v1.md) D8): its entry hands back a `meta::Statement { row, parameters }`, two `std::meta::Type`s (10.3), and the compiler writes the row type and the parameter type from them. A `meta::Type` is `Text`, `Maybe(String)` for `String?`, `List(i64)` for `Vec[i64]`, any kind whose parts the grammar can name, and `Record(fields)` for a struct the compiler writes ([ADR-type-kinds-v1](adr/adr-type-kinds-v1.md) D6-D7). A block whose entry returns a `meta::Statement` is a statement: what the program holds is the statement, never the description. A grammar names no type of the program; a block maps its rows onto one with `-> T`. A type crosses out of the grammar run as its full name. A message about a field of a type the compiler wrote names the block and the grammar that declared it, and `--comptime` prints the type of each block.

**A grammar from a package is named with its package** ([ADR-database-v2](adr/adr-database-v2.md) D20): `dsl sqlite::Sql { … } eod`, as every name from a package is (Part I 9.2), with no short form. A grammar the program declares is named bare: `dsl Json { … } eod`. A block that names a package where a grammar stands is `NK1228`. **A block over a grammar with several entries names the one it runs**, as the call does: `dsl Json::value { … } eod`, `dsl json::Json::value { … } eod`. A grammar with one entry, or one marked `main entry rule`, needs no name; several entries and no `main` is `NK1242`, naming them, and two `main` entries is `NK1243`.

**How a row's fields are named** ([ADR-database-v2](adr/adr-database-v2.md) D12, D13, D14, D22). The row is the record the grammar describes. A field whose type is a `Record` is a namespace, reached through it (`u.a.id`); a field one level down is also reached by its own name (`u.name`) where nothing else in the row answers to that name, and reading a shared short name is `NK1107`, whose help names the full paths. Deeper fields are reached only by their full path. A database driver gives each alias of the query, or its table, a namespace holding its columns, and a column named with `AS` a field of the row; a column whose name cannot be a field is refused at the query, asking for `AS`. The grammar reads the statement and the schema; it names no table, and the compiler knows records, not tables. The schema is a build-time argument of the block, `dsl sqlite::Sql(schema: APP) { … } eod`, resolved from a `comptime` value. A column the schema lacks is refused by the grammar at the query, while the program is built. The compiler does not understand SQL; the driver owns the grammar, and a vendor's database is a package.

**A block may name the struct its rows are** ([ADR-database-v2](adr/adr-database-v2.md) D15-D19): `dsl sqlite::Sql(schema: APP) -> Contact { … } eod`, and each row is a `Contact`. Columns match fields by name, never by position: a field of a scalar type matches the flat column of its name, a field of a struct type matches the namespace of its name, by the same rules. Every column needs a field (`NK1219`) and every field a column (`NK1220`); `extra_columns: true` leaves a column without a field unread, and `missing_fields: true` makes a `T?` field without a column `null`. Both are the compiler's, taken from any block with `-> T` and never handed to the grammar. A flat field whose name two tables' columns share is `NK1222`. A column that may be `NULL` goes only into a `T?` field (`NK1221`); one that cannot may go into either. A `NULL` that reaches a field that is not a `T?` while the program runs makes `execute` fail with an error naming the field, the column and its table. A field is a scalar, its `T?`, or a struct for a group; anything else is `NK1218`. These are the mapping rule of 10.8's `members[S]` with SQL's settings: the strictest, checked while building ([ADR-grammar-typed-read-v2](adr/adr-grammar-typed-read-v2.md) D9).

**Example: Embedding SQL**
SQL written in a `dsl` block is verified while the program is built, against the
schema the connection is typed by ([ADR-database-v2](adr/adr-database-v2.md)).

```nika
use sqlite                                // a driver package, not `std`

comptime APP = asset("schema.sql")        // the schema, read while building

fn query_users(min_age: i32) throws {
    let db = sqlite::open("app.db"; schema: APP)   // typed by its schema

    // 1. The driver's grammar parses this SQL while the program is built,
    //    checks it against the schema, sees ':target_age' (a parameter hole)
    //    and declares the result columns; the compiler derives the row type.
    let query = dsl sqlite::Sql(schema: APP) {
        SELECT name, email FROM users WHERE age >= :target_age
    } eod

    // 2. Subject: the connection; after the `;`, the statement's parameters
    //    (Part I 5.1). Omitting 'target_age' is a compile error.
    let users = query.execute(db; target_age: min_age)
    for u in users { println(u.email ?? "-") }
}
```

`execute` hands back a `Seq` of the derived row, so `u.email` is checked; a
statement handed a connection opened for another schema is refused at the call
([ADR-database-v2](adr/adr-database-v2.md) D7-D11). A database driver writes no `execute` of its
own: it implements `db`'s `Connection` trait, and the compiler turns each
row into the row type it derived (D8).

Every other DSL a library drives accepts its parameters with the **typed
spread**:

```nika
struct Template {}

impl Template {
    // Subject: self (the parsed block) ; Config: the DSL's parameters
    pub fn prepare(self; ...args: Self::dsl) -> Self::dsl {
        return args
    }
}
```

`Self::dsl` is the constraint that ties these named arguments to this grammar. The compiler monomorphizes `args` per DSL string and allocates it on the stack. There is no heap traffic per call.

**What the call site is checked against.** The statement's parameters are read
out of the body as written. A call that omits one is refused with `NK1112`. A
call that passes a name the statement has no hole for is refused with `NK1113`:

```text
error[NK1112]: `query` needs `:target_age`, but this call doesn't pass it.
   --> users.nika:17:5
    |
 17 |     let users = query.execute(db; targt_age: min_age)
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = note: The statement's parameters are `:target_age`.
    = help: Pass it after the `;`: `target_age: …`.
error[NK1113]: `query` has no parameter called `:targt_age`.
   --> users.nika:17:5
    |
 17 |     let users = query.execute(db; targt_age: min_age)
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = note: The statement's parameters are `:target_age`.
    = help: Did you mean `target_age`?
```

A `:name` is a hole where the body wrote `:` and a name. A path (`a::b`) and a
time (`12:30`) are not holes. The same `:name` twice is one parameter. Which
holes a body has is the **grammar's** answer.

### 10.6. Advanced Parser Features
Nikaia grammars serve tooling that reads large inputs.

**Zero-Copy Parsing**
A Nikaia parser never copies the source text. A grammar picks per rule between two mechanisms:

*Identifiers and keywords are interned symbols.* The parser **interns** an identifier: each distinct spelling is stored once in a shared table, and the parser yields a small `Symbol` handle. Comparing two identifiers is an integer comparison. The table is the caller's: an entry whose grammar interns takes it after its input, `G::file(source; words: table)`, and `table.resolve(sym)` reads a symbol's text after the call; an entry whose result can hold a symbol is refused without it (`NK1330`, ADR-grammar-input-v1).

*A call chooses how its grammar is built.* `words:` is one of the **build options** an entry takes after its input and its values, declared by the compiler and not by the grammar ([ADR-grammar-variants-v1](adr/adr-grammar-variants-v1.md)); a rule may not declare an option of such a name (`NK1410`). `positions:` chooses what an error's position says: `parsing::Positions::Lines`, the default, names the line and the column; `parsing::Positions::Offsets` names the byte offset from the start of the input and the column, with the line's text and no line number, and a stream read so counts no newlines. The items are the same either way. A value known only at run time chooses at the call, once: `for v in Vcf::lines(io::Stream::stdin(); positions: p) { … }`. It reaches a `@stream` entry; an entry that parses the whole input refuses it for now (`NK1411`). `item_cap:` bounds how many bytes one item of a `@stream` entry may span while it is read, 16 MiB where the call gives none: `Vcf::lines(io::Stream::stdin(); item_cap: 512 * 1048576)`. An item past it stops the parse with an error that names the option; a constant cap below 1 is refused (`NK1400`), one known only at run time stops the program as the call begins, and an entry that parses the whole input refuses the option (`NK1411`) ([ADR-grammar-typed-read-v2](adr/adr-grammar-typed-read-v2.md) D15). `depth:` bounds how deeply the rules that reach themselves may nest: `Nest::top(text; depth: 500)`. Every entry takes it; a text nested deeper is a parse error, a constant below 1 is refused (`NK1400`), and one known only at run time stops the program as the call begins. Without it there is no fixed limit: a text nested deeper than the stack can go is a parse error too, thrown before the stack is full ([ADR-recursion-depth-v1](adr/adr-recursion-depth-v1.md) D7).

*Bulk text is a tethered slice.* String literals, comments, doc text and DSL bodies are not interned. The parser yields **slices** into the original buffer. Whether a slice stays a plain reference or becomes a **tether**, the source buffer moved into an anchor and the slice a plain reference, follows Part I 6.6: transient is a borrow, escaping is a tether. A token that lives and dies inside the scope holding the source text costs nothing. A token that outlives that scope is tethered automatically. An AST handed back to a caller keeps its source alive; the caller's frame keeps the buffer, and no token carries a handle.

**The source text cannot be freed while any token still points into it.** User code does not manage the relationship and meets no error about it. The cost is nothing where a frame outlives the tokens, one count where a task keeps them, and nothing for a token that never escapes.

**What a rule is called, when it fails where it began**

A grammar rule with several alternatives fails by reporting what each of them
could have started with. A rule may name itself, between its return type and
its `=`:

```nika
rule expr -> Expr # "expression" =
      c:closure_expr { c }
    | e:catch_expr   { e }
```

The name replaces the list **only where the rule failed at its own starting
position**: where none of its alternatives consumed anything. A rule that got
further reports what it was in the middle of: `(1` reports the missing `)`, not
`expected expression`.

The same syntax after a single alternative names that alternative.

**Fault Tolerance (Recovery)**
A grammar declares **synchronization points**: where a rule fails, the parser discards input until it reaches the sync token, then resumes and continues parsing the rest of the file.

```nika
// If parsing fails inside the block, skip ahead to the closing brace
// and carry on - the errors after this point are still worth reporting.
rule block -> Vec[Stmt] =
    "{" => statements:recover(stmt, "}")* "}" { statements }
```

The commit point (`=>`) and the recovery work together. Once the opening brace matched, a failure inside the block is reported rather than abandoning the alternative. The commit point decides where an error is reported; the recovery decides where parsing resumes.

### 10.7. Parallel Parsing

Nikaia parallelises the *parse itself* when the grammar declares where the input may be cut and how two pieces combine.

**Where the file may be cut.** A rule marked `@frame` declares that it can be found from an arbitrary offset by scanning to the next **boundary**, with no knowledge of what came before:

```nika
// Up to ";" - or to the end of the frame, whichever comes first. `frame_end`
// is the boundary of the frame this rule is reached from: written once, in
// the attribute below, and referenced here.
rule NAME -> String = s:until(";" | frame_end) -> { s }

@frame(boundary: "\n")
rule MEASUREMENT -> Reading =
    name:NAME ";" => temp:TENTHS frame_end { Reading { name, temp } }
```

A frame may take types, as any rule may (10.8): `par_fold` over a generic
`@frame` rule folds one copy per type, `init`, `step` and `merge` handed in as
the rule's values. A bare `@frame` takes the boundary from the rule's trailing literal. A frame that ends in `frame_end` names the boundary in the attribute. A frame must end in its boundary. A frame is usually a **lexical** (uppercase) rule. A syntactic one, and a syntactic rule a frame reaches, is accepted where the whitespace it skips cannot consume the boundary: a grammar's own `WS` is walked like any other rule, and the default `WS` is refused for a boundary it can match, such as `"\n"`.

**The declaration is checked, and a pattern is never rewritten.** The boundary may not appear *inside* a frame. The compiler walks everything the rule can reach, and each element that consumes input is one of two things:

* **Safe:** a literal without the boundary in it; a built-in that cannot produce it (`digit`, `ident`); lookahead; an `until(…)` whose terminator *covers* the boundary, as `NAME` above does with `frame_end`.
* **Rejected**, with the rule and the pattern named: a literal that contains the boundary; a built-in that can consume it (`any`, `multispace0`); the whitespace a syntactic rule skips, where it can consume the boundary; an `until(…)` that does not cover the boundary, where the message says what to add; and `recover(…)`. A grammar recovers per frame instead: `(item | until(frame_end)) frame_end`.

Nothing here changes what a pattern means. `until(";")` consumes up to the next `;` wherever it is written; inside a frame the compiler refuses it and names what to write. The parser generated for a rule is the same whether or not a frame reaches it.

**When the check cannot see through the format.** `@frame(boundary: "\n", unchecked)` skips the check. The program asserts the invariant, as with `unsafe`.

**How two pieces combine.** The entry rule folds with a **merge**:

```nika
entry rule file -> Summary =
    par_fold(MEASUREMENT, Summary, fn(acc, m) { acc.record(m) }, Summary::merge)
```

`par_fold` is `fold` plus that merge, and it must be the whole body of its rule. The input is cut into pieces while the work runs: a worker that is done claims the next one. Each piece repairs its own start to the next boundary, so every frame belongs to exactly one piece. Each accumulator is folded by one worker with nothing shared, and the accumulators are merged at the end. Where pieces go and how accumulators are kept is the fold's `order:` (12.6), `Kept` by default: each accumulator folds input that lies together, and they are merged in input order. A failing input reports the failure at its smallest position in the whole file, under either order. Nothing about pieces appears in user code:

```nika
let data = fs::map(path, fs::Root::Anywhere)
let totals = Measurements::file(data)
```

**Pieces and the whole agree.** A `par_fold` rule's parser skips no whitespace at its entry, unlike every other rule. A frame that begins with a space keeps it. Whitespace-only text between two frames is an error, in pieces and in one go alike. The number of cores does not change the answer, on inputs the grammar accepts and on inputs it rejects.

**`par_fold` is written, never inferred.** The compiler does not turn a `fold` into a `par_fold`, even where the step looks associative. A written `par_fold` states that a different chunk count gives the same result.

`par_fold` takes the options of `Par::fold` after a `;`: `order:`, `limit:`, and `piece:` in bytes (12.6). `par_fold(MEASUREMENT, Summary, fn(acc, m) { acc.record(m) }, Summary::merge; order: par::Order::Any)` keeps one accumulator per worker.

At one worker (`user-pool = 1`, and on a target without threads), `par_fold` runs as an ordinary sequential `fold`: same accumulator, same merge, same result, no threads. A grammar written this way compiles unchanged for `wasm32`.

**What the declared format buys.** The generated parser may scan for a separator or a frame boundary a machine word at a time, on every target and with no `unsafe`. A terminator with up to three alternatives, such as `until(";" | frame_end)`, is one scan. So is a run whose terminator is one ASCII class built-in, such as `(not(digit) any)+` or `until(hex_digit)`, and a run of such a class, such as `digit+`: neither changes what the rule matches, only how fast.

### 10.8. The Grammar's Vocabulary

Everything a grammar may write, one line each. An element not on this page is
not in the language. Where a line says *text*, the value is a view of the input
and nothing is copied (10.6).

**A rule.** `rule name -> Type = pattern -> { action }`. The first `->` names
the result type; the block after the second, after the pattern, is the action, one per alternative,
and it may read every binding of that alternative. `entry` before `rule` makes
the rule an entry a call can reach (`Json::value(input)`).
**A rule may take values**, declared as a function's parameters are, Subject ;
Config (Part I 5.1, [ADR-grammar-syntax-v1](adr/adr-grammar-syntax-v1.md) D12):
`rule Block(n: i64; c: Ctx = Ctx::BlockIn) -> Yaml = …`. A call hands them over as
a function call does, `Block(n + 1)`, `Block(m; c: Ctx::BlockOut)`: before the
`;` by position, after it by name, an option left out taking its default. A
rule declared with values is never written bare. An argument is an expression
over the values in scope where it stands: the rule's own and the bindings
written before it in its sequence, or in a sequence around it. What a plain
group `( p )` binds is in scope after it too, for an argument, a bound and a
guard as for the action: `(d:N "-") if(d < 5) "x"{d}`. What an alternative or a
repetition binds stays inside it, and so does, inside a repetition, an
alternative or a built-in's argument, what a group with a `=>` of its own
binds. A name bound twice is the one bound last, and a label binds after the
names inside its pattern: in `s:text(s:N ",")` the action's `s` is the text.
The rule's values are in scope in its actions too. An entry takes them
after its input: `Yml::block(text, 2; c: Ctx::BlockOut)`. A name followed by
`(` is a call: of the built-in where the name is one of the table's below,
which take patterns, and of a rule of the grammar otherwise, which takes
values. A value, a bound and a guard may not pause or fail, as an action may not.

```nika
grammar Yml {
    rule WS = "" -> { }
    entry rule doc -> Yaml = v:Block(-1) eof -> { v }
    rule Block(n: i64; c: Ctx = Ctx::BlockIn) -> Yaml =
        m:count(" ") if(m > n) v:Content(m) -> { v }
      | m:count(" ") if(c == Ctx::BlockOut && m == n) s:Seq(m) -> { Yaml::Seq(s) }
    rule SeqMore(m: i64) -> Yaml = " "{m} e:SeqEntry(m) -> { e }
    …
}
```

**A rule may take types** ([ADR-grammar-typed-read-v2](adr/adr-grammar-typed-read-v2.md) D1, D2), in
brackets before its values: `entry rule read[T] -> T = v:Value[T] eof -> { v }`.
A call of the entry writes them, `Json::read[Contact](bytes)`, and a rule hands
them on, `Value[A]`; a bound may stand on one (`[S: Struct]`), and a value
where a type belongs is `NK1230`. The grammar is emitted once per list of type
arguments the program calls it with, the copies shared between calls and
counted against the build's budget; the generic rule itself is not emitted. In
a rule body, **a `match` on a kind chooses the pattern**: each arm is a pattern
with its own actions, checked under the kind it names (Part I 4.7, `T::kind`),
and only the arm the type takes is emitted. It need not name every kind: a
type that reaches no arm is refused at the call with `NK1250`, naming the
field's path and the rule, and an arm may say why with `refuse("…")`. A
`match` in a pattern on a value not known while building is `NK1310`.

```nika
pub grammar Json {
    entry rule read[T] -> T = v:Value[T] eof -> { v }
    rule Value[T] -> T = match T::kind {
        Struct(_) => Object[T]
        List(A)   => "[" xs:list(Value[A], ",") "]" -> { xs }
        Maybe(A)  => "null" -> { null } | v:Value[A] -> { v }
        Text      => Str
        Map(K, V) => match K::kind { Text => MapObj[K, V], _ => refuse("a JSON object's keys are text") }
    }
    rule Object[S: Struct] -> S =
        "{" => m:members[S](Key, Value[_], ","; name: wire_name, null: Null, unknown: Skip) "}" -> { m }
    …
}
```

**`members[S]` builds a struct, and the compiler owns it** ([ADR-grammar-typed-read-v2](adr/adr-grammar-typed-read-v2.md) D3-D5).
`members[S](key, value, sep; name:, null:, unknown:)` reads members `key value`
separated by `sep`, in any order, and yields an `S`. `value` is a rule with
`_` for its type, applied with each field's type. A rule named here that takes
values is called with them, `Value[_](lax)`, `unknown: Skip(lax)`, so a choice
made at the entry reaches the structs inside. `name:` is a build-time
function over a reflected field giving its name in the input, or `null` for a
field the input never names; the format reads its own attributes there
(`f.attribute(Name)`). Left out, `name:` is the field's own name, `null:`
matches nothing and `unknown:` skips nothing. How a key is matched to its field is the compiler's
(Part II 10.2), and `unknown:`'s rule builds nothing. A text with no escape is
a view of the input. **The mapping rule**, one for every format and for SQL's
`-> T` (10.5):

* a field the input does not give takes its default, else `null` in a `T?`,
  else the parse fails;
* a member that matches `null:` goes into a `T?`; into any other field it
  takes the field's default, else the parse fails;
* a member given twice fails the parse;
* a member no field takes fails the parse, unless `unknown:` names a rule that
  skips it.

Refused at the call, while building: two fields with one name in the input
(`NK1311`); a field `name:` leaves unread with no default and not a `T?`
(`NK1312`). While running a failure is the entry's `ParseError`; the field
names and list indices on its stack are the value's path (`$.contacts[3].email`).

**An enum is read by three elements**, and the compiler owns the matching
([ADR-grammar-typed-read-v2](adr/adr-grammar-typed-read-v2.md) D13): `variant_name[E](name)` a variant without a
payload by its name, `variant[E](key, value)` one with a payload under its
name, and `variant_by_shape[E](value; unit:)` the variant whose payload's rule
can begin with the input's next byte. An element whose `E` has no such variant
never matches. An enum read by shape whose variants can begin with the same
byte is refused at the call with `NK1412`. A payload is one part or named
fields; a variant with several unnamed parts is `NK1250`.

**A type may supply the rule that reads it** ([ADR-grammar-typed-read-v2](adr/adr-grammar-typed-read-v2.md) D16, D17). A
trait declares a rule as it declares a function, `rule from_text -> Self`, and
an `impl` defines it as a grammar's rule is written; its action is a function
body. `text::FromText` reads decoded text and `text::FromNumber` a number's
token; a package may declare more. The rule matches the whole content the
format delimited. A type's name where a rule stands is that type's rule for
the same trait, and a type without the `impl` is `NK1413`. `T::from_text(s)`
runs the rule over the whole of `s` and throws `ParseError`. In a
`match T::kind`, an arm `T: FromText => …` is taken where `T` implements the
trait; the arms are tried in the order written. *Decided, not built yet.*

**An entry marked `@stream`**, whose body repeats an item on a fixed path,
hands its items over one at a time instead of a list (D7); a generic `@frame`
rule may be folded in parallel (10.7). The call is a sequence:
`for ev in Yaml::events(bytes)` takes each item as the parser produces it, and
a `break` stops the parse; the call may also be held, passed on, handed back,
stored, given to a task and combined. An item views the input it is parsed from
and lives as long as the input (Part I 6.6). A sequence walked twice parses twice,
unless the compiler collects it once. How each walk runs is the compiler's
choice, and the ledger names it. The entry declares the item's type, and its body is one alternative
without an action, as a `par_fold`'s is: exactly one element, through its
sequences and groups, repeats a rule of that type (`item*`, `item+`,
`list(item, ",")`), and the rest is matched and dropped
(`@stream entry rule events -> Event = "---" event*`); any other body is
`NK1349`. An entry whose items are all handed over by `emit` in the rules it reaches states no repetition of its own; its body is any rule body ([ADR-grammar-typed-read-v2](adr/adr-grammar-typed-read-v2.md)). `@stream` on a rule that is not an entry is refused where it stands. A Nikaia entry takes `String`, `Bytes` or a byte stream (standard input, a file read as a stream, a connection); over a stream its items view the stream's buffers, and every place that holds them past a turn is counted while building or refused ([ADR-stream-buffers-v1](adr/adr-stream-buffers-v1.md)). A Rust user of a rust-library also gets `parse_<rule>_reader` over a
`std::io::Read` where a feature reaches the entry (ADR-393 D4), whose items are the same views, each carrying a counted handle on its buffer.

**An action may not pause.** A call that can pause is refused where it stands
with `NK2209`. A fold's `init`, `step` and `merge` are action code. An action
may **fail**, which is what an entry's `throws` is about: an entry throws
`ParseError`. Printed, it is the parser's rendered message; `offset()` is the byte where
the parse stopped, `expected()` and `also()` list what could have stood there and what
could have continued, each a `Literal(")")` (a sign or word of the text, safe to compare
with) or a `Rule("number")` (a name or a guard's text, for display), `found()` is what stood there (`null`
at the end) and `reason()` the text of a `fail`
([ADR-grammar-actions-v1](adr/adr-grammar-actions-v1.md) D5). A grammar may be
entered from a body that pauses; what is refused is a pause *inside* the parse.

**An entry is therefore `sync`**, and `nikaia.contracts` says so. A function
whose body is one `Json::value(text)` is `sync`.

**Text or bytes.** An entry takes a `String` or a `Bytes`, and the argument
decides which the grammar parses; a grammar called with both is compiled for
both ([ADR-grammar-input-v1](adr/adr-grammar-input-v1.md)); an argument that is neither text (a mapping is text, ADR-016 D1) nor a `Bytes` is refused (`NK1282`). Over a `Bytes`, an element that yields text or
a `scalar` checks what it covered as UTF-8; one that matches by comparison (a
literal, `digit`, whitespace, a frame boundary, `dec[T]`) checks nothing. A
byte that is not UTF-8 ends the parse there, with no alternative retried: the
entry throws `ParseError` with `invalid UTF-8 at byte N: 0xXX`, `N` counted from the start
of the whole input. Over a `String` nothing is checked again. A grammar marked `@text` (written before `grammar`, once, with no arguments; anywhere else `NK1235`) describes a format that is text throughout: over a `Bytes` it checks the whole input once before the parse, with the same error, and cuts it at text positions with no further check; over a stream it checks each buffer once when it is filled, a sequence cut by the buffer's end checked whole in the next ([ADR-grammar-input-v1](adr/adr-grammar-input-v1.md) D14). Text an element yields over a `Bytes` that the program uses only as a key to look up or insert into a map whose keys are text is checked where the map does not find it; bytes equal to a key found are that key's, already checked. What a program sees, the error and its `N` included, is the same.

**Lexical and syntactic.** A rule whose name starts with an **uppercase**
letter is lexical: nothing is skipped between its elements. A lowercase name
is syntactic: the `WS` rule is matched between elements. `WS` defaults to any
run of whitespace. A grammar that declares `rule WS = …` says what is skipped,
and `rule WS = "" { }` skips nothing.

| element | matches | yields |
| :--- | :--- | :--- |
| `"text"` | that text, exactly | nothing; a label on it binds the text matched |
| `x:p` | `p`, and binds what it yields to `x` for the action; a name below a repeat, a counted repeat, a choice or a built-in's argument other than `text(..)`, `bytes(..)` and a labelled `span(..)` is not in the action's scope (`xs:(d:P ",")*` binds `xs`, not `d`); a label on a group of a sequence, `x:( p q )`, has no single value to bind and is refused (`NK1397`) | — |
| `p q` | `p` then `q` (whitespace between them in a syntactic rule) | each binding |
| `p \| q` | `p`, or where `p` fails without a cut, `q` | the alternative's action |
| `p => q` | the **cut**: after `p`, `q` must follow; a failure in `q` is an error and no enclosing alternative is retried | as `p q` |
| `p?` | `p` or nothing | a `T?` |
| `p*`, `p+` | zero or more, one or more `p` | a list of what `p` yields, or the text matched where `p` is a character class |
| `p{n}`, `p{n,}`, `p{n,m}` | exactly, at least, between `n` and `m` times; greedy and never giving one back. A brace after a pattern is always a bound, since an action stands after `->` ([ADR-grammar-syntax-v1](adr/adr-grammar-syntax-v1.md) D9). A bound is an `i64` expression over the values in scope, `" "{m}`, `"."{0, n - 1}` (D3); one below zero admits no count, so `{0, n - 1}` with `n` at 0 matches nothing | as `p*` |
| `( p )` | grouping; a name `p` binds is in scope after it, for a guard, a rule's value and a bound as for the action, but not where `p` is a choice: an alternative keeps its names | as `p` |
| `[ p ]`, `paren( p )` | the delimiter around `p` in the **input**: `[`, `(`; a brace in the input is written `"{" p "}"` (ADR-grammar-syntax-v1 D15) | as `p` |
| `not(p)` | succeeds where `p` does not match, consuming nothing | nothing |
| `peek(p)` | `p` without consuming it | as `p` |
| `until(p)` | everything up to `p`, not consuming `p`; an error where `p` never comes | text |
| `until(p; max: n)`, `until(p; keep: n)` | `until(p)` with a bound: under `max:` more than `n` bytes before `p` is no match and the next alternative is tried; under `keep:` the first `n` bytes, the rest up to `p` passed over and, in a stream, not buffered. `n` is an `i64` the compiler knows, `keep:` at least 1 (`NK1400`); one option, on `until` only (`NK1109`); in a stream grammar a `keep:` stands next to a cut `=>` ([ADR-grammar-until-bound-v1](adr/adr-grammar-until-bound-v1.md)) | text |
| `text(p)` | `p`, handing back the text it covered instead of its value, which ends where the last part that matched something ended (whitespace skipped before a part that then matched nothing is not in it); a name inside `p` is bound as it is without the `text(..)` around it, bound or not, in the same one pass (`s:text(ps:P*)`, `text(ps:P*)`), and a guard after it reads it too | text |
| `bytes(p)` | `p`, handing back the bytes it covered, unchecked | a view of the input's bytes |
| `span(p)` | `p`, handing back the range it covered, which ends where that of `text(p)` ends; a name inside a labelled `s:span(p)` is bound as it is without the `span(..)` around it, and a guard after it reads it too | over text a `text::Match` of the input; over `Bytes` a `Span` (two `u32`) |
| `here` | the position, consuming nothing | over text a `text::Pos` of the input; over `Bytes` a `u32`; a grammar that writes `here` or `span(p)` and is entered with both kinds is refused (`NK1187`, [ADR-text-positions-v3](adr/adr-text-positions-v3.md) D7) |
| `count(p)` | `p` as often as it matches | how often, an `i64`, never below 0 (ADR-grammar-syntax-v1 D15) |
| `if(cond)`, `if(cond, "what")` | nothing, where the `bool` `cond` holds; otherwise the alternative fails there without consuming, and the next is tried; the message names `"what"`, or the condition as written (D4) | nothing |
| `same_line` | nothing; fails where the whitespace skipped just before this position held a line break | nothing |
| `dec[T](p)` | `p`, its text read as the number type `T`; an error where it does not fit | `T` |
| `intern(p)`, `ident` | `p`'s text interned (10.6); `ident` is an identifier, interned. In an action, `intern(s)` interns a `String` the action built into the same table ([ADR-grammar-syntax-v1](adr/adr-grammar-syntax-v1.md) D22) | a symbol |
| `output(p)` | `p`, beginning an empty output, for a grammar with the line `output T`; an action under `p` writes into it with `append(item)`, as below; *checked, the parser is not built yet* | a `Vec[T]` of what was appended |
| `raw_ident` | an identifier | text |
| `string` | a quoted string, quotes excluded | text |
| `char` | a character literal such as `'\n'` | a `scalar` |
| `any` | one scalar | a `scalar` |
| `digit` | one decimal digit; `digit+` is a run of them | a `scalar`; text for the run |
| `alpha1` | a run of letters | text |
| `hex_digit` | one hexadecimal digit | a `scalar` |
| `multispace0`, `multispace1` | zero or more, one or more whitespace characters, newlines included | text |
| `line_ending` | `\n` or `\r\n` | nothing |
| `empty` | nothing, always succeeding | nothing |
| `eof` | the end of the input | nothing |
| `frame_end` | the boundary of the enclosing `@frame` (10.7) | nothing |
| `fail("message")` | never; fails with the message | — |
| `refuse("why")` | in an arm of a `match` on a kind: the type that takes this arm is refused at the call with `NK1250` and the reason | — |
| `members[S](key, value, sep; name:, null:, unknown:)` | members of the struct `S` in any order, by the mapping rule above | an `S` |
| `variant_name[E](name; name:)`, `variant[E](key, value; name:)`, `variant_by_shape[E](value; unit:)` | a variant of the enum `E` without a payload, with one, and told by its shape, as above; *decided, not built yet* | an `E` |
| `recover(p, sync)` | `p`, and where `p` fails, skips to `sync` and reports the failure without stopping the parse | `p`'s value or the report |
| `list(item, sep)` | `item`, separated by `sep`, zero or more | a list |
| `fold(p, init, step)` | `p` repeated, each value folded into an accumulator started from `init`; nothing is collected | the accumulator |
| `par_fold(F, init, step, merge; order:, limit:, piece:)` | `fold` over the `@frame` rule `F`, cut into pieces while it runs and joined with `merge`; the whole body of its rule (10.7, 12.6) | the accumulator |

**Doc comments are a rule.** A grammar has no state of its own and no rule
written outside it. `"///" until(line_ending)` is a rule like any other, used
where a doc may stand, and a `WS` that skips `//` and not `///` leaves a `///`
anywhere else a parse error.

**A grammar can write a list while it parses** ([ADR-grammar-syntax-v1](adr/adr-grammar-syntax-v1.md)
D23; *checked, the parser is not built yet*, `NK2735`). The line `output Step` names what it writes,
`append(item)` in an action puts one `Step` at the end, and `output(p)` yields
what was written while `p` matched. A pattern that fails, or that `not`, `peek`
or `until` only tries, leaves nothing behind. `append` has no value and no rule
can read the output, so what a rule accepts depends on the input alone. An
`append` that an entry can reach without an `output(p)` around it is refused.

**Names for failures.** `rule expr -> Expr # "expression" = …` names the rule
for the message where it fails at its own start, in place of the list of what
its alternatives could have begun with (10.6). `alt # "label"` after one
alternative names that alternative alone.

**An alternative that is never tried is refused.** The alternatives of a
rule, and those of a `|` in a group or a built-in's argument, are tried in the
order written, and the first that matches is taken. An alternative `b` after
an alternative `a` of the same choice is never tried where `a` takes every
input `b` could begin, and the grammar is refused with `NK1386`, naming both:

* `a` matches every input: it is made only of elements that cannot fail
  (`p?`, `p*`, `count(p)`, `here`, `empty`, `""`, a cut), as in
  `"a"? | "b"`;
* `a` is the start of `b`: `b` begins with `a`'s elements, element for
  element as written, labels aside, as in `"a" | "a" "b"` and in two
  alternatives written alike;
* as before, except that `a`'s last element is a literal and `b`'s element in
  its place is a longer literal that begins with it, as in `"<" | "<="`.

An action that fails sends the parse on to the next alternative, as a pattern
that fails does (10.1), so an `a` whose action can fail hides nothing and is
not refused. Two elements count as written alike only where nothing but their
spelling decides what they match: a rule handed values, or one that takes
types, is never alike another. The check reads the order and nothing else; an
alternative that no input reaches for a reason it does not see (two rules
that match the same text under two names) is not refused. The help says what
to write: the longer alternative first, or the one that always matches last.

**Left recursion.** An alternative may begin with its own rule, which is how an
operator that groups to the left is written:
`rule expr -> i64 = a:expr "-" b:NUM -> { a - b } | n:NUM -> { n }` reads
`10-3-2` as `(10-3)-2`, 5. The alternatives that do not begin with the rule
are tried first, in the order written, and one of them starts the value; then
those that do are tried on the rest of the input, again and again, each taking
the value so far as its first element, until none matches. So the rule needs
at least one alternative that does not begin with it. A rule that comes back to
itself at its start through another rule (`a` begins with `b`, and `b` with
`a`) is refused with `NK1414`, as is one without such an alternative: write the operators of one precedence as
alternatives of one rule, and let that rule name the next precedence. Left
recursion through a rule that takes values is not decided
([ADR-grammar-syntax-v1](adr/adr-grammar-syntax-v1.md)).

**Frames.** `@frame(boundary: "\n")` before a rule says a record can be
found from any offset by scanning to the boundary, which lets the input be cut
and parsed in parallel; the compiler checks that no rule reachable from it
consumes the boundary in the middle (10.7).

**What is not written.** `tag("x")` is `"x"`, and `digit1` is `digit+`. A
grammar that writes either is refused with `NK1187`, which carries the spelling
to use.

## Chapter 11: Running Your Code at Once

Every program may use more than one core: there is one build, and `user-pool` in the runtime configuration (Part I 1.2, Part III 13.3b) sets at run time how many threads run the user's code, one included. Nothing in the source changes. *Note (2026-12-01): the build option `user_parallelism` that chose between one thread and several is removed by [ADR-threads-v3](adr/adr-threads-v3.md).*

### 11.1. Implicit Pausing and the Scheduler
The syntax is identical at every number of workers. A function definition carries no `async` keyword.
* **At one worker:** functions yield on I/O events, cooperatively, on the program's own thread; no worker thread starts for the user's tasks. A stand-in thread (below) may start while a call blocks.
* **At more than one:** the runtime runs tasks on a pool of worker threads; `user-pool` in the runtime configuration sets their number, and the pool starts at the first spawn that needs it.

**A call that blocks its thread stays a direct call.** A call into the operating system or into C that waits (a file call, a call through `extern`) holds its thread until it returns; it is not a suspension point. While it blocks, the runtime may hand the thread's other ready tasks to a **stand-in thread**, which runs them until the blocked call returns and hands them back at their next suspension point. The rules:
* At most one thread runs a thread's tasks at a time. The handover happens only at a suspension point or where a blocking call starts, never in the middle of other code.
* A thread that has a door open (12.2) is never stood in for, and neither is a task driven by a stepper (12.7).
* A task that called a `thread_bound` foreign function (Part III 15.1) stays on its thread; while that thread blocks, it waits.
* When the runtime looks, how long a call must block before a stand-in takes over, and whether the stand-in thread is kept for later, belong to the runtime and are not part of the language.

On a target without threads (Part III 17.2), a call that would block is a suspension point instead; the contract says which calls that are on which target (Part III 13.5).

User code is written in direct style: nothing marks where it pauses. The compiler places the suspension points. `await` is not a word of the language, and `async` never marks a function: it starts a task (Part I 8.1.2).

**`task::yield()`** gives the thread up once without waiting for anything. It is a suspension point: the calling task goes behind the tasks that are ready and goes on when it is polled again. It takes no time and says nothing about which task runs in between. At one worker the other ready tasks of the thread run first; at more than one it hands its worker only to the tasks ready on that worker, and a task on another worker runs at the same time anyway. Inside a task started on a stepper (12.7) it ends the task's turn in the current tick, and the task goes on at the next `s.tick()` ([ADR-steps-v1](adr/adr-steps-v1.md) D4).

### 11.2. Parallelism via `async`
Calling a function runs it now. A task that runs concurrently or in parallel is started with `async` (Part I 8.1.2). This section is about the free task, `async(detached)` (Part I 8.2), which may outlive the function that starts it; a child task borrows and is waited for by its group, so the crossing rules below ask only what it hands back (Part III C.5).

#### The @detached Contract
`async(detached)` is a `@detached` context, which gives it **implicit move semantics**: a captured value moves into the task. The parent scope cannot use the captured data while the detached task owns it. A use after the move is refused with `NK2101` (Part I 8.3).
* **Ordinary data is cloned.** A program that keeps **data** in the parent, a string, a number, a struct or a collection of those, calls `.clone()` before starting the task, and the copy is what the task takes (Part I 8.3).
* **A handle is duplicated.** A handle on a `Shared[T]` is **duplicated** where it is handed to the task and its name is read after the `spawn`, so the name in the parent keeps working and there is nothing to call; at its last use it is moved into the task (Part I 6.2). Copying a handle copies none of the data (Part I 6.2). `--sharing` names the duplication site.

A move is refused only where the type is **known** and a move takes the value away. A number, a `bool`, a `scalar` and a view are *copied*, so the parent keeps them: `let message = "Hello"` is not this case, and `let message: String = "Hello"` is. A value whose type nothing describes is not refused (Part III C.4). An assignment between the start and the later use clears the refusal.

#### What a task may take with it
A task may run on a thread of its own, so **everything it uses must be able to cross a thread**. The compiler checks that structurally, with no syntax to write. A type built out of plain data may cross, and so may a struct or collection of those. A value that counts its owners may cross when **what it holds** may cross; which count it gets follows that answer. **A lock may cross** into a task of the program's own. A `SharedMut[T]` may therefore be used by a task, and a struct holding one is no worse than the field. A lock may **not** go to code nothing written down describes (Part III 15.2): there the caller opens the lock and hands over the value inside it, so the called code sees an ordinary value and no lock.

The answer is **the same at every number of workers**. The question is asked of a value **and a destination**, and each destination gets one answer that does not depend on how many threads run. The diagnostic is `NK2501` (Part III C.5). At the foreign destination a lock is refused with `NK2503` (Part III C.6) and a `Shared[T]` with `NK2502`.

**The nesting rule does not reach into a free task.** An `async(detached)` body runs later and elsewhere, not during the call. The rule that refuses a lock taken while a lock is held (12.3) does not reach into it. A child task is the other case, because its group waits for it (12.7).

**A lock may be handed to a free task.** A `SharedMut[T]` may be captured by an `async(detached)` at every number of workers, and the counter of 12.2 is a program user code can write. Two handles are two places at one lock. A task may also build a lock of its own, which shares nothing.

#### Return Values & Handles
`async(detached)` hands back a `TaskHandle`. At more than one worker it represents a task running on the pool; at one a scheduled event. `.join()` on it behaves identically at both, which is what the *uniform API* below means.

**`.join()` is the one spelling, and there is no `.await`.** A Nikaia program contains the word `await` nowhere (Part I 8.1). `.join()` is where two **tasks** meet again, and it is a suspension point. The compiler writes the `.await` in the emitted Rust.

```nika
fn process_image(path: String) -> Image { ... }

fn main() {
    let img_path = "a.jpg"

    // 'async(detached)' is a @detached context.
    // 'img_path' is implicitly moved into the task.
    let handle = async(detached) fn { process_image(img_path) }

    // Compiler Error: img_path is gone.
    // println("Processing: " + img_path) 

    // Uniform API: the same at every number of workers
    let result = handle.join()
}
```

`join` hands back the body's last value, and a body that can fail hands back a value that says so, as any other function does. A task that panicked makes `join` throw `task::Crashed`, which carries the message and the site and is caught as any error is ([ADR-328](adr/adr-328.md) D8). A task nobody joins reports its crash through the panic hook only. A child task's handle, `async(handle)`, joins the same way and borrows instead (Part I 8.1.2).

---

## Chapter 12: Thread Safety and Synchronization

User code may run on several CPU cores at once, in every program (Part I 1.2). The rules of this chapter keep shared data intact.


**A task has a memory budget** ([ADR-327](adr/adr-327.md)). What a task allocates comes from a block of its own, and what a door of a `SharedMut` or the construction of a `Shared` allocates comes from that value's block. The budget counts what the task holds: memory it frees, it can allocate again. A value that can outlive the task - sent on a channel, stored into a shared value outside its door, handed to Rust to own, the task's result - is not in the block: it is counted against the task while the task holds it, and the block is emptied whole when the task ends. From the hand-over it counts against its receiver - the task that takes it from a channel or joins the task that produced it, the shared value it is stored into - and a receiver it does not fit is a full block. A shared value whose block is full is poisoned (Part I 6.3). How large a block is, a strategy of the runtime decides; a package may provide another. Memory a Rust crate or a C library allocates and keeps for itself is in no block. A program that can start no child task, passes no `admission:` strategy and reads no `std::mem` count counts nothing outside: `main`'s budget covers its block only, and the program pays nothing per allocation for counts it never reads.

**Where a collection lives is known while building** ([ADR-327](adr/adr-327.md) D19): the compiler places it where it is made and tells each call that allocates for it - `push`, `insert`, a map's growth - that place, so what the call makes goes where the collection is. Nothing of the place is kept in the value or read while the program runs; where the build cannot tell, the address answers. An empty collection in the block or the turn, which has no memory of its own yet, points at a static mark of its place, so its first growth still goes there.

**A full block ends the task with `task::OverBudget`.** The task unwinds from the allocation that did not fit, as a panic does, and its cleanups run; inside the task it cannot be caught, and an allocation declares no `throws`. The panic hook does not run for it. Where the task meets its receiver it arrives as its own error, beside `task::Crashed`: `h.join()` throws it, an `async` value or a child handle hands it on as any failure of its task (Part I 8.1.2), a supervisor counts it in the child's failures (12.8), and `http` under `serve` answers `503` where the response has not begun. A free task nobody waits for prints it on standard error, unless its fallback handles it (Part I 8.2). Every task - a child task of an `async` form, an element of a pausing `par_iter` chain, a `select` arm - allocates from a block of its own in the same way and ends the same way; in a group, `task::OverBudget` fails only that task, and only a panic cancels its siblings. **What the block costs is paid only where it is needed:** a `par_iter` lambda that never pauses runs each element as a task for its memory too: the element has a task's budget in its piece's block, nothing it builds outlives it there (what it hands back is built outside, [ADR-327](adr/adr-327.md) D9), so the block needs no reset between elements, and a full block unwinds only that element, whose `task::OverBudget` joins the call's kept failures; a lambda that places no allocation in the block needs no block at all ([ADR-327](adr/adr-327.md) D13; [ADR-async-v7](adr/adr-async-v7.md) D28).

**A recursion whose depth nobody can bound ends the same way** ([ADR-recursion-depth-v1](adr/adr-recursion-depth-v1.md) D8). It is one that counts a number from outside down, or does not end, and is no loop: no value in memory stands behind its levels.

```nika
fn ways(n: i64) -> i64 {
    if n < 2 { return 1 }
    return ways(n - 1) + ways(n - 2)
}
```

Its stack counts with what the task's block holds against the task's budget. Where the task has no budget, the limit follows the memory that is free at that moment: the stack may take at most half of what is still free. Past the limit the task ends with `task::OverBudget`. Only the functions of such a recursion pay for it, with one comparison a call; a recursion that is a loop, whose depth is proved, or that walks a value pays nothing.

**Admission decides when a task starts.** A child task of an `async` form (Part I 8.1.2), or an element of a `par_iter` chain whose lambda may pause (12.6), starts only where its block fits the budget of the task that runs the group and a descriptor is free; otherwise it waits, unstarted, until a sibling ends. Who decides is a strategy, a value implementing `task::Admission`, passed as `admission:`; without it `std`'s decides, and a package may provide another. No number is configured. `limit:` caps on top of the strategy. What no strategy can change, the runtime enforces: never more descriptors than the system allows; at the ceiling a child waits and never fails.

```nika
pub trait Admission {
    fn decide(mut self, load: task::Load) -> task::Decision sync
}
```

`decide` runs on the runtime's side, on a beat it chooses; `Load` carries what the runtime counts (children running and waiting, descriptors in use and allowed, the memory the system reports and what the tasks hold, and, since the last decision, the children that started, `started`, those that reached their first pause or their end, `halted_first`, the children that ended, `ended`, the time that passed, `elapsed`, and the shortest time one took from its start to its end, `shortest`), and `Decision` how many children may start until the next decision, the budget each of them gets: a block of whole 64 KiB segments up to it, kept until the task ends (ADR-327 D15), and, optionally, `again`, the time after which a decision that starts none is asked again (earlier where a child ends; left out, `null`, it is asked again at the next round, [ADR-async-v7](adr/adr-async-v7.md) D51). `main`'s budget is the first decision, taken before `main` runs. **`std`'s strategy, `task::Adaptive()`, delays starts and never withholds them** ([ADR-async-v7](adr/adr-async-v7.md) D51): it starts children in stages, the first a sixteenth of the headroom `M` that half the free descriptors and half the free memory carry (at least `task::cores()`, at most `M`), the next doubled once every child of the stage reached its first halt or one beat `T` (10 ms) passed, not grown above half occupancy and halved above three quarters, and at least one start per beat while children wait, so a paused child holds no place; where it starts none it asks to be asked again when the beat comes; `limit:` caps it on top. Every form that admits children reads it: a group, a pausing `par_iter` chain and the queue of an `async` loop. **What this guarantees:** no fan-out, and no memory a child allocates through Nikaia, ends the program. **What it does not cover:** memory a Rust crate or a C library keeps, other processes, and the kernel's buffers.

### 12.1. The `sync` Keyword (CPU Constraints)
Every function in Nikaia may pause unless it says otherwise. The `sync` keyword marks a function that **never pauses** and is never moved between threads mid-execution.

* **Constraint:** a `sync` function calls **only** `sync` functions.
* **What it is not:** `sync` is not a promise that the function has no *effect*.
  `println` is `sync`: it writes and returns, and it never suspends. A panic
  hook is `sync` and may block. What a function **reaches** is a second column,
  answered by `touches` (13.5).

Two worlds follow: the pausable world, which is the default, and the **`sync` world** of computation.

```nika
use std::fs

// 'sync' guarantees one thing: I will never pause.
fn calculate_physics(mut obj: Object) sync {   // `mut`: it changes the caller's value (6.5)
    obj.x += obj.velocity
    // fs::read("log.txt", fs::Root::Anywhere) // Compiler Error: that call can pause, and this cannot
}

// Usage in Parallel Iterator
// par_iter requires a 'sync' closure because it runs purely on CPU cores.
// A trailing lambda goes outside the parentheses.
particles.par_iter().for_each fn (p) { calculate_physics(p) }
```

**The word is not required for the rule to be satisfied.** A function that
calls nothing which can pause cannot pause, and the compiler infers that from
the body. The helper below needs no annotation to be callable from a `sync`
function, from `access` (12.2), or from a `par_iter` body:

```nika
fn bonus(score: i32) -> i32 { score * 2 + 1 }   // no `sync`, and cannot pause

fn total(p: Player) -> i32 sync {
    return p.score + bonus(p.score)             // fine: `bonus` provably cannot pause
}
```

Every construct in this chapter that makes concurrency safe demands a `sync`
lambda: `access`, `update`, `access_all`, `par_iter`, a scope's parallel tasks,
the panic hook. Because `sync` is inferred, those lambdas may call every
function that cannot pause.

**A library function that runs a lambda does what the lambda does.** The
contracts of `xs.map`, `xs.filter`, `xs.sort_by_key` and the rest say that *the
lambda decides*: the same `map` cannot pause over `fn(n) { n + 1 }` and can over
a lambda that reads a file. This is accepted:

```nika
counter.access fn(n) { n + xs.sort_by_key fn(x) { x } }  // pure lambda, pure call
```

and this is refused:

```nika
counter.access fn(n) { xs.map fn(x) { fs::read("log", fs::Root::Anywhere) } } // the lambda does I/O
```

User code writes nothing for this.

**A function the program writes says it with `sync(f)`**
([ADR-288](adr/adr-288.md) D31). The word stands where `sync` stands, after the
result, and names the parameters whose lambdas decide; several are written
`sync(f, g)`:

```nika
fn apply(f: fn(i64) -> i64, x: i64) -> i64 sync(f) {
    return f(x)
}

fn twice(x: i64) -> i64 sync {
    return apply(fn(n) { n * 2 }, x)   // the lambda cannot pause, so neither can the call
}
```

The body may call `f`, and nothing else in it may pause: a call that can is
refused with `NK2202`, *`apply` is `sync(f)`, and `fs::write` can pause*. A
caller is `sync` where the lambda it hands over is, and may pause where the
lambda may; the lambda's body is the caller's, so a lambda that pauses inside a
`sync` caller is refused there. `sync(f)` names a parameter that takes a
function and **runs it during the call**: a name that is no parameter, one that
is not a function, and one the function keeps or hands to a task are refused
with `NK2210`. The ledger records it as `sync = "sync(f)"` (Part III 13.5).

**What the keyword is for.** A written `sync` states a property so that losing
it is an error. A body written `sync` is held to it, and a call inside it that
can pause is refused with `NK2202`. A body without the word that qualifies is
`sync` all the same.

Where the compiler **cannot tell**, it does not guess in the program's favour. A
call it cannot resolve costs the function its inferred promise. A written `sync`
overrules the inference: it is an assertion, checked as far as the compiler can
see.

`sync` decides what a function is compiled to. A function that cannot pause is a
plain `fn`; every other function is an `async fn`. An unresolved call therefore
makes a function `async`, and an `async fn` that never awaits finishes on its
first poll. A `sync(f)` function is an `async fn`, because its
lambda may pause; a caller that cannot pause drives the call once, which the
checker has proved is enough, and a caller that can awaits it.

### 12.2. The Dual Nature of the Lock
To share data that changes, a program uses **`SharedMut[T]`**: several owners, one value, and the lock inside the type (Part I 6.2). A program makes one by calling it: `let counter = SharedMut(0)`. `Shared[Locked[T]]` is refused, and the message names `SharedMut[T]`. `Locked[T]` is the same lock on its own, for individually locked fields inside a shared structure. Everything in this section is about the lock and holds for both.

**The name says what the program gets, not what is underneath.** `SharedMut[T]` means *several own it and any of them may change it*. Which shapes carry that is the compiler's decision, made per value as the owner count is. Below, it is a count around a lock, and the pair is decided per value by what may cross a thread with it, never by how many threads run ([ADR-threads-v3](adr/adr-threads-v3.md) D3).

**The counter below may go into a task of the program's own, and not into foreign code.** The answer is about the **lock**, not the owner count (Part I 6.2), and it depends on where the value goes. Into a task of the program's own: yes. Into code nothing written down describes: no (Part III C.5).

**Where nothing crosses a thread with the value (`Local`):**
* **Implementation:** a cell like a `RefCell`, with a re-entrancy check. No OS primitive is used.
* **Cost:** an integer increment.
* **Purpose:** the check catches a **logical deadlock**: task A locks data and waits for the network, task B tries to lock the same data. 12.3 refuses that nesting when the program is compiled, so the check is self-control of the refusal rather than error handling (below).

**Where something may cross a thread with the value (`Crossing`):**
* **Implementation:** an OS-level **mutex**, or an atomic word for a number, `bool` or `scalar` that crosses and no door over several locks names. A value the program text lets cross keeps this shape even when the program runs at one worker.
* **Cost:** atomic operations.
* **Purpose:** it protects against **memory corruption**. Two threads cannot write to the same memory address at the same time.

**Four Doors, Not One**
A change to locked data has four shapes, and each has its own door. Only two of them run user code while the lock is open, and only those two carry the rules further down this section:

| form | for | the block may wait |
| :--- | :--- | :--- |
| `kasse.get()` | taking a copy out | — |
| `kasse.set(value)` | replacing; the value is computed outside | yes, outside |
| `kasse.set(neu; after: stand)` | the same, **if nothing moved** since `stand` was seen | yes, outside |
| `kasse.update fn(mut v) { v += 100 }` | changing it, under the lock | no |
| `kasse.access fn(state) { … }` | reading in place, large values | no |

* **`set` needs no block.** Arguments are evaluated before the call, so producing the new value, including waiting for I/O, happens outside, and the lock is open for one store. `get` is the same in the other direction: one load.
* **`update` is handed the value as `mut v`, changes it, and returns nothing.** It is **where locked data changes**, small or large. What `v` is, is the compiler's decision, by the value's type and by what it meets. It may be a **copy** where the value fits a machine word: the block runs on the copy, the result is swapped in, and the block runs again if another task got there first — which is what a value that crosses a thread gets, unless an `access_all` or `update_all` holds it, since a retry cannot be held. It is the **address** in the lock otherwise, and the block runs once. A program cannot tell the two apart, and `--sharing` says which a value got. Nothing is moved out of the lock in either case. A block that hands a value back is refused with `NK1141`.
* **`set` takes a witness where the new value came out of the lock.** `after:` makes the store compare, and store only if the lock still holds what was seen. `kasse.set(neu; after: stand)` **is** `kasse.update fn(mut v) { if v == stand { v = neu } else { throw Overtaken } }`, and like every `update` it takes the lock once. The comparison is of the whole value.
* **`access` is for reading in place.** It hands the block the value where it lies, and the block **may not change it**. The block runs **once**, so it may give away what it captures from outside (Part I 5.4 D).

**Exactly one lambda in this language is handed something it may change**, and it carries `mut`, the word every changed parameter carries. A change to locked data is written in `update`.

Two mistakes are refused at the doors. **Assigning to a `SharedMut` directly** is refused, and the message names `set`. **A `set` given a value that was seen in a lock, or standing under a condition that was,** is refused, and the message names `update` and `after:`. The check reads the **stamp**: what a lock hands out is a `Seen[T]`. The stamp travels with the value through `let`, arithmetic, calls to lock-free functions, declared fields and time, and it never comes off, so the pair spread over two lines, two functions or two requests is refused like the one written inline. An `update` block that assigns to `v` without reading it is refused with `NK2207`. `set_after` is refused with `NK2208`; `after:` is the form to write.

**`after:` is the way through for a stamped value**, and `Overtaken` is an error like any other:

```nika
fn charge(kasse: SharedMut[i64], wieviel: i64) throws {
    let stand = kasse.get()
    // Computed outside the lock, which is what `set` is for - and stored only
    // if nothing moved while it was being computed.
    kasse.set(stand + wieviel; after: stand)
}

fn main() throws {
    let kasse = SharedMut(100)
    charge(kasse, 23) catch { println("somebody got there first") }
    println(f"{kasse.get()}")
}
```

A retry is a loop and a `catch`. `Overtaken` carries nothing. A caller that wants the value in the lock takes the door again and gets a fresh stamp.

**The `sync` Rule (No Pausing While Holding a Lock)**
A program may not pause while it holds a lock. Nikaia rules it out **at compile time**:

> **`update`, `access`, `access_all` and `update_all` require a lambda that is `sync` and touches no lock, at every number of workers.**

A `sync` lambda (12.1) never pauses. A lambda that touches no lock cannot take a second one (12.3). **These are two conditions and not one**: `sync` answers the first, and `touches`, the fourth derived column (13.5), answers the second. A `println` inside a door fails the second and not the first: it takes standard output's own lock while the door's lock is open. **`get` and `set` need no condition: while the lock is open in either of them, no user code runs.** Inside a door, a call that pauses is refused with `NK2202`, a call that takes a lock, directly or through a chain of calls, with `NK2203`, and I/O that does neither with `NK2201`:

```nika
let counter = SharedMut(0)

// OK: pure computation
counter.update fn(mut n) { n += 1 }

// Compiler Error (NK2203): a lock inside a lock. `println` takes standard
// output's own, and `fs::write` can pause besides (NK2202).
// counter.access fn(n) { println(f"{n}") }
```

**`NK2201` is the third case.** `fs::write` inside a door is `NK2202`, because
it pauses; a `println` is `NK2203`, because it takes a lock. `NK2201` is I/O
that does **neither**: reading a `fs::Mapped`, the one such thing in `std`, at
both shapes of read. A mapping is a file held as memory, so touching a page that
is not there yet is a disk read with no call in the source, and inside a door it
is a disk read with the lock held.

```text
error[NK2201]: `len` reads a file, but you're holding a lock here.
  --> main.nika:7:9
   |
 7 |         n = n + page.len()
   |         ^^^^^^^^^^^^^^^^^^
   |
   = note: `Mapped` is a file mapped into memory, so reading it can wait on the disk, and a block that holds a lock must never wait.
   = note: This wait doesn't show up as a pause or a second lock, which is why it gets its own message.
   = help: Read what you need before taking the lock, and pass the value in.
```

The claim is the **type's own**: `fs::Mapped` records `touches = ["file read"]`
in the ledger (13.5). A type that records nothing is claimed nothing about; here
the compiler does not read silence fail-closed
([Part III C.4](30-nikaia-tooling.md)).

Re-entering the *same* lock through a chain of calls is refused by 12.3 when the program is compiled, at every number of workers. The runtime check described above is **self-control of that refusal rather than error handling**. No input can make it fire. It is a build option a program may decline (Part I 1.2), and poisoning on several threads is left as it is.

**A lock is a resource, so two doors onto the same lock keep their order where both of them write.** Two operations whose touch sets are disjoint have no order between them *where one is a task an `async` form starts and the other runs beside it* (Part I 8.1.2), and a touch set can name a lock. **`get` and `access` are reads; `set` and `update` are writes.** Two reads of one resource are unordered, so two `get`s, or two `access`es, on one lock may run in either order. Any two of the writing forms are ordered by the rule that orders two `println`s. Two doors onto *different* locks need not wait for each other.

Where two doors would meet on something the touch sets cannot see, a program writes them as ordinary statements rather than as a child and its window: statement order is the written order (Part I 8.1.1).

### 12.3. Deadlock Prevention: Atomic Composition
Taking a lock while a lock is held is **always** a compile-time error. What is refused is the nesting of lock *acquisitions*, one door (12.2) opened while another is still open. One door on its own is one acquisition, whatever it opens.

**The Solution: `access_all`**
Instead of nesting `access` calls, a program requests several locks at once with `access_all`.

* **Mechanism:** the runtime sorts the locks by memory address (or internal ID) before locking. The locking order is therefore the same in every thread.
* **Safety:** a deadlock cycle between A and B cannot form when every acquisition goes through `access_all(A, B)`.

```nika
let account_a = SharedMut(Account(…))
let account_b = SharedMut(Account(…))

// ERROR: Manual Nesting is forbidden to prevent Deadlocks.
// Taking one lock inside another is what creates the inconsistent order
// this section is about — a single door (12.2) is of course fine.
// account_a.access fn(from) {
//     account_b.update fn(mut to) { … }
// }

// Atomic Locking (Deadlock Proof)
// The runtime sorts A and B by address and takes them in that order, so this
// and `access_all(account_b, account_a)` in another task take them alike.
access_all(account_a, account_b) fn(a, b) {
    // Both are read in place, and neither may be changed here.
    a.balance + b.balance
}

// And the transfer, which is a write on both: one `mut` per lock, and the
// block changes them.
update_all(account_a, account_b) fn(mut von, mut nach) {
    von.balance -= 30
    nach.balance += 30
}
```

**`update_all` is `update`'s rule widened, not a second rule.** One `mut` per
lock, nothing returned, nothing sees either lock between the two writes.
Whether the block runs on copies and is retried, or on the addresses under the
locks, is the compiler's decision by the pair of types, as it is for one lock.
`access_all` reads several locks at once; `update` writes one; `update_all`
writes several, one `mut` each. A door takes two locks at a time: a door handed
one lock, or a block that does not name one value per lock, is refused with
`NK1124`. Neither name is a keyword.

**How the compiler sees a chain.** A block calls a function, which calls another, and the third opens a lock. Every function therefore carries a second derived property beside `sync` (12.1): **whether it touches a lock.** The property is inferred over the same call graph and never written by hand. Inside a blocking door (`update`, `access`, `access_all`, `update_all`), a call to anything that carries it is refused. That catches chains and self-calls.

**The property is coarse.** It says *a lock*, never *which* lock.

**A lock wait is no wait point of the wait order** (12.5, ADR-wait-order-v1 D1). This section's rule already keeps locks out of a circle, so the check of tasks waiting on each other leaves them out.

The property is not 12.2's ordering rule. That rule needs to know *which* lock, and takes it from what the operation touches.

**A function handed outward is judged by its body, never by its type.** Where a rule asks whether a lambda touches a lock and the lambda is not run on the spot, because it is handed to foreign code or kept by the callee, the answer is computed from the body. A lambda is its captures, and no type writes those down.

### 12.4. Racing Tasks (`async(race)`)
`async(race) { … }` runs each statement of the block as a task and keeps the one that ends *first* (ADR-async-v7 D44). It is a group like `async { … }` (Part I 8.1.2) that differs only in its policy, the first to end wins.

```nika
use std::task
use std::time

fn answer() -> i64 throws {
    let n = async(race) {
        heavy_math()                      // a task: the value wins if it ends first
        too_slow(5.seconds())             // a task: its failure wins if it ends first
    }
    let m = async(race: task::Race::FirstOk) {
        from_cache()                      // a failure here is passed over
        from_disk()
    }
    return n + m
}
```
Each statement is one task. The block has a value only where every task gives the same type; otherwise it gives nothing, and a statement such as `got = slow()` works for itself. `race:` takes a `task::Race`: `FirstEnds`, the default, lets the first task to end win, a value or a failure, and a failure that ends first is the block's failure, so the block throws what any task throws. `FirstOk` lets the first value win and passes a failure over; only where every task fails does the block fail, with `task::AllFailed`, which keeps each failure in the order the tasks are written. `within:` and `limit:` combine with it as on `async { … }`.

The losers are cancelled through the group: a loser stops at its current pause point, its fallback does not run, and a group it started is cancelled with it, so a race against a stop signal cancels a server's tasks. A handle's `cancel()` (Part I 8.1.2, 8.2) is the same mechanism; a task is cancelled only through a handle, by its group, or by losing. `5.seconds()` is a `std::time::Duration`, made by a `std` extension on the integers; there is no suffix literal. `sleep` lives in `std::time` and is written with it; nothing in the prelude pauses (Part I 1.3). A race needs at least two tasks. A race over a collection whose length is known only at run time is `par_iter(race:)` (12.6).

`select { a = f() => { … } … }`, the earlier form, still runs and draws the warning `NK2126`; `nikaia fix --only NK2126` writes `async(race)` where every arm is a call whose value the block gives or drops. An arm that binds its value for a body of its own becomes a statement of the block by hand (`x = f()`).

**What "cleaned up" means.** The losing task stops at its current pause point and its values are torn down. A resource with a pausable `cleanup` (Part I 6.4) is not awaited by the *winner*. The runtime **adopts** such `cleanup` runs and finishes them in the background ("parked cleanup"). The program does not exit before parked cleanups are done, bounded by the runtime configuration `cleanup-deadline` (Part III 13.3b). An error from a parked cleanup has no caller and is said on standard error.

### 12.5. Channels (Message Passing)
Nikaia offers **message passing** beside shared memory. A channel is `std`'s and not the language's. A channel is **bounded**; there is no `unbounded()`, and a capacity below one is refused. `send` pauses when the channel is full, so a `sync` body cannot send on one, and the ledger's column says so. `recv` hands back a `T?`; `null` means every sender is gone. The value type must `crosses`, checked where `tx` moves into the free task as any move is.

```nika
use std::channel

// Subject: 100 (capacity)
let (tx, rx) = channel::bounded(100)

// Implicit Move transfers 'tx' into the background task
async(detached) fn {
    tx.send("Calculation complete")
}

let msg = rx.recv() // Waits (non-blocking yield) for the message
```

**A send that never waits.** `tx.try_send(v)` puts the value in where there is room and never pauses: it is one queue operation, no wait point, so a `sync` body may call it. It answers `channel::TrySend[T]`: `Sent`, `Full(v)` where the channel had no room, or `Closed(v)` where the receiver is gone; a value that did not go in comes back, and the program decides what to do with it (keep it in a local list, drop it, count it). It is the way out of a cycle through room to send, such as one edge of a ring (ADR-wait-order-v1 D5). It is not the way out of a task that feeds its own queue: that task waits on data only it could send and hangs when the queue runs empty, so it keeps its frontier in a local list, or its workers report to a collector that holds the only sender (ADR-wait-order-v1 D5, D9).

**A one-shot reply slot.** `let (slot, answer) = channel::reply[T]()` makes a filling end `channel::Reply[T]` and a waiting end `channel::Answer[T]`. `slot.fill(v)` takes the slot and never waits; `answer.wait()` is a wait point and hands back a `T?`, `null` where the slot was dropped unfilled. The filling end travels with a request (`requests.send(Request { key: 7, reply: slot })`), so a server answers each request without a channel back to every client (ADR-wait-order-v1 D4).

**An end ends at its last use.** A `Sender` or a `Receiver` bound by a `let` is dropped right after the statement that uses it last, not at the end of its scope; so is a join handle, whose last use is the `join` that takes it. A receiver that walks a channel sees `null` once every sender is gone, so `tx.send(1)`, `tx.send(2)` and then `w.join()` of the task that sums what `rx` receives ends: `tx` is gone before the `join` waits. An end a task captures or a call keeps moves there, and is dropped where that one stops using it (ADR-wait-order-v1 D2).

**No end travels through a channel.** A `Sender`, a `Receiver` or a join handle reaches a task at its start, as a capture, an argument or a field of what is handed to it. A channel whose value type holds one, itself or in a part, is refused at the `bounded` call (`NK2721`): the task that received it would owe a wait point it cannot know. The filling end `channel::Reply` is the exception and travels with a request (ADR-wait-order-v1 D7).

#### Wait order

**Tasks may not wait on each other in a circle** (ADR-wait-order-v1 D1). The wait points are `recv`, a `for` over a receiver, `send`, `join`, the end of a group, `answer.wait()` and the use of an `async e` value; `try_send`, `fill`, timers, I/O and lock waits are none. At each wait point the compiler looks at the ends the waiting task still holds, an end being held until its last use (above), and each held end owes something: a `Sender` of `c` owes data on `c`, a `Receiver` of `c` owes room in `c`, a filling end owes its reply, and a started task always owes its end; a join handle, an `Answer` or a future owes nothing. Each wait draws an edge from what the task owes to what it waits on, except a sender waiting for room on its own channel and a receiver waiting for data on its own, made at the same site (D2). A cycle among the edges of one function and the tasks it starts is refused with `NK2720` (D1); a call of a function of the same file that is handed an end is followed into its body (D10). The message names each wait and the end held across it, a label marks each wait, and the help names the ways out that apply: drop the end before the wait, merge the channels into one channel of an enum, hand the result back through `join`, send with `try_send` on one edge, or start the work as a task of its own (D8).

```nika
use std::channel

fn main() throws {
    let (tx_b, rx_b) = channel::bounded[i64](1)
    let (tx_c, rx_c) = channel::bounded[i64](1)
    let d = async(detached) fn {
        let x = rx_b.recv() ?? return 0   // d waits on `rx_b` while it holds `rx_c`
        let y = rx_c.recv() ?? return 0
        let z = rx_c.recv() ?? return 0
        return x + y + z
    }
    tx_c.send(1)
    tx_c.send(2)                          // main waits on room in `tx_c` while it holds `tx_b`: NK2720
    tx_b.send(3)
    println(f"{d.join()}")
}
```

**A race needs one arm that keeps the order** (D6). The arms of an `async(race)` are tried in written order, and the first whose waits keep the edges free of a cycle is taken as the race's; where no arm does, the race is refused with `NK2722`, a label at each arm's wait.

### 12.6. Data Parallelism (`par_iter`)
`par_iter` (parallel iterator) runs the work per element of a list at once: computation on all CPU cores, and work that waits one task per element. It is the one form for fan-out over a collection whose values come back ([ADR-async-v7](adr/adr-async-v7.md) D24); a loop starts statement tasks only, which give no value (12.7, Part I 8.1.2).

```nika
let pixels = [/* 1 million pixels */]

// The lambdas never pause, so the compiler splits the array into pieces and
// distributes them across all cores. A lambda may not change a name outside it (NK2107).
// Methods chained with trailing lambdas. A block ends at its `}`, so the chain
// continues after it and means what it reads as.
let bright_pixels = pixels.par_iter()
    .map fn(pixel) { pixel.brightness * 1.5 }
    .filter fn(value) { value > 0.5 }
    .collect()
```

**A lambda of `map`, `filter` or `for_each` may pause, and the compiler picks the execution from it.** A chain whose lambdas never pause runs in pieces on the cores, as below. A chain with a lambda that may pause runs one task per element, under admission and `limit:` (Chapter 12), polled by the call; the call is the tasks' group and returns when every one has ended (Part I 8.1.2). The meaning does not depend on which; `--overlaps` reports, per call, the execution chosen and the call that makes a lambda pause.

```nika
let pages = urls.par_iter(limit: 8).map fn(u) { http::get(u) }.collect()
```

**One rule set for every chain, the same as for `async`.** The results come back in input order. Every failure is kept: the first in input order is thrown where the call returns, the others are its `secondary` list in input order (Part I 7.1). A full block fails only its element, with `task::OverBudget`; a panic cancels the other elements, and the call throws `task::Crashed`. A lambda is checked as two of its runs at once would be: one that writes a resource in a way whose order matters is refused (`NK2104`), naming it, unless the chain is `limit: 1` written as the literal; whole lines from `println`, `File::line` on an appending handle, commuting `update`s and a `SharedMut::any_order` value are accepted as they are between tasks ([ADR-races-v1](adr/adr-races-v1.md) D1-D4), and their order is open; one that changes a name bound outside it is `NK2107`, whatever its `limit:`. Where the committed ledger had a chain running in pieces and its lambda can now pause, the build warns (`NK2119`) at the call that made it pause; committing the ledger acknowledges it. What the rules add is paid only where the compiler knows it is needed: a failure slot only for a lambda that can throw, its list allocated on the failure path; a block reset only for a lambda that allocates and keeps memory; every check at compile time.

**A chain beside the code after it** is one task: `let pages = async urls.par_iter().map fn(u) { http::get(u) }.collect()` runs the chain while the next statements run, and is waited for where `pages` is first named (Part I 8.1.2).

**`fold` combines with nothing shared.** `xs.par_iter().fold(init, step, merge)` folds the elements into accumulators and merges them into one, which it returns. `init` is a type, called with no arguments, or a function `fn { … }`; it is called once per accumulator. `step` takes an accumulator and an element and returns the accumulator, `merge` takes two and returns one. Either may instead return nothing and change its first argument in place: a function of type `fn(mut A, T)` or `fn(mut A, A)`, or a lambda whose body returns nothing, whose first parameter is then `mut` (`fn(acc, m) { acc.record(m) }`). The result type says which, the two choose independently, and any other result type is `NK1102` ([ADR-372](adr/adr-372.md) D9). The same holds for `par_fold` and `fold` in a grammar (10.7). Both are lambdas of the walk and are asked what any other is (`NK2104`, `NK2107`); unlike a `map` lambda, they never pause (`NK2209`), and neither does a `par_pieces` lambda. A fold over values that need a pause is a pausing `map` followed by the `fold`, `xs.par_iter().map fn(u) { http::get(u) }.fold(…)`, and `NK2209`'s help names that chain ([ADR-async-v7](adr/adr-async-v7.md) D29). An accumulator is folded by one worker at a time, so `step` changes it without a lock. Over no elements the result is one made by `init`.

```nika
let summary = rows.par_iter().fold(Summary, fn(acc, r) { acc.record(r) }, Summary::merge)
```

**Pieces are claimed while the work runs.** A worker that is done takes the next piece; nothing is cut into one piece per worker in advance.

**The order is kept unless the program gives it up.** The option `order:` takes `par::Order`, `Kept | Any`, `Kept` by default:

* **`Kept`:** each accumulator folds elements that lie together, in order, and accumulators are merged in input order. The result is the sequential fold's where `merge` is associative and `init` is its identity.
* **`Any`:** one accumulator per worker, for every piece it claims wherever it lies, merged in the order workers finish. The program states that the result does not depend on the order in which elements reach `step` and accumulators reach `merge`. The compiler does not check it; where it is false, the result may differ from run to run.

| Option | On | Default | Meaning |
| :--- | :--- | :--- | :--- |
| `order: par::Order` | `fold`, `par_fold` | `Kept` | as above |
| `limit: i64` | `par_iter`, `fold`, `par_fold` | `task::cores()` for a chain that computes; admission for one that pauses | at most this many pieces, accumulators or tasks at once |
| `within: time::Duration` | `par_iter` | none | when it runs out, the call's running tasks are cancelled and the step that ends the walk throws `task::TimedOut`; a walk handed to `zip` or `chain` takes its deadline into what they make |
| `race: task::Race` | `par_iter` | none | the walk is a race: one task per element, the first to end wins (`FirstEnds`) or the first value (`FirstOk`), as in 12.4 |
| `admission: task::Admission` | `par_iter` | `std`'s | who decides when the next task starts, for a chain that pauses (Chapter 12) |
| `piece: i64` | `par_iter`, `par_pieces`, `par_fold` | the runtime's | the size a piece is cut near: elements of a list, bytes of `Bytes` or of a grammar's input |

**A race over a collection.** `xs.par_iter(race: p)` runs one task per element and keeps one end, with the policies of `async(race)` (12.4): under `FirstEnds` the first element to end wins, a value or a failure; under `FirstOk` the first value wins, and only where every element fails does the walk throw `task::AllFailed`, the failures in the order of the elements. The walk ends in `map` or `for_each` directly after `par_iter`: `map` gives the winner's value, `for_each` nothing; any other step on it is refused (`NK2130`). `limit:` bounds how many run at once; an element not started when the race is decided never starts, and the losers are cancelled as in 12.4. Over no elements the walk throws `task::AllFailed` holding no failure ([ADR-async-v7](adr/adr-async-v7.md) D48).

```nika
let page = mirrors.par_iter(limit: 4, race: task::Race::FirstOk).map fn(m) { fetch(f"{m}/index.html") }
```

`limit:` and `piece:` change no result of a fold that keeps its order's promise. A value below `1` panics, naming the option. `limit:` replaces `workers:`, which is gone ([ADR-async-v7](adr/adr-async-v7.md) D27).

**`Bytes` is cut at a separator.** `b.par_pieces(sep)` is a `Par[Bytes]` over `b` in pieces that each end just after a byte `sep`, the last at `b`'s end. Every byte is in exactly one piece and no piece is empty. A scan written by hand folds over them:

```nika
let table = b.par_pieces(b'\n').fold(Table, fn(t, piece) { scan(t, piece) }, Table::merge;
                                     order: par::Order::Any)
```

**`task::cores()`** is the number of workers parallel work uses: the size of the user pool (`user-pool`, Part III 13.3b), where `0` means the threads the process may run on, its affinity and quota counted; `1` on a target without threads. It is at least `1`.

At one worker, `fold` is one sequential fold: one accumulator, every element in order, `merge` never called. The options are read and do nothing.

### 12.7. Work That Borrows: `async`

Work that runs beside the code after it and borrows what the function holds is a child task of an `async` form (Part I 8.1.2). Its group waits for it, so nothing it borrows ends before it does; a child handle, `async(handle)`, points at the task's slot in its group and needs no `Send` and no heap. A task that never pauses (12.1) runs on the pool beside the main line at more than one worker: from its start where its captured values can be copied, moved or shared with it for its run, or where the main line does not pause before its value is first needed; otherwise from the start of the part of the main line that needs its value, and the group's thread waits for it where its value is first needed ([ADR-async-v7](adr/adr-async-v7.md) D20). A task that may pause and **shares nothing** (it borrows nothing, and no holder of a plain-counted value it holds stays outside it) is polled on the pool as a whole at more than one worker: it pauses and resumes on any thread of the pool, one thread at a time, also when it only waits and also when it may fail; one whose body starts a group of its own stays, since that group's tasks take their places in the gates around it ([ADR-async-v7](adr/adr-async-v7.md) D45). A moved task carries the gates around it, so a group a function it calls starts on the pool is under the same `limit:`; a gate counts atomically where a task under it moves, and a task started under a gate that counts plainly stays where it is ([ADR-async-v7](adr/adr-async-v7.md) D15, D18, D45). Any other task that may pause is run by its group. At more than one worker, the pausing tasks of one group that stay take turns on one thread: they run at the same time as each other, but not on separate cores, so such a task that computes long between its pauses holds back the others. Computation over a list that should use the cores is a `par_iter` chain whose lambdas do not pause (12.6); a lambda that starts to pause turns it into one task per element, and `NK2119` says so.

**A statement `async e` in a loop** starts one task per pass, beside the passes after it ([ADR-async-v7](adr/adr-async-v7.md) D49). Its group is the innermost `async { }` around the loop in the same function, else the block that holds the outermost loop, so nested loops add to one group; it is never the loop's body, which would wait at the end of each pass. An `async { }` in a loop's body is a group per pass and waits at the end of it. Only a group a loop adds to has a size known at run time and pays an allocation for its tasks; a group whose tasks are counted in the source is laid out without one. Its unstarted tasks are bounded: it holds at most as many as its form may run at once, `limit: n` where written, else the strategy's current stage, at least `task::cores()` (D51). Where that queue is full, the loop pauses at the `async` until the next queued task starts; meanwhile its thread polls the group's tasks, as a group's end does, so waiting tasks take at most as much memory as running ones. Such a task runs beside its own later passes, so it is checked against itself as two tasks are (`NK2104`), leaving out a lock it changes, as a `par_iter` lambda's runs combine through one (12.6); and the statements of the loop's later passes, those before the `async` too, are in its window (8.1.2 of Part I). The value form, `async(handle)` and `async(deferred)` stay refused in a loop (`NK2120`): values over a collection are a `par_iter` chain's (12.6).

```nika
async(limit: 4) {
    for path in paths {
        let text = fs::read(path)       // the loop's own work, on the main line
        async index::add(path, text)    // one task per element, at most 4 at once
    }
}                                       // every task has ended here
```

**A task on a stepper, `async(on: s)`**, runs one step at a time ([ADR-steps-v1](adr/adr-steps-v1.md)). `s` is a `task::Steps`, made by `task::Steps()`; `on:` is one more option of `async`, beside `limit:`, `within:` and `admission:`, and its operand must outlive the group. The task is an ordinary child of the group it is written in: it may borrow the group's locals, and its failure reaches the group's receiver. It runs only inside `s.tick()`, on the thread that calls it, never on the pool: a tick polls each ready task of `s` in the order they became ready until each waits or ends, a task woken in the tick runs in it, and the tick returns a `task::TickReport` (`ran`, `ended`, `waiting`, and the messages of the `failures` that arrived in it, which still go to the group as well). `task::yield()` in such a task waits for the next tick. The game clock, `s.clock()`, a `task::StepClock`, moves only by `s.advance(d)`; `clock.sleep(d)` waits until it has moved by `d`, and the real clock stays real. Where a group reaches its end while tasks it started `on:` a stepper still wait, its end ticks the stepper until they have ended, moving the game clock each time straight to the next sleeper's time; a group left by a throw does the same before the throw leaves (early exit waits, [ADR-async-v7](adr/adr-async-v7.md) D21), and only a panic's unwind takes its tasks off the stepper instead, so none runs again once what it borrows is gone. `async(on: s)` is written as a statement, `async(on: s) e` or `async(on: s) { ... }` (the block is the task's body); its value form, `async(deferred)` with it, and a function that never pauses refuse it for now.

```nika
let s = task::Steps()
let clock = s.clock()
async(on: s) {
    println("a")
    task::yield()                 // the rest runs at the next tick
    clock.sleep(500.millis())     // waits for the game clock, not the real one
    println("b")
}
s.tick()                          // prints a
s.advance(500.millis())
s.tick()                          // the task sleeps from here
                                  // the group's end ticks it on: prints b
```

### 12.8. Supervision Trees
A **supervisor** runs tasks and restarts them when they end ([ADR-328](adr/adr-328.md)).

```nika
use std::supervisor

fn main() throws {
    let config = Config::load()
    let cache = SharedMut::supervised(fn { Cache::load() })

    supervisor::run([
        supervisor::child(fn { refresh_loop(cache, config) }),
        supervisor::child(fn { http::listen(config.address) fn(req) { … } }),
    ]; strategy: supervisor::Strategy::OneForOne)
}
```

**`supervisor::run` runs the supervisor until it gives up.** It returns only then, and throws `supervisor::Escalated`, or a child's fatal error (below). Before it does, it stops every child in reverse order and their cleanups run. A supervisor in the background is `async(detached) fn { supervisor::run(…) }`; a child whose function calls `supervisor::run` is a supervisor below, and its giving up is a crash to the one above.

**The list's order is the start order and the dependency.** A child depends on every child before it; children start in list order and stop in reverse. The strategy says which siblings restart with a crashed child: `OneForOne` the child alone; `OneForAll` all of them; `RestForOne` the child and every child after it. Those that restart are stopped in reverse order and started in list order.

**A child's kind says which ends are restarted** (`restart:`): `Kind::Permanent`, the default, every end; `Kind::Transient` a panic or a thrown error, not a normal end; `Kind::Temporary` none, and a crash is reported.

**When, a policy decides** (`policy:`): a value implementing `supervisor::Restart`, whose `decide` gets the history of failures - how long the last attempt ran, how many failures this cycle has had, how long since its first - and answers `Immediate`, `Delay(d)` or `Escalate`. A child that ends with a **fatal** error (Part I 7.1) is not restarted and no policy is asked: the supervisor stops every child and throws that error itself, which ends the program as it would have: an `Exit`'s code, `1` for any other. `run` can fail with `supervisor::Escalated` and the fatal members of its children's error sets, which each child carries as a function value does (Part I 7.1); a `catch` takes one by naming its type ([ADR-351](adr/adr-351.md) D5). A child that wants a restart catches the type by name. `std`'s default restarts the first failure at once, then after a delay that grows, with jitter, up to a ceiling, starts a new cycle after an attempt that ran long enough, and gives up when a cycle lasts too long. The policy of the child that crashed decides for the siblings it takes along. `SharedMut::supervised` is rebuilt by the same policy; a door to it during a delay panics, and a value whose policy gives up stays poisoned (Part I 6.3).

**A child keeps no changeable state across a restart.** Its function is called again for every attempt. A binding it captures without `mut` is lent to every attempt, and a `Shared` handle is duplicated. A captured `mut` binding, or a value an attempt would keep, hand on or use up, is refused with `NK1229`; what must be fresh is built inside the function.

### 12.9. The Tasks of a Running Program (`task-view`)

**A program built with `task-view = "yes"` shows its tasks on a signal from outside** ([ADR-tasks-view-v1](adr/adr-tasks-view-v1.md), Part III 13.3). Built so, each task keeps a record: its number, the function it runs and the place it was started, the task that started it, and when (D2). Before each pause the program writes the place it waits at: the file and line, the call it waits in and that call's kind, timer, channel, task, lock, I/O or another call, and when the wait began (D3). The task writes its own record, and nothing waits for a lock to do so.

**`SIGQUIT` asks for the tasks** (D4; Ctrl+Break on Windows). The signal wakes one thread of the program, which writes the tasks as a tree, each under the task that started it, `main` at its root: each task running or waiting, and where it waits, in which call, of which kind, for how long (D5). The tree goes to `nikaia-tasks-PID.txt` in the temporary directory, and one line on standard error names the file. The program keeps running. `nikaia tasks PID` (Part III 13.2) sends the signal and prints the file.

**Built without it, a program carries nothing of it** (D1): `task-view = "no"`, the default, emits nothing for it, and the program is the one built without the key. `SIGQUIT` then does what the platform does with it.
