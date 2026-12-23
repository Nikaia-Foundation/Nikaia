# ADR-source-place-v1: `meta::here()` Is the Place It Is Written at, as One Value; as an Option's Default It Is the Place of the Call; `meta::package()` Is the Package It Is Written in

**Status:** Accepted
**Date:** December 23, 2026
**Answers:** how a program writes *Line 10 of file src/foo.nika* without a
macro, and what else it may ask about the place it stands at (owner,
2026-12-23)
**Related:**
[ADR-304](adr-304.md) D1 (`comptime` is the only mechanism, there is no macro system);
[ADR-option-default-v1](adr-option-default-v1.md) D2, D8 (a default is evaluated once; the one that is the call's);
[ADR-310](adr-310.md) D1, D2 (`asset("…")`, a call the compiler answers; a path stays inside the project);
[ADR-300](adr-300.md) D9 (the table that names the `.nika` line of an abort);
[ADR-021](adr-021.md) D7 (what a cache key may not hold: absolute paths, a build's time)

## 1. Question

**How does a program learn the file, the line and the function it stands in, or
was called from, and the name and version of its package?**

A log line, a test helper and a check a program writes itself all want to name
the line that called them. An abort does (ADR-300 D9); nothing a program writes
can. Without an answer the caller writes the line by hand, and the next edit
above it makes it false.

## 2. How others do it

From memory, not checked.

| Language | Its answer | What it costs there |
| :--- | :--- | :--- |
| C | `__FILE__`, `__LINE__`, `__func__`, joined in a macro with two levels of `#` | a function cannot learn its caller; every wrapper is a macro |
| Rust | `file!()`, `line!()`, `module_path!()`; `#[track_caller]` with `Location::caller()`; `env!("CARGO_PKG_VERSION")` | two mechanisms, and an attribute on every function between |
| C++20 | `std::source_location::current()`, the call's place as a default argument | one default evaluated unlike a reader may expect |
| Swift | `#fileID`, `#line`, `#function`, the call's as a default argument | one parameter per fact, repeated by every wrapper |
| Zig | `@src()`, one struct | no caller's place; it is passed by hand |

What transfers: one value for all facts (C++, Zig), and the caller's place as a
default (C++, Swift). What does not: a macro, and an attribute that changes how
a function is called.

## 3. Options, weighed

| Option | Why it lost / won |
| :--- | :--- |
| Nothing; the caller passes the line | false after the next edit, and nobody notices |
| One function per fact: `file()`, `line()`, `function()` | a wrapper hands on as many options as there are facts, and a new fact changes every signature |
| An attribute on the function, as `#[track_caller]` | the signature does not show what the body reads; it hides an argument |
| A bare word `here()`, as `asset("…")` | takes a common name from every program |
| **`meta::here()`, one struct, the call's place as a default** (chosen) | `meta` already holds what a program asks about itself (`meta::Field`, `meta::capture`); the option stands in the signature, a caller may pass another place, and a wrapper hands on one value |

Under [ADR-258](adr-258.md): who does not write it pays nothing; who does pays
one value the build fixed; the compiler writes the line, not the developer; and
the one rule that differs, D3, is written at the option it holds for.

## 4. Decision

### D1 — `meta::here()` is the place it is written at, a `meta::Place`.

The compiler answers it while the program is built. It stands wherever an
expression does, in a `comptime` too. `meta::Place` is an ordinary struct of
`std`, unlike `meta::Field`: it is kept, compared, returned and read while the
program runs, and it copies.

| Field | Type | Holds |
| :--- | :--- | :--- |
| `file` | `String` | the file, from its package's root, with `/`: `src/net/client.nika` |
| `line`, `column` | `i64` | where the call begins, from 1; a column counts as a diagnostic's does |
| `function` | `String` | the named function around it, `fetch`; a method with its type, `Client::fetch`; empty at item level |
| `module` | `String` | the module, `net::client`; empty in the package's root |
| `package` | `String` | the package's name from its manifest; empty for a file run without one |

A lambda has no name: `function` is the function the lambda is written in.
Every text is fixed by the build.

### D2 — A path never names the machine.

`file` starts at the root of the package it belongs to, a dependency's too, and
`package` tells the two apart. An absolute path would make two machines build
two programs and tell the reader of a log where the builder's home is.

### D3 — As an option's whole default, it is the place of the call.

```nika
fn log(text: String; at: meta::Place = meta::here()) throws {
    println(f"{at.file}:{at.line}: {text}")
}
```

A call that leaves `at` out gets its own place. This is
[ADR-option-default-v1](adr-option-default-v1.md) D8, the one default that is not
evaluated where it is declared: evaluated there it would name the line of `log`
itself, which nobody asks for. The ledger records the default as
`meta::here()`, so a caller in another package gets its own place too. Only the
whole default is: a default that holds `meta::here()` as a part
(`f"{meta::here().line}"`, a field default) is refused with `NK1127`, since it
could be read either way.

It reaches one call up. A wrapper hands its own `at` on, `log(text; at: at)`.

### D4 — `meta::package()` is the package it is written in, a `meta::Package`.

`name` and `version`, both `String`, as the manifest writes them; both empty
for a file run without a manifest. It is a build-time value like any other: as a
default it is the declaring package's.

### D5 — A build's time and its commit are not among them.

Either makes two builds of one source differ, and the commit is missing where
no repository is. A program that wants one is given it by whoever builds it.

## 5. Consequences

* The C exercise is `f"Line {at.line} of file {at.file}"` in a function with
  the option `at`; no macro is needed.
* **What it costs.** A line that moves changes the code of a function that asks
  for its place, so an edit above it rebuilds that function. A function that
  does not ask is untouched.
* The panic hook's location (Part I 7.2) is a `meta::Place`, so a program
  describes a place in one way.

## 6. What this does not decide

* **The chain of callers.** That is a stack trace, which costs while the program
  runs (Part I 7.1).
* **The base name of a file.** It is an operation on text, not a fact about the
  program.
