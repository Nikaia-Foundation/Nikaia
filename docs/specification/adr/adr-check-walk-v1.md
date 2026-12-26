# ADR-check-walk-v1: `nikaia check --walk` writes the checker's way through a program and what it worked out at each place

**Status:** Accepted
**Date:** 2026-12-24, D1, D6, D8 and D10 of 2026-12-26 (#5524)
**Answers:** How does a reader or a tool see which places the type checker
visited, in which order and how often, and the calculation that gave each type?
**Supersedes / Related:**
[ADR-383](adr-383.md): the parser numbers the nodes of a file; the numbers this
output names.
[ADR-340](adr-340.md): what a node's identity is.
[ADR-platform-layer-v1](adr-platform-layer-v1.md): the switch on the command
line, and nothing else, is Rust.

## 1. Question

The checker keeps its findings and the facts later steps need. Its way there is
lost: which expression it entered first, which one it checked a second time, and
what it compared to reach a type. `check --constructs` lists what a file
contains, not what the checker did with it.

The first reader is the website: it draws a program's tree as a landscape and
lets a figure follow the checker through it. That needs the whole way, repeated
visits included, and a number both outputs share, so that a step finds its place
in a tree some other command wrote.

## 2. How others do it

All from memory, not checked.

| Tool | Its answer | What it lacks here |
| :--- | :--- | :--- |
| rustc, `-Zdump-mir`, `RUSTC_LOG` | the result per stage, or a free-text log | the log has no stable form and no node numbers |
| TypeScript, `--generateTrace` | JSON of the time spent per checked node, and a list of types | times, not the calculation |
| GHC, `-ddump-tc-trace` | text of every constraint and its solution | made for its developers; no form a tool can read |
| Lean 4, info trees | each piece of syntax with its elaborated type, for the editor | the last result per place, repeats merged |

## 3. Options, weighed

**A. The checker records its steps when asked, and `check` writes them out.**

    nikaia check --walk walks main.nika

**B. A `std` package that hands a program the tree and the types.** The syntax
tree would become a public type of `std`, and every change of the compiler's tree
a break for its users. #3666 refused it for that reason.

**C. A tool that works the steps out from the finished types.** It sees neither
the order nor a repeated visit nor an attempt that failed, which is what is
asked for.

| | A | B | C |
| :--- | :--- | :--- | :--- |
| shows what really happened | yes | the tree only | a guess |
| public surface | one report | the whole tree | one tool |
| cost of an ordinary check | one test per place | none | none |

A is the only one that answers the question.

## 4. Decision

### D1: A report of `nikaia check`

`nikaia check --walk FOLDER FILE` writes the walks into `FOLDER`, which is made
where it is missing, as small binary files (D10). What the command prints and
its exit status are the check's. A program with
findings still gets its walk. What a cache holds is not used in place of a walk
that was asked for.

The compiler prints no JSON of it: for a large program that is a thousand times
the bytes, and nearly all of them say again what stood there before. A tool of
the repository reads the files and prints the document:

    nikaia run tools/check_json.nika -- FOLDER

The document holds `files`, one entry per file of the program. An entry has
`file` (its path), `functions` (each with its name and, for the action of a
grammar rule, the rule) and `walks`. D2, D3, D7 and D9 name the fields as the
document has them.

### D2: Every visit is a step

A **walk** is one pass of the checker over the file. The checker makes several,
and each stands in `walks` in the order they began. Its `for` says what the pass
was made for:

| `for` | What the pass does |
| :--- | :--- |
| `ledger` | works out what each function promises its callers: what it may throw, whether it pauses, what it borrows |
| `instantiations` | finds the types each generic function is used with |
| `propagation` | finds the calls whose errors are passed on to the caller |
| `check` | checks the types and reports the findings |

Beside `for` a walk has `worker`, `began` and `ended` (D7), and it holds
`steps`. A step is one entry into an expression, in the order of entry. An expression entered again is another step; nothing is merged.

| Field | What it says |
| :--- | :--- |
| `step` | its number in the walk, from 0 |
| `up` | the step it was entered from, or `null` |
| `pass` | which visit to this node it is within the walk, counted from 1 |
| `node` | the node's number (D4), or `null` for a node the compiler built |
| `start`, `end`, `line` | the place in the file, in bytes and as a line |
| `code` | the source of that place, where the tool is given the sources with `--source FOLDER` |
| `kind` | the name of the tree's variant: `Call`, `If`, `Binary` |
| `fn` | the function, an index into `functions`, or `null` |
| `type` | the type that came out |
| `calc` | what was worked out here (D3) |

### D3: The calculation, attempts that failed included

`calc` lists what the checker worked out at the step, in order. Each entry has
`after`, the number of steps entered when it happened, so it can be placed among
the steps below it. An entry is one of:

| `is` | Its fields |
| :--- | :--- |
| `compare` | `found`, `expected`, `fits` |
| `bind` | `variable`, `type`: a type variable was filled |
| `operator` | `left`, `operator`, `right`, `result` |
| `join` | `types` of the branches or arms, `result`: their common type, or `null` |
| `field` | `of`, `name`, `type` |
| `text` | `parts`: the types of the values put into a text |

A comparison that did not fit is listed as one that did, with `fits` false.

### D4: A place is named by file and node number

`node` is the number the parser gave the node (ADR-383): from 0 in each file, in
the order the nodes stand in the input, a node before its children. It is the
same in every run on the same source. Any other output of the tree names its
nodes with these numbers, so a step finds its place by `file` and `node`. The
numbers belong to one text: an edit may move them.

A program that spreads a tuple in a call (`f(..t)`, ADR-call-spread-v1) is read
a second time, once the checker knows how wide the tuple is, and the call
written out has other nodes. The walks over the first reading are dropped: the
document holds the walks over the tree the program is compiled from, which is
also the tree `--tree` prints (ADR-check-tree-v1 D4).

### D5: Not asked, nothing recorded

Without the switch the checker keeps no step and builds no text for one. What
is left is one test of a flag per place, and the compile rows of the performance
gate stay within their limit.

### D6: The form may grow

A field of the document, a `calc` kind or a `for` may be added, and a reader of
the document skips what it does not know. The files are stricter, since a reader
cannot skip bytes it does not understand: each begins with the version of its
form, any change of the form raises it, and a reader refuses a version it does
not know. The names of `kind` follow the compiler's tree and change with it.

### D7: Which passes ran at the same time

The checker hands whole files to several workers, the largest first, and a
worker that is done takes the next one. Within a walk one step follows another;
two walks may run at the same time. A walk says so with three numbers:

| Field | What it says |
| :--- | :--- |
| `worker` | who made the walk, counted from 0; two walks of one worker are either apart or one lies wholly inside the other |
| `began`, `ended` | its place in the order of the whole command: one count, raised each time a walk begins or ends |

Two walks of different workers ran at the same time where each began before the
other ended. A walk inside another walk of the same worker is a detour: a file
whose function walks a type's fields asks every other file which types it is
used with, so an `instantiations` walk over those files happens in the middle of
its own walk. The outer walk stands still meanwhile and goes on afterwards.

The count is an order and no time: how long a walk was is seen in its steps. The
three numbers depend on the machine and may differ from run to run, and with
them the order of a file's walks where another file's detour is among them.
Which walks a file has and their steps do not differ. A program checked by one worker has
the same fields, with `worker` 0 throughout.

### D8: The compiler's own package

`nikaia check` does not check the compiler's `.nika` files; `nikaia lower-std`
does, each file right before it is lowered, on the same worker.
`nikaia lower-std --walk FOLDER` writes the same files for that package: every
walk made on the way, the check's and the lowering's. It answers no file from a
cache and writes no lowered file. `node` counts as in D4, so a tree of the same source fits
both commands.

The files of one source file are written as soon as its walks are complete, so
the command never holds the whole package's.

### D9: The prover's walks stand beside the checker's

After the checker the prover goes through the bodies, to show that an index is
inside its list and that a type's rules hold. It goes through a body more than
once: first to collect what a loop writes, then to prove with it, and again with
more help where something stayed open. Every such pass over one body is a walk of
its own, written by `check --walk` and by `lower-std --walk`. It stands in the
same `walks`, in the order it began, with `worker`, `began` and `ended` from the
same count.

Its `for` is one of two:

| `for` | What the pass does |
| :--- | :--- |
| `gather` | collects what the body's loops may write; its proofs are not kept |
| `prove` | asks whether each place holds; where an assumption about a loop falls, the body is proved again without it, as the next walk |

and it has three fields a walk of the checker has not:

| Field | What it says |
| :--- | :--- |
| `answers` | `kept`: only answers the program's proof file holds are taken; `searched`: an open question goes to the solver |
| `through_loops` | whether the pass proves through loops, as the search for panics needs it |
| `opened` | whether the `pub` fields of `pub` types count as written by anyone |

A step is as in D2, with the `node`, `start`, `end` and `fn` the checker's steps
have at the same place. A statement has no number in D4's sense: its `node` is
`null` and `start` and `end` place it. `type` is `null` and `calc` is empty, for
the prover works out no type. Instead a step carries three counts of its own
questions; those of an inner step are not counted again in the outer one:

| Field | What it counts |
| :--- | :--- |
| `asked` | the questions put at this place |
| `solver` | those of them neither answered before in the same body nor plain from the facts at hand |
| `proved` | those of `asked` that were answered yes |

A kept result of the prover is not used in place of a walk that was asked for
(D1), and nothing is recorded without the switch (D5). There is no switch of its
own: on the compiler's package, the largest there is, the solver gets about four
hundred thousand questions, and a reader that wants the checker alone skips the
two names above.

### D10: The files

`FOLDER` holds `walk.index` and, for each source file `N` counted from 0,
`N.walk` with the way and `N.facts` with what was worked out on it. A page that
only follows the way loads the first alone. `walk.index` is written last, and
that of an earlier run is removed before the first `N.walk` is written: a folder
with an index is whole. Other files of an earlier, larger run stay; the index
says how many count.

**What the parts are made of.** A *number* is not negative and written in groups
of seven bits, the lowest first; every byte but its last has the top bit set. A
*signed* number `n` is the number `2n`, or `-2n - 1` where `n` is negative. A
*text* is the number of its bytes, then UTF-8. A *list* is the number of its
entries, then the entries. A *name* is a number, the place of a text in the
file's own list of texts. *One more* means that the number is raised by one, so
that 0 can say there is none. Each file begins with four letters and a byte for
the version, 1.

**`walk.index`**, `NWIX`: the list of the source files' paths, as texts.

**`N.walk`**, `NWLK`:

1. the source file's path, a text, then the 32 bytes of the SHA-256 of what
   stands in it, with no length before them;
2. the list of texts;
3. the list of functions: its name, then the rule's name, one more;
4. the list of places. A place with a node number is one number: the signed
   distance from the node of the place before that had one (from 0 at first), one
   more. Any other is 0; the signed distance of its `start` from that of the last
   place of this sort; its length in bytes; the name of its `kind`; its function,
   one more; and 0 for a statement, or `k` for the `k`th node the compiler built
   at this spot;
5. the list of ways. A way is a list of steps, and a step one number. Its lowest
   three bits say how many levels the step lies above a child of the step before
   it: 0 is a child, 1 a sibling; 7 says that a further number holds the levels
   beyond 7. The rest is the signed distance of its place from the one after the
   place of the step before it, which is -1 for the first step. The first step
   counts from a depth of -1;
6. the list of walks, in the order they began: the place of its way in the list
   above; the name of its `for`; its marks, a sum of 1 for a walk of the prover,
   2 `searched`, 4 `through_loops`, 8 `opened`; `worker`; the distance of `began`
   from that of the walk before; `ended` less `began`.

Equal ways are written once, however many walks took them. `step`, `up` and
`pass` follow from the way and are not written.

**`N.facts`**, `NFCT`:

1. the list of the bytes at which the source's lines begin, each as its distance
   from the one before;
2. the list of texts;
3. for each place of `N.walk` that has a node number, in its order: the signed
   distance of `start` from that of the one before, the length, the name of
   `kind`, and the function, one more;
4. the list of records, each the number of its bytes, then the bytes;
5. for each walk of `N.walk` the place of its record in that list. Equal records
   are written once.

A record of the checker has, for each step of the way, the name of `type` times
two, plus one where a calculation follows. That is a list, and an entry begins
with its sort and with `after` less the step's own number:

| Sort | `is` | What follows |
| :--- | :--- | :--- |
| 0 | `compare` | the names of `found` and `expected`; `fits`, 0 or 1 |
| 1 | `bind` | the names of `variable` and `type` |
| 2 | `operator` | the names of `left`, `operator`, `right`; that of `result`, one more |
| 3 | `join` | the list of the names of `types`; that of `result`, one more |
| 4 | `field` | the names of `of`, `name`, `type` |
| 5 | `text` | the list of the names of `parts` |

A record of the prover is a list of the steps at which it asked something: how
many steps lie between it and the listed one before, then `asked`, `solver` and
`proved`.
