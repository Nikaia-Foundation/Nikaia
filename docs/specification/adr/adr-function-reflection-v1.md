# ADR-function-reflection-v1: A Function and the Functions of a Struct Answer Questions About Themselves While the Program Is Built

**Status:** Accepted
**Date:** December 22, 2026
**History:** the records this one replaces are archived in [`docs/history/adr`](../../history/adr/README.md); read them only for how the decisions were reached
**Answers:** how a package reads the parameters of a function it is given, and
the functions of a value it is given, so that nobody describes them a second time
([#4631](https://github.com/Nikaia-Foundation/Nikaia/issues/4631))
**Supersedes / Related:** takes the decision on reading a function's parameters from the record before.
[ADR-304](adr-304.md): fields of a struct, and loops unrolled while building.
[ADR-type-kinds-v1](adr-type-kinds-v1.md): the kinds of a type.
[ADR-331](adr-331.md): attributes and defaults.
[ADR-service-v1](adr-service-v1.md) and [ADR-http-v1](adr-http-v1.md): what is built on it.

## 1. Question

A server turns the text of a request into the parameters of a function. For that
it has to know their names and types. A struct answers this for its fields
([ADR-304](adr-304.md)); a function and the functions of a struct do not. What do
they answer, and when?

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Java, C#, Python | reflection while the program runs | work at every start, errors that only a run finds, names kept in the binary | from memory, not checked |
| Rust | none; a macro reads the text of the function | a macro per framework, on every function | from memory, not checked |
| Zig | `@typeInfo` gives a function's parameter types while building, but not their names | names have to be written again | from memory, not checked |
| C++26 | reflection while building, names included | a notation of its own | from memory, not checked |

## 3. Options, weighed

### Option A — An attribute that generates code for the function it stands on

```nika
@http::handler
fn get(id: i64) -> Order throws { … }
```

### Option B — The bound says that questions may be asked, and a loop is unrolled

```nika
pub fn get[F: Fn](self, comptime path: String, handler: F) {
    for p in F::params { … }
}
```

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| A generating attribute | no: every function carries it | no | yes | a second way beside `T::fields` | the generated code is not what is read |
| **B questions to the type** | yes: the package asks | yes | yes: gone after building | the same as `T::fields` | an error names the parameter in the call |

A is rejected because the function that is read would have to say so.

## 4. Decision

### D1 — A function passed with the bound `Fn` answers its parameters while the program is built.

```nika
pub fn get[F: Fn](self, comptime path: String, handler: F) {
    for p in F::params { … }
}
```

| | What it is |
| :--- | :--- |
| `F: Fn` | a bound: `F` is a function, a lambda or a named one, whose parameters may be asked |
| `F::params` | its parameters in order, a list known while building; a loop over it is unrolled ([ADR-304](adr-304.md)) |
| `p.name` | the parameter's name, as text |
| `p.ty` | its type ([ADR-type-kinds-v1](adr-type-kinds-v1.md)) |
| `p.default` | its default as a build-time value, or `null` |
| `p.attribute(X)`, `p.attributes(X)` | its attributes ([ADR-331](adr-331.md)) |
| `F::result` | the result type; `F::result::fields` is its fields where it is a struct, walked as `T::fields` is ([ADR-304](adr-304.md)) |

`T::kind` of a function type is `Fn(F)`, which changes
[ADR-type-kinds-v1](adr-type-kinds-v1.md) D3; `NK1232` is retired.

### D2 — A type parameter bound by `Struct` answers the functions of the struct, `S::functions`.

```nika
fn describe[S: Struct](service: S) {
    for f in S::functions { println(f.name) }
}
```

| | What it is |
| :--- | :--- |
| `S::functions` | the functions declared `pub` with `self` in the `impl` blocks of the struct itself, in the order they are declared; a loop over it is unrolled |
| `f.name`, `f.doc` | the name and the documentation, as text |
| `f.params` | the parameters after `self`, each as in D1 |
| `f.result` | the result type |
| `f.attribute(X)`, `f.attributes(X)` | its attributes ([ADR-331](adr-331.md)) |
| `f.changes` | whether it changes something or only reads ([ADR-service-v1](adr-service-v1.md) D3), a `bool` |

Functions that are not `pub` are not in the list: outside their package they do
not exist. Functions of a trait are not in it either; they belong to the trait.

### D3 — A function from the list is called with a lambda that gives each parameter's value.

```nika
let result = f.call(service) fn(p) { read_value[p.ty](request, p.name) }
```

The lambda is unrolled once per parameter and gives a value of type `p.ty`. An
error it throws ends the call before the function runs. A function that takes
`mut self`, or has type parameters of its own, can be listed and not called.

## 5. Consequences

* A server, a command line or a test tool reads functions as they are, and
  every package can write one.
* An error in unrolled code names the function and the parameter it was
  unrolled for.
* **What it costs:** one copy of the reading code per function that is read, in
  the binary and in the time to build it.

## 6. What this does not decide

* The functions of a trait, and functions without `self`.
* The functions of a package as a list.
