# parser-generator: the grammar generator, written in Nikaia

The package `parser_generator` turns a grammar into Rust: its reader, its
checks and its code generator. It reads a `grammar! { }` block of the notation
below and writes the parser as plain functions over the runtime in `runtime/`,
or refuses the grammar with a message. **The Nikaia compiler expands every
`grammar` of a program with it** (#3925). The runtime is a package of its own,
which `lower-std` lowers and `nikaia-std` compiles as its module
`parser_runtime` (#3931). The compiler and the tools take the generator by
path; std does not need it.

The reader and the checks began as a port of the Rust crate winnow-grammar
(keywan-ghadami/winnow-grammar#85, moved here by #4133, followed up to 7529c64
by #5746), and its notation is still the one read. What is written is this
package's own since #5902: each pattern is an expression with `input` in scope,
a sequence is a block of steps, and nothing of winnow or winnow-grammar is
named ([ADR-grammar-lowering-v2](../../docs/specification/adr/adr-grammar-lowering-v2.md)).

`src/` is the library: `expand(tokens(text))` is a grammar's Rust and its
warnings, for the caller to say, or the refusal thrown. `cli/` is a program
over it, a package of its own, so that the compiler links no command line.

## How a grammar is written

A Nikaia program writes a grammar as a `grammar` item that ends with
`} eod`, enters it through an `entry rule` and passes values to rules as to
functions: [ADR-grammar-syntax-v1](../../docs/specification/adr/adr-grammar-syntax-v1.md)
holds that syntax, and Part II 10.8 lists what a pattern may contain. The
compiler lowers such a grammar to the engine's notation, which this package
reads. In that notation a grammar is a set of rules, each a name, a return
type and alternatives, each alternative a pattern and an action in Rust
(`examples/calc.grammar`):

```text
grammar! {
    grammar Calc {
        use super::Expr;

        pub expr -> Expr =
            l:expr "+" r:term -> { Expr::Add(Box::new(l), Box::new(r)) }
          | t:term -> { t }

        term -> Expr =
            l:term "*" r:atom -> { Expr::Mul(Box::new(l), Box::new(r)) }
          | a:atom -> { a }

        // A number, a name, or an expression in parentheses.
        atom -> Expr # "operand" =
            n:i64          -> { Expr::Num(n) }
          | name:ident     -> { Expr::Var(name) }
          | paren(e:expr)  -> { e }
    }
}
```

`l:expr` binds what a rule returned, `"+"` is a literal, `i64` and `ident`
are built-in parsers, `paren(..)` a delimited group, and `# "operand"` the
name an error uses for what was expected. The notation is winnow-grammar's
(its `SYNTAX.md`).

## Where the Rust went

| winnow-grammar | here |
| :--- | :--- |
| `winnow-grammar-model/src/parser.rs` (the DSL, read through `syn`) | `src/parser.nika`, over the tokens of `src/rust.nika` |
| `winnow-grammar-model/src/model.rs`, `model/backend.rs` | `src/model.nika`, `src/builtins.nika` |
| `analysis.rs`, `first_bytes.rs`, `frame.rs`, `stream.rs`, `validator.rs` | `src/analysis.nika`, `first_bytes.nika`, `frame.nika`, `streams.nika` and `keeps.nika`, `validator.nika` |
| `recover.rs` | `src/recover.nika` |
| `winnow-grammar-macros/src/codegen/{mod,rule,expr,variants,edge,fixed,fields,stream}.rs` | `src/codegen.nika`, `codegen_rule.nika`, `codegen_expr.nika`, `codegen_variants.nika`, `codegen_edge.nika`, `codegen_fixed.nika`, `codegen_fields.nika`, `codegen_stream.nika` |
| `quote!`, `syn`'s printing, `proc_macro`'s `to_string` | `q`, `ty_toks`, `expr_toks`, `display`, `rustc_display` in `src/codegen.nika` |

The package has about 18,900 lines of Nikaia, against about 16,800 lines of
Rust in the files it replaces.

## Running it

In `cli/`, with WG a checkout of keywan-ghadami/winnow-grammar (whose checks
and tests the package is held against):

```sh
nikaia run -- expand ../examples/calc.grammar       # each grammar! of the file as the Rust it expands to
nikaia run -- check  ../examples/recursion.grammar  # each grammar! read and checked: the macro's error, or nothing
nikaia run -- show   ../examples/calc.grammar       # each grammar! as the reader read it, written back
nikaia run -- transplant WG/tests/args.rs        # the file with each grammar! replaced by its expansion
nikaia test                                      # tests/: show, check and expand on the examples, a field run, an empty `WS`, `recover` with and without a value, and `keep:`
../compare.sh WG                                 # every grammar! of the crate: the same are refused, in the same words
../transplant.sh WG                              # the crate's tests on this package's Rust and runtime
```

```text
$ nikaia run -- check ../examples/recursion.grammar
=== 0
error: Indirect left recursion detected (unsupported): a -> b -> a
```

## How it is checked

**`compare.sh`** takes every file of the crate's `tests/`, `tests/ui/`,
`benches/` and `examples/` that holds a `grammar!` and compares the verdict of
the reader and the checks (`check`) with the crate's own (`oracle/`, built from
the checkout that `compare.sh` links as `oracle/crate`): a grammar the macro
refuses is refused here with the same message. Result: **133 of 133 files the
same** (winnow-grammar 7529c64). The Rust itself is not compared: it is not the
macro's any more.

**`transplant.sh`** is the proof that the Rust means the same. It replaces each
`grammar!` in the crate's tests with the generator's Rust and runs them over
the runtime in Nikaia. The Rust around a grammar stays as the crate has it; the
names it writes of the two crates are two small crates over the runtime
(`transplant/`). The head of the script says what is left out, and why.

Result: **585 tests pass, none fails** (winnow-grammar 7529c64).

## What the package does not carry

* **Spans.** The package's tokens have no source positions. Where the macro
  reports an error at a place in the grammar, the package reports the same
  message without the place. `transplant` writes a refused grammar as a
  `compile_error!` without the macro's span.
* **Hygiene.** A name the generator binds cannot be told apart from a
  grammar's own once written into a text: a label `i` handed to a rule was the
  input of the step around it (#3925). So every local the generator binds
  begins with `__` (`__wgl_result`). `input`, `_state` and `_span` are the
  notation's words for an action and keep their names.
* **Unusual characters in literals.** `escape_debug` covers the controls, the
  C1 block and the soft hyphen. Other characters Rust counts as not printable
  (`char::escape_debug` uses a full table) are written as they are. None
  occurs in the crate's grammars.

## The interpreter, gone

An earlier version of the port had its own reader, checks, a
generator over plain `winnow` and an interpreter (`run.nika`) that walked a
grammar over an input. It is removed:

* **The crate has no interpreter**, so there is nothing of it to port. This
  port is the crate's macro, checked against it.
* **The interpreter could not run a grammar as the crate means it.** Actions,
  guards and computed bounds are Rust, so it could only build a tree of what
  the actions would have been given. `#[stream]`, `#[frame]`, `fold`,
  `par_fold`, `recover`, `state`, interning and byte input were read but not
  run.

The generated code runs all of it, as `transplant.sh` shows.

## Findings in Nikaia

The language carried the whole port, and the compiler met defects on the
way: each an internal error, a wrong refusal or a warning about code it did
not write, each fixed in Nikaia with a test. Most are listed below. The five
found first are in the history of keywan-ghadami/winnow-grammar#85 (a binding
named `gen`, `text(..)` over unlike alternatives, a user type named `ParseError`,
lifetimes of `ref` parameters, a grammar called on a `Text`).

* Keeping and lifetimes: #3730, #3731, #3738, #3780 (the keep plan put an
  owned `String` a variant moves into the function's keep).
* Copyable values behind references: #3734, #3735, #3736, #3737.
* Hash maps in public signatures and their seeds: #3733, #3750, #3751,
  #3752, #3777, #3778, #3779, #3781, #3782, #3783.
* Warnings about code the program did not write: #3801 (a `let` over a field
  of `self` refused as a move, NK1131, while NK1350 asked for exactly that),
  #3802 (a `match` subject lowered in parentheses, rustc's `unused_parens`),
  #3803 (an `Ok(())` after a body that has already left, rustc's
  `unreachable`).

The package builds without a warning.
