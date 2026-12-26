# ADR-check-tree-v1: `nikaia check --tree` writes a program's syntax tree as small binary files

**Status:** Accepted
**Date:** 2026-12-24; D1, D2, D6 and D8 amended and D9 added 2026-12-26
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
second command, `check --walk` (#5021), writes down the type checker's way through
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

The first form was option A, built as the first step (#5034, #5035). For the
compiler's own program it is hundreds of megabytes, too much for a web page.
The owner decided on 2026-12-26 that the compiler writes a compact binary form
(E) and a tool makes JSON of it for whoever wants to read it as text.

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

**E. A binary form of its own.** The fields of A, written in the order of the
tree. It needs a reader of its own, and D9 describes every byte so that one can
be written from it alone.

E, with A's document as what the tool `tools/check_json` prints (#5524).
Measured on the 360 files the check of `bounds_walk.nika` reads, by a script
that packed the JSON's nodes the way D9 does, without the path, the source's
hash, the line lengths and the written-out lines:

| | not packed | gzip | brotli |
| :--- | ---: | ---: | ---: |
| A, JSON | 278.4 MB | 23.9 MB | 21.5 MB |
| E, node by node (D9) | 10.71 MB | 4.35 MB | 3.98 MB |
| E, each field as a row of its own | 10.72 MB | 4.53 MB | 4.27 MB |

Node by node is as small as field by field or smaller, and is read in one pass.

## 4. Decision

### D1: A report of `nikaia check`, written into a folder

`nikaia check --tree FOLDER FILE` writes the tree of every file of the program
into FOLDER, which it makes where it is missing, and prints nothing of it.
Findings go where they always go and the exit status is the check's, so a
program with a type error still gets its tree. A program that cannot be parsed
has no tree, and nothing is written.

FOLDER gets `tree.index`, the list of the files, and `N.tree` for the file with
the number N in that list, from 0. A `tree.index` already there is removed
first and the new one is written last: a folder with an index is whole.

`--walk FOLDER` (ADR-check-walk-v1) may stand in the same call and name the
same folder. The two lists may number the files differently: a reader joins
them by path. A path may stand in both twice, for a package's file whose rules
that take a type are copied for the program (D4): its places in the one list are
those in the other, in order.

### D2: One entry per node, a parent before its children

These are the fields a node has, in the order `tools/check_json` prints them.
It prints one JSON document: `format`, and `files`, one entry per file with `file` (its
path), `sha256` (its source's, D9), `functions` (each with its name and, for the action of a grammar rule,
the rule) and `nodes`. The binary form (D9) holds the same and does not write
what follows from the rest: `at`, `up`, `nth`, and `line` nearly always.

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
`--walk` writes down.

The parser keeps no place for a type, a pattern and some of the parts. Such a
node has `start` and `end` `null` and the `line` of the nearest node above it
that has one, a pattern the line of its arm. The place can be filled in later
without a new version.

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
`__spread0`, which stands at the place of the value. A spread whose
width the checker cannot tell, in a refused program, stands as a `Call` of `..`.

`test` and `bench` blocks are left out. They are set aside after parsing, and
the numbers in `node` may have a gap where one stood. An option of its own may
add them later.

### D5: A place is named by file and node number

`node` is the number the parser gave the expression (ADR-383), the same in
every run on the same source. `check --walk` names its places by the same
`file` and `node`, and every number it writes is in this tree, those of the
prover's steps in a `test` or `bench` block apart (D4). A step always has a
place: where `start` and `end` are `null` here, it has those of the step it was
entered from. An expression the compiler built itself has `null`. `at` belongs to this document alone.

### D6: One version, and a reader refuses any other

Every file begins with a version byte, now 1. It is raised with every change of
the bytes (D9), a new field included: a reader that skipped a field it does not
know could not tell where the next one begins. A reader refuses another
version, and a node's bit it does not know.

The names in `part`, `kind`, `role` and `more` are text in the file. They
follow the compiler's tree and change with it, without a new version.

### D7: Data, not a library

The tree is written out, not handed to programs as a type of `std`: every change
of the compiler's tree would break them (#3666).

### D8: The compiler's own package through `lower-std`

`nikaia check` does not check the compiler's package. `nikaia lower-std --tree
FOLDER` writes the same files for it: every file of
`crates/nikaia-compiler/src`, in the order of their names, the path from the
directory the command runs in. It reads the sources and no more: it checks
nothing, lowers nothing, writes nothing outside FOLDER and uses no cache. A
file's tree is written and let go before the next is read, so that the memory
it takes is that of the largest file and not of the package. A file that cannot
be parsed ends the command, and no `tree.index` is written.

### D9: The bytes

A file is a sequence of bytes, read from the front; nothing is aligned. It is
made of these (`check_bytes.nika`, shared with `--walk`):

| | |
| :--- | :--- |
| number | at least 0, as LEB128: seven bits a byte, the low ones first, the top bit set where another byte follows |
| difference | a number `n`, written `2n`, or `-2n - 1` where `n` is below 0 |
| text | the length in bytes as a number, then the UTF-8 |

**`tree.index`**: the letters `NTIX`, the version byte, the count of the files
as a number, the paths as texts.

**`N.tree`**, in this order; every table begins with its count, and its entries
are numbered from 0:

| Part | Holds |
| :--- | :--- |
| head | the letters `NTRE`, the version byte |
| path | a text, the one in the index |
| source | the SHA-256 of the file as it was read, 32 bytes: a reader that shows the source beside the tree can tell that they belong together |
| lines | each line's length in bytes, its line end included |
| texts | every text used below, once |
| functions | the name's number in the texts; the rule's number in the texts plus 1, or 0 |
| combinations | `part` and `kind`, numbers in the texts; `role`, a number in the texts plus 1, or 0 for `null`; the bits, a number |
| further words | the values of `more`, each different one once (below) |
| nodes | the nodes in the order of D2 |

A **node** is the number of its combination, its level, and then the fields its
combination's bits name, in this order:

| Bit | Field | Written as |
| ---: | :--- | :--- |
| 1 | `node` | the difference to the last node that has one, at first to 0 |
| 2 | `start`, `end` | the difference of `start` to the last node that has one, at first to 0; then the length |
| 4 | `name` | its number in the texts |
| 8 | `value` | its number in the texts |
| 16 | `more` | its number in the further words |
| 32 | `fn` | its number in the functions plus 1, or 0 for `null`; written where it differs from the node before, at first from `null` |
| 64 | `line` | the line, where the rule below gives another |

A field without its bit is `null`, `fn` and `line` apart. An empty text is a
text and not `null`.

The **level** says where a node hangs: 0 under the node before it, 1 beside it,
2 beside that one's parent, and so on. The first node has level 0 and hangs
under the file. From it follow `at`, `up` and `nth`.

The **line** is the one `start` lies in. A node without `start` has the line of
its parent, and an item without one line 1.

A value of the **further words** is the count of its fields, and for each the
number of its name in the texts, a number for its kind, and what it holds:
0, a mark, nothing more; 1, a number in the texts; 2, a count and as many
numbers in the texts; 3, a count and as many differences, each to 0; 4, a count
and for each place a number in the texts plus 1, or 0 for `null`; 5, a count and
for each place 1 for a mark, or 0 for `null`. The last two are the lists that go
place by place with others, as the names of a function type's parameters.

## 5. Consequences

* The walk that writes the tree is Nikaia, a file of its own. A new variant of
  the tree does not build until the walk names it.
* The Rust added is the two switches and what passes them on.
* No JSON of the tree is written by the compiler. Whoever reads the JSON runs
  `tools/check_json` over the folder.
* The largest part of a file is one small number a field: a node takes a few
  bytes, where the JSON took several hundred.
* `more` (D2) and the copies of a rule that takes a type (D4) were decided when the
  walk was built and met them (`docs/supervisor.md`, *Language decisions*;
  #5054, #5053): D4 already had everything written in the tree, and the copies
  are the only form of such a rule the parser keeps.
* `shape` (D2) and the spellings that are one (D4) were decided the same way
  (#5202, #5201, #5203): the nesting is structure and the parser keeps it; the
  second spelling is none, and the parser drops it on purpose.
* The spread as the call written out (D4) was decided the same way: the walk
  goes over that call, and D5 has every number of the walk in this tree.
