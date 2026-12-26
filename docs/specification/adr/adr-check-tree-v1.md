# ADR-check-tree-v1: `nikaia check --tree` prints a program's syntax tree as JSON

**Status:** Accepted
**Date:** 2026-12-24
**Answers:** How does a tool get the syntax tree of a Nikaia program as data?
**Supersedes / Related:**
[ADR-383](adr-383.md): the parser numbers the expressions of a file; this
output names them by those numbers.
[ADR-340](adr-340.md): what a node's identity is.
[ADR-platform-layer-v1](adr-platform-layer-v1.md): the switch on the command
line, and nothing else, is Rust.

## 1. Question

The compiler reads a program into a tree and shows it to nobody.
`check --constructs` lists which forms a file contains, not how they are
nested. The first reader is the website: it draws a program's tree as a
landscape. A viewer, a metric or a teaching page would need the same data. A
second command, `check --walk` (#5021), prints the type checker's way through
the program, and its steps have to be found in this tree.

## 2. How others do it

All from memory, not checked.

| Tool | Its answer | What is taken or left |
| :--- | :--- | :--- |
| ESTree (JavaScript) | nested JSON, one object per node with its kind and place | the shape many tools share; the depth of the JSON is the depth of the program |
| Python, `ast.dump` | text in the form of constructor calls | readable, but each reader writes a parser for it |
| Clang, `-ast-dump=json` | nested JSON with an id per node | ids that change from run to run cannot be shared by two outputs |
| tree-sitter | S-expressions for people, a cursor for programs | short to read; places and names need additions of its own |
| Go, `go/ast` | a library, no output format | needs the compiler's language to read it |

## 3. Options, weighed

**A. JSON, a flat list of nodes, each naming its parent.**

**B. JSON, nested.** Reads like the program, but a long chain of operators
nests as deep as it is long, which some JSON readers refuse, and finding one
node by its number needs a walk through the whole.

**C. S-expressions.** The shortest to read. No common reader in a browser or a
script language, and no agreed way to write a field's name.

**D. YAML.** The same data as JSON with several ways to write each value, and
no reader in a browser.

| | A | B | C | D |
| :--- | :--- | :--- | :--- | :--- |
| read without a parser of one's own | yes | yes | no | some |
| any depth of program | yes | no | no | no |
| a node found by its number | at once | by a walk | by a walk | by a walk |
| the form of the compiler's other data output | yes | yes | no | no |
| read by eye | poor | fair | good | fair |

A. Reading by eye is not what it is for; a view for people can be written from
it.

## 4. Decision

### D1: A report of `nikaia check`

`nikaia check --tree FILE` prints one JSON document on standard output.
Findings go where they always go and the exit status is the check's, so a
program with a type error still gets its tree. A program that cannot be parsed
has no tree, and no document is printed.

The document holds `format`, the number 1, and `files`, one entry per file of
the program. An entry has `file` (its path), `functions` (each with its name
and, for the action of a grammar rule, the rule) and `nodes`.

### D2: One entry per node, a parent before its children

| Field | What it says |
| :--- | :--- |
| `at` | the node's number in this list, from 0 without a gap |
| `up` | the `at` of its parent, or `null` for an item of the file |
| `nth` | its place among its parent's children, from 0; for an item, among the file's items |
| `role` | what it is to its parent (D3), or `null` for an item |
| `part` | `item`, `stmt`, `expr`, `type`, `pattern`, `grammar`, or `other` |
| `kind` | the name of the tree's variant (`Let`, `Call`, `Binary`), or of its struct where it has no variants (`Type`, `MatchArm`, `FnArg`) |
| `name` | the name or operator it carries as written: `a`, `println`, `+`; else `null` |
| `value` | the value of a literal, as text; else `null` |
| `more` | the words, marks and further names written with it, else `null` (below) |
| `node` | the parser's number for an expression (D5), else `null` |
| `fn` | the function it belongs to, an index into `functions`, or `null` |
| `line` | its line, from 1 |
| `start`, `end` | its place in the file in bytes, or `null` (D4) |

The order is the order of the tree: a node, then its children with all that is
below them. For

    fn main() {
        let a = 1 + 2
        println(a)
    }

the nodes are `Fn`, below it `Let` with the `Binary` `+` and its two `LitInt`,
and the statement `Expr` with the `Call`, below which stand two `Variable`.

A statement binding several names has them in `name`, joined by `, `.

`more` holds what is written with a node and is neither a node nor its `name`
or `value`: `pub`, `mut`, `sync`, `throws`, a type's `ref` and `?`, the alias
of a `use`, the name after `catch`, the traits a type parameter is bound by. It
is an object with the names of the tree's fields (D3), in the order the tree
declares them, and holds only what is written: a word or mark is `true`, a name
is text, several names are a list. `T: Hash` has `{"bounds": ["Hash"]}`, a
`pub fn` that `throws` has `{"is_public": true, "can_throw": true}`. A field
the compiler fills for itself, which nothing in the source says, is not in it.

Names bound in nested brackets have `shape`, a list of numbers, in `more`: the
nesting read from the left, a bracket as the count of its parts and a name as
0. `let (a, (b, c)) = ...` has `{"shape": [2, 0, 2, 0, 0]}`. One name, and
brackets with names only, have no `shape`. A variant written there, which the
checker refuses (`NK1259`), is `[-1]`.

### D3: `role` is the name of the field

`role` is the name of the field of the parent that holds the node, as the
compiler's tree declares it: `cond`, `then_branch` and `else_branch` of an
`If`, `lhs` and `rhs` of a `Binary`, `func`, `args` and `config` of a `Call`,
`ty` and `value` of a `Let`. No second set of names is kept that could
disagree with the tree.

A field that holds a list gives each of its nodes the same `role`; `nth` keeps
them apart. A block that is a field is not a node: its statements stand under
the parent, with the field's name as their `role` (`body`, `else_branch`). A
block that stands as an expression is a node, `Block`.

A variant that names no fields has these: one node is `value`, several of one
list are `items`, and the options of `async` and `select` have the names they
are written with (`within`, `limit`, `admission`, `on`, `race`).

### D4: Everything written is in it, tests apart

Items, statements, expressions, types where they are written, patterns, the
rules of a grammar, and the parts between them (arms, parameters, fields)
are nodes. A type the program does not write is not in the tree: it is what
`--walk` prints.

The parser keeps no place for a type, a pattern and some of the parts. Such a
node has `start` and `end` `null` and the `line` of the nearest node above it
that has one, a pattern the line of its arm. The place can be filled in later
without a new `format`.

A grammar rule that takes a type (`rule Value[T] -> T`) is in it as the parser
hands it on: one copy for each type it is used with, named like `Value__i64`,
each with the place of the written rule. The written rule itself is not a node.
The copies are what the type checker walks. The expressions in them were built
by the compiler, so their `node` is `null` (D5).

Two spellings the parser reads as the same thing are the same in the tree: a
receiver `self` and `ref self`, `mut self` and `ref mut self`, and a `mut`
parameter with or without `ref` before its type. The tree says what the program
means there, and not which of the two was written.

A spread in a call (`f(..t)`, ADR-call-spread-v1) is in it as the call written
out, which is what the checker walks: its fields stand at the place of `..t`,
and where the value is bound first, a `Block` binds it to a name like
`__spread0`, which stands at the place of the value. A spread whose width the checker cannot tell, in a refused program,
stands as a `Call` of `..`.

`test` and `bench` blocks are left out. They are set aside after parsing, and
the numbers in `node` may have a gap where one stood. An option of its own may
add them later.

### D5: A place is named by file and node number

`node` is the number the parser gave the expression (ADR-383), the same in
every run on the same source. `check --walk` names its places by the same
`file` and `node`, and every number it prints is in this tree, those of the
prover's steps in a `test` or `bench` block apart (D4). A step always has a
place: where `start` and `end` are `null` here, it has those of the step it was
entered from. An expression the compiler built itself has `null`. `at` belongs to this document alone.

### D6: The form may grow

A field or a node of a new `part` may be added under the same `format`; a
reader skips what it does not know. `format` is raised when a field is removed
or its meaning changes. The names in `kind` and `role` follow the compiler's
tree and change with it, without a new `format`.

### D7: Data, not a library

The tree is printed, not handed to programs as a type of `std`: every change
of the compiler's tree would break them (#3666).

### D8: The compiler's own package through `lower-std`

`nikaia check` does not check the compiler's package. `nikaia lower-std --tree`
prints the same document for it: every file of
`crates/nikaia-compiler/src`, in the order of their names, `file` as the path
from the directory the command runs in. It reads the files and no more: it
checks nothing, lowers nothing, writes no file and uses no cache. The document
is written file by file, so that the memory it takes is that of the largest
file and not of the package.

## 5. Consequences

* The walk that prints the tree is Nikaia, a file of its own. A new variant of
  the tree does not build until the walk names it.
* The Rust added is the two switches and what passes them on.
* A compiler's tree this complete is large: several hundred bytes a node.
* `more` (D2) and the copies of a rule that takes a type (D4) were decided when the
  walk was built and met them (`docs/supervisor.md`, *Language decisions*;
  #5054, #5053): D4 already had everything written in the tree, and the copies
  are the only form of such a rule the parser keeps.
* `shape` (D2) and the spellings that are one (D4) were decided the same way
  (#5202, #5201, #5203): the nesting is structure and the parser keeps it; the
  second spelling is none, and the parser drops it on purpose.
* The spread as the call written out (D4) was decided the same way: the walk
  goes over that call, and D5 has every number of the walk in this tree.
