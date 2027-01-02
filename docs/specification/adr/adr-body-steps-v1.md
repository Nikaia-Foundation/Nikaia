# ADR-body-steps-v1: A Body Is One Table of Numbered Rows - the Parser Writes It, Each Later Pass Fills Open Cells, Nothing Is Rebuilt, a Small Checker Confirms the Cells, and Rust Is Written From the Rows

**Status:** Accepted
**Date:** December 28, 2026
**Answers:** whether who owns a value and what looks into it is worked out
once and read by checks and emitter alike, and in which form a body goes
through the compiler
([#6154](https://github.com/Nikaia-Foundation/Nikaia/issues/6154),
alternative E; owner, 2026-12-28: the goal is the finished solution, not a
trial, and the parser writes the final form itself, with no tree and no form
in between)
**Related:** [ADR-proven-lowerings-v1](adr-proven-lowerings-v1.md) (the
emitter's table, which D9 extends to every row);
[ADR-prover-graph-v1](adr-prover-graph-v1.md) D1 (the prover's fact program
of a function, which D10 has made from the rows);
[ADR-grammar-syntax-v1](adr-grammar-syntax-v1.md) D18 (a grammar has no state;
D4 adds an output that a rule writes and cannot read);
[ADR-views-v5](adr-views-v5.md) and [ADR-tether-v1](adr-tether-v1.md) (the
rules for views and kept values, which do not change);
`docs/formal-semantics.md` (what a proof about the compiler needs)

## 1. Question

A Nikaia program does not write who frees a value or who borrows it; the
compiler finds it out. The checks, the emitter and the memory optimisations
all need the answer, and each walks the source tree and works out its part.
Where two parts disagree, or a part has no case for a construct, a correct
looking program ends in an internal error.

What is the one place that knows, who confirms that it is right, and in which
form does a body go through the compiler, so that nothing is built twice?

## 2. How others do it

* **Rust** parses to a tree, makes a second tree for names and types, and from
  that a small form (MIR), on which it checks borrows and from which it
  generates code.
* **Swift** writes ownership into its intermediate form (OSSA) and verifies
  the form after passes.
* **CompCert** lets untrusted code search for a register allocation and a
  proved checker accept it.
* **Koka and Lean 4** derive freeing and reuse from one ownership analysis
  over a small core language.
* **Zig and Carbon** keep trees and instructions in flat arrays with numbers
  instead of pointers. Zig makes
  [untyped instructions from the tree](https://mitchellh.com/zig/astgen) and
  [typed ones from those](https://mitchellh.com/zig/sema);
  [Carbon](https://docs.carbon-lang.dev/toolchain/docs/check/) checks a parse
  tree into typed instructions.
* **[Simple](https://github.com/SeaOfNodes/Simple)**, a teaching compiler, has
  no tree: its parser writes the final graph.
* **[Co-dfns](https://aplwiki.com/wiki/Co-dfns)** holds a program as columns
  and makes every pass an operation on whole columns.

All of them that check ownership do it on a form smaller than the language.
Nikaia takes that; CompCert's split of search and check; numbers and columns
instead of pointers; and the parser that writes the final form.

## 3. Decision

### D1 - A body is one table of numbered rows, and the parser writes it.

A body is what stands in a function, method, closure, test, bench, grammar
action, default value or measure. It has one form from the parser to the
emitter: a table whose rows are the steps the body does. There is no tree of
expressions and statements, and no second form behind it.

* A row is known by its number. Rows are numbered from the start of their
  body, so that a change in one function leaves the numbers of the others.
* A row stands after the rows it is made from, and a block is the range of
  rows directly before the row that uses it. One pass forwards sees every part
  before its whole; one pass backwards sees every whole before its parts.
* Blocks and loops stay nested as written; there are no jumps.
* A row carries its place in the source and the construct it comes from.
* Types, names and texts are kept once and referred to by number.

Declarations (a struct's fields, an enum's cases, a trait's methods, a
signature) are records of their own and point to the rows of their bodies.

### D2 - What the parser cannot know is an open cell, and a cell is filled once.

What a name means, what a call calls, a row's type, the conversion at its
position, whether a value is read, copied, moved or looked into, whether a
call can fail or pause, and which values end at a row are **cells** beside the
rows. Each kind of cell is one column, indexed by the row's number.

* A cell is open or filled. A filled cell is never changed.
* Each column has one pass that fills it. No other table is keyed by a row or
  by a place in the source.
* A filled cell names the rule it follows from: an entry of D4 or D9, or a
  section of the specification.
* A cell that is open where its pass ends is an error at that row: the
  program's, with a reason in the user's words, or the compiler's own. An
  unknown type is such a cell. The rows below one whose cell *read as* names a
  block do not run, and their cells stay empty.
* A pass that has to try or repeat does so in memory of its own and fills the
  cell when it has decided. A type of which a part is known refers to an open
  cell for the rest.
* **Whether a value is one of its own or a view is not in the type the check
  works out.** It is a cell of D7, beside the type. A program does not write it
  either (Part I 6.5). What a declaration does write, `keep`, `mut` and `from`,
  stands in the source and may be read by every pass.
* **So a method is chosen by the name of the receiver's type alone.** Today
  only text differs: its own text looks in `String`, a view of it in `str`.
  The six methods both have (`bytes`, `clone`, `is_empty`, `len`,
  `to_lowercase`, `to_uppercase`) take and give the same, so text gets one set
  of methods. Whether the text may be changed (`push_str`) or a value may be
  given away (`keep self`) is asked by D7 after the choice. A `BigInt` whose
  sum may use its memory again (`@twin_of`) is a form of the call, written by
  D9 from D7's cell.

### D3 - There are ten kinds of row.

| Row | Meaning |
|---|---|
| make | a new value |
| use | a place is used; the cell *how* says read, copy, move, look or change |
| set | a place gets a value: `let`, an assignment, a part of a pattern |
| call | a callee runs; the cell *callee* says which, and its ledger line says what it does to its arguments |
| branch | one of several blocks, by a condition or a pattern |
| loop | a block again |
| leave | out of a block, a loop or the function: `break`, `continue`, `return`, `throw` |
| start | a task begins and takes or borrows values |
| wait | the task's result is there; what it borrowed is free again |
| block | the rows before it belong together; values of the block end here |

* Operators, casts, an index and the parts of a formatted text are calls or
  uses. A call such as `map` or `sort` stays one `call`.
* **A `use` of the form *index* has the cell *callee* instead of *read as***,
  filled with the type. `[]` is one element of a list, of `Bytes` or behind a
  pointer, `[..]` the part a range names; a map is asked by its method, `m[k]`
  by `get` and `m[k] = v` by `insert`. So the cell is never open for a plain
  element, and as the target of a `set` it names what writes. `xs[i] += 1` is one
  row with the `set`'s operator (D14); `m[k] += 1` is refused (Part I 4.5,
  `NK1162`).
* A row carries its **form** beside its kind, from its entry: a `leave` is a
  `break` or a `return`, a `set` is a `let` or an assignment. So no pass asks
  which construct a row comes from.
* **A type the program writes in a body** (`let x: i64`, `f[T](x)`, `x as u8`)
  is a `use` of the form *type*, with its type arguments as its parts. It says
  something of the row it is a part of and does nothing when the body runs.
* **A lambda is a `make` of the form *code*, and its part is its block.** The
  block is a body of its own in the same table: it runs when the lambda is
  called, and a `return` in it leaves the lambda. Its first lines give the
  parameters their values: a `make` of the form *given* is an argument by its
  number.
* **What a lambda takes from around it is filled in**: a block with one `use`
  for each place. Which places these are says the pass for types; whether each
  is borrowed, copied or moved is its cell *how*, as for every other use. In the
  lambda's block the name means the same place, so no name has two numbers.
* **A call of a value** (`f(1)` with a lambda in `f`, `add(3)(1)`) has the callee
  `()`. A name is the cell *name* of the call, and its cell *how* says whether the
  call uses the lambda up; any other value is the first part.
* **A value that is there later** (`async e`) is a block of the form *later* with
  two parts: the `start` of its task, and the row that waits for it and gives the
  value, a `wait` without a part, with the rows of a `catch` around it. The second
  part does not run where it stands. **Which row waits is the cell *waits*** of
  that row: a list for before it, one for after its parts, one for its way out,
  each of rows that start a task. So the rule of Part I 8.1.2 (before the first
  statement that names the binding, before the call that gets the value, at the
  end of the group) is worked out once, by the pass for effects, and the passes
  after it read it.
* **What a task runs is a lambda**, also for `async load(a)`: what it takes from
  around it is filled in, and says by *how* what is moved and what is borrowed.
* **A `start` has a form**: plain for a value and a statement, *handle* for one
  that `join`, `cancel` and `start` are called on, *free* for one nobody waits
  for. An option of a task or a group (`within: d`) is a `set` of the form
  *setting* before its arguments, and no argument.
* **A group is a form of the block**, which waits for its tasks after its last
  line, and **a race is a branch of the form *ready***: pairs of a `start` and a
  block, and the block of the task that ends first runs.
* **What the build works out stands as rows, and its result is an open cell.** The
  value of a `comptime` is a block whose cell *built* points to the rows of what came
  out. An embedded language is a `call` with its content as a text; its cell *read as*
  points to the rows its grammar made of it, in which a name taken from around it
  (`meta::capture`) is a `use` like any other. Its holes for later (`:name`) are
  arguments of the call that gets the statement.
* **The body of a `test` or a `bench` is a block** like that of a function that may
  fail and pause; no row says that it is one.
* **`unsafe` is a form of the block.** So a pass that meets a call into C asks the
  block around it and no list.
* The end of a value is not a row: the parser does not know it. The cell *ends
  here* lists the values that end at a row.
* Places and views are numbered; a set of facts is a row of bits.
* **A value with several origins is one place with one `set` per origin.** In
  `Full(A(v) | B(v)) | Half(C(v))` the name `v` is one place with one number,
  and three `set` rows give it its value, one in each alternative. Every use
  in the arm points to the place, never to a row. So each cell is still filled
  once: the cells belong to the rows, and there are three rows. The same holds
  for the value of an `if`, a `match`, a `catch` or a `??`, for the values a
  loop leaves with, and for a variable assigned in several branches.
* **Exactly one of the `set` rows of a pattern runs.** Two rules on names give
  that, at every depth: the alternatives of an `|` set the same names
  (`NK1155`), and parts that stand side by side set different ones (`NK2742`).
  A name found again in another alternative is therefore the same place; a
  name found again side by side is the error. The parser writes the
  alternatives as they stand and does not multiply them out, so the rows grow
  with the source.
* **A place without a name is meant by a `use` without a text**: the last one
  set before it. It counts to the end of the block it stands in; one that a
  pattern sets for a part of its value counts for the next row only, the
  pattern of that part. A name inside a nested tuple, `let ((a, b), c) = x`,
  takes the part of a part and needs no place of its own.
* **A pattern is one row that says yes or no**: a block of the form *tests*, or
  a branch of the form *either* for its alternatives. In a block of tests the
  rows stand as the pattern is written, a test or the `set` of a name, and a
  pattern inside a pattern is one of them; the first that says no decides, and
  the names set until then are gone. A test for a variant names it in the cell
  *callee* by its full path (`Shape::Circle`): that names the enum too. The
  guard is the last. If it says no, the next arm that fits is tried. A guard
  only looks at the names; a value moves when the arm is taken.
* **A call that can fail is also a way out.** A value can end on that way and
  live on, or have moved, on the other, so *ends here* has two lists: for the
  way that goes on, and for the way out. A `wait` has the second list too, for
  a task that is given up. Where a row reads a value that is there later, its
  task can fail there: then the second list is that of the row that reads, not of
  the row that waits, which can be received at different rows.
* **A value moved on some ways only** is *perhaps moved* where the ways meet.
  From there on it cannot be used. *Ends here* names it at the end of its
  block with the word *perhaps*, and it ends there on the ways that still own
  it. Where a value has given away a part, *ends here* names the parts that
  are left instead of the value, each by its fields from the place on, and
  *perhaps* is said of each part on its own. The parts named and the parts given
  away are together the whole value; the checker refuses an entry list that
  leaves one out. For this it gets the fields of the type beside the rows: they
  come from the type's declaration, never from the pass over the owners. A part
  is listed by the same rule as a whole value, so a part that gave one away
  itself is named by what is left of it (`p.a`, `p.q.c`). What is left of an
  enum that an arm took apart ends with the block of the enum's own value, not
  with the arm, as Part I 6.1 says of every value. Behind the arms its variant
  is not known, so an entry there says it: a step of an entry is a field or a
  **variant by its full path**, and `p.Shape::Pair.1` ends the second part of `p`
  where `p` is a `Pair`. The block lists each variant that has something to end, the
  one taken apart by its parts and the others whole, each with *perhaps*. A value of a type that
  may not be taken apart, because it cleans up after itself, stays refused.
* **What a call changes, it changes at the call.** A `use` that says *change*
  for an argument reserves the place: until the row of the call it may be
  read, as in `v.push(v.len())`, but not changed, moved or ended. A *move*
  happens at its own row; when a later argument fails, the value ends there.

An eleventh kind is a change of this list: each kind costs a case in every
reader and in the proof of D11.

### D4 - One table says which rows a construct stands for.

The table is Nikaia data in the compiler's source with one entry per
construct of the language: each kind of expression, statement, pattern,
operator and part of a formatted text. A grammar's own patterns have a table
of the same shape. An entry holds the construct, its rows, which of their
cells are open, and the section of the specification that says so.

* An entry says of a row how many parts it has, at least and at most, which open
  cells a pass has to fill, and which ones it may fill. A construct may have
  several rows, numbered in its entry; a statement such as `let (a, b) = pair()`
  writes one after another into its block.
* An entry can hold its rows before the parser writes them. It is still counted
  as not covered, with its step.
* The actions of the compiler's grammar write rows through these entries only.
* A construct without an entry stops the compiler's own build.
* A rule of a grammar can write into the **output** of its grammar. Writing
  only appends. A rule that fails takes back what it wrote, by cutting the
  output to its length before. No rule can read the output, so what a rule
  accepts still depends on the input alone.
* What a call does is its callee's ledger line. A line that does not say what
  a result which can look into something looks into is an error at that
  function, in `std` as in a program. `returns = []` says that it looks into
  nothing the call was given (the program's fixed text, a reader's own
  buffer); a parameter handed over counts as what it looks into itself, so a
  step of a sequence is `from self | f`.

**Not known never counts as harmless**: no reader has a case "anything else".

### D5 - A pass reads only columns that are filled before it.

The compiler has one list of its columns: for each its pass and the columns
that pass reads. The list has no circle; one that has, or a pass that reads a
column it does not name, stops the compiler's own build.

So the type check cannot read who owns what: it needs rows, names and
declarations, and it goes over a body once.

**The ledger line of a function is in the list too**, each entry (`keeps`,
`borrows`) as a column of its own. It is worked out by D7, so the type check of
a caller does not read it; it reads the written `keep` of the signature.
Otherwise the circle comes back from one function to the next.

Today there is a circle. In

```nika
let n = s.part
let q = if own { n } else { P { a: [] } }
out.push(n)
```

with `s` a `mut` parameter, the `push` decides that `n` takes the part, and the
`if` is a `P`. Without the `push` the name `n` is a view, and the type of the
`if` above it is unknown. With the view out of the type it is a `P` both times,
and D7 says whether the two sides fit together. So the refusals that compare a
view with a value of its own (`NK1102` for one) are said by D7, not by the type
check.

### D6 - Rows are never rebuilt; what is put in is appended.

What a pass finds out is a cell. Where the program itself grows, new rows are
appended as a block of their own, and an open cell of the row they belong to
points to it. This happens for:

* the defaults of a call and the order of its arguments,
* the content of an embedded language,
* a named function used as a step of a chain,
* a construct whose meaning depends on what a name means, such as `f[T](x)`
  and `list[i](x)`,
* a loop unrolled at build time,
* the result of a run at build time.

A copy of a function made for one call shares the rows and has columns of its
own.

### D7 - One computation finds who owns a value and what looks into it.

It goes over a function's rows until nothing changes: who owns, who looks into
what, what is read later, which value ends where. The sets of facts are finite
and only grow, so it ends, and the order does not matter. Then it fills its
cells.

A place with several `set` rows has one type and one stored form; origins that
disagree in the type are refused where they stand, and origins that disagree
in the form only are brought to one. What the place may look into is what any
of its origins looks into. What ends is decided in each origin on its own.

**What it found for the start of a loop is a cell of the loop**: which places
are set, moved or perhaps moved, what each looks into, and what is still read
in this turn or a later one. Without it nobody can confirm a loop in one pass:

```nika
let head = text.trim()
for i in 0..<2 {
    println(head)
    text.push_str("c")
}
```

In the order of the rows `head` is not read after the `push_str`. It is read in
the next turn, and only the cell at the loop says so.

Between functions only the ledger line counts. Callees go first; functions
that call each other in a circle are worked out together. Functions that do
not depend on each other can run side by side, and a function whose rows and
callees' lines are unchanged keeps its columns.

**An owned parameter ends in the body that received it**, not at the caller,
because only the body knows on which of its ways the value moved on and what
is left of it.

The coarser fact is the default. What it cannot decide is refused with a
reason in the user's words, never written and left to Rust.

### D8 - A small separate checker confirms the cells.

It searches nothing. It goes over the rows once and confirms that the cells
fit each row, that no value is used after it moved or ended, and that none is
changed under a view that is still read. It confirms that on every way to a
use its place was set, and by a pattern exactly once. It shares no code with
D7. Its refusal is an error of the compiler, names the row, and comes before
Rust is asked.

At a loop it starts from the cell of D7 and does not trust it: it confirms
that what holds before the loop fits the cell, and that what holds at the end
of the block, and at each `continue`, fits it again. That is an induction over
the turns, in one pass. Where ways meet, behind a `branch`, a loop or a
`catch`, it joins what holds on each; a `leave`, and the way out of a call
that can fail, hand what holds there to the block they leave to. No join
needs a search, because blocks are nested.

Its rules are at least as strict as Rust's for the form the emitter writes.
Rust's own check stays on; where it refuses what the checker accepted, an
entry or a rule is wrong and is corrected there.

### D9 - The emitter writes Rust from the rows and their cells.

Its forms are entries of the table of ADR-proven-lowerings-v1, extended from
the operations that drop a check to every kind of row. It decides nothing
about ownership: whether a value is moved, copied, borrowed or reused stands
in the cells.

### D10 - The provers and the other facts read the rows too.

What a function touches, throws, whether it can pause or panic, its recursion
and its order are columns. The prover's fact program (ADR-prover-graph-v1 D1)
is made from the rows.

### D11 - What has to be proved is named, and what is not proved is listed.

1. For each entry of D4: the rows mean what the specification says the
   construct means.
2. Once: cells the checker accepts exclude use after the end of a value and
   change under a view. This is one theorem over the ten kinds of row.
3. For each entry of D9: the Rust written does what the row says.

The search of D7 needs no proof. An obligation without a proof stands on a
list in the repository that may only shrink.

### D12 - Finished is a number, and an old part is deleted, not kept.

A tool counts what still stands outside this record: constructs without an
entry, tables keyed by the source tree, files that read the tree, `std` lines
that do not say what their result looks into, expressions without a type,
obligations without a proof. It runs in the pre-push checks. While the part of
this record that replaces a kind of code does not exist yet, a new piece of
that kind needs a written line in the tool's list saying which step of the
roadmap ([#6155](https://github.com/Nikaia-Foundation/Nikaia/issues/6155))
takes it in. Once that part exists, its count may not rise.

A part has moved when the old code is deleted. Two ways to the same fact
stand side by side only while they are compared, and never decide both.

While readers of the old tree remain, the tree is made from the rows of a body
when such a reader asks for it, and its nodes carry the numbers of the rows.
The rows lose nothing, so this is possible, and it is how that is tested: over
every file of the repository, the tree made from the rows is the tree the old
grammar gives. With the last such reader the tree is deleted.

### D13 - A body that does not parse has no rows, and the rest is checked.

An editor asks about a text that is seldom complete. Today the first syntax
error of a file is the only message, and nothing else in it is checked.

* A syntax error in a body is reported once. The body's rows are cut (D4), and
  its declaration is marked *broken*. That is a mark of the declaration, not
  an eleventh kind of row: no reader of rows meets it.
* The parser goes on behind the body: at the brace that closes it, or, where
  none does, at the next line that begins a declaration of the same level.
* The signature stands, so calls of the function are checked as always. What
  would have to be read from its body is not known, and a message that follows
  only from that is not shown.
* A program with a broken body is never written as Rust.
* A syntax error outside a body, a signature's included, ends the parse, as
  today.

### D14 - An assignment runs its parts as written and reaches its target last.

(Owner, 2026-12-29.) In `v[f(0)] = f(5)` the rows of `f(0)` come first, then
those of `f(5)`, then the `set`. The parser writes them in the order it reads
them, and the number of a row says when it runs.

* What stands inside the target (an index, a key, a call) is worked out in its
  turn and its value kept. The place itself is reached at the `set`: the check
  of the bounds, the read of the old value for `+=`, and the write are one step
  there. So nothing is borrowed while the right side runs, and a right side
  that fails leaves the target as it was.
* Rust runs the right side first. The emitter writes a name for the value of an
  index only where the order can be noticed: where one side can change what the
  other reads, or both do something that is seen from outside. `v[i] = x + 1`
  is written as before.
* A tuple on the left keeps its rule (ADR-tuple-assignment-v1 D1): it means a
  `let` of the right side and then one assignment per position, and each of
  these follows this decision.

Until this is built the order depends on how the index is spelled: in
`v[at] = next(at)` the right side runs first, in
`self.slots[self.end] = self.step()` the index does. It is built in today's
emitter, before the parser writes rows (step 52 of the roadmap): otherwise the
rows would say one order and the Rust text another.

## 4. Consequences

* A body is written once and never copied into another form.
* A new construct cannot be added without saying what it does to values.
* A new optimisation is a reader of columns that are there and confirmed.
* What was checked is what is written: checks and emitter read one form.
* Every answer of the compiler can say which rule it follows from.
* A program accepted or refused today can be answered differently. Each such
  difference is decided by the specification, not by which side is newer.
* The emitter's move does not change the output: `lower-std` writes the same
  bytes before and after, except where the old bytes were the defect.
* The compiler has to parse with its own grammar first
  ([#4784](https://github.com/Nikaia-Foundation/Nikaia/issues/4784)): the Rust
  grammar is not taught to write rows.
* Every part of the compiler that reads a body changes, the type check
  included. While the tree is still made from the rows, and while two ways are
  compared, `nikaia check` costs more.

## 5. What this does not decide

* The rules of the language for views, kept values and tasks. They stay as
  their records say.
* How a grammar writes its output. ADR-grammar-syntax-v1 gets that text before
  it is built; D4 says what holds for it.
* Clean-up code by a graph of jumps: Rust places the ends of values
  ([ADR-297](adr-297.md)), and the cell *ends here* says where that is.
* How an optimiser or code generator of our own decides
  ([#1235](https://github.com/Nikaia-Foundation/Nikaia/issues/1235)). It reads
  the rows, and where it writes is
  [ADR-body-table-v1](adr-body-table-v1.md) D11.
* In which proof assistant the theorem of D11 is proved.
* What an editor shows inside a broken body, completion for example.

## 6. Rejected

* **Keep the tree up to the type check, and translate the typed body into
  steps** (the first form of this record). It builds every body twice, and the
  type check keeps tables beside the tree.
* **The tree itself as the one form, with facts written into its nodes.** A
  tree has a case for each of the language's constructs in every reader and in
  every proof, and the order of what happens is not in it.
* **Rows that each pass rewrites into better rows.** The number of a row then
  means something else after each pass, a fact about it is lost or has to be
  carried over, and what was checked is not what is written.
* **A checker that goes over a loop until nothing changes.** It would search,
  and be a second D7. Java's class files carry the types at the target of a
  jump for the same reason (`StackMapTable`), and their verifier confirms them
  in one pass.
* **The right side of an assignment first, as Rust, C++17 and Python's `=`.**
  The row of an index would then stand before rows that run earlier, an
  exception every pass has to know. What speaks for that order, that the
  target is not held while the right side runs, D14 gives too.
* **A row for a syntax error.** Every reader and the proof would have a case
  for something no program that runs contains.
* **A column its own pass may write several times until it is closed.** The
  circles lie between two passes, where it does not help. Inside one pass the
  notes of the search have another shape than the column (facts per place and
  point, not one result per row), so nothing is saved, and a cell filled twice
  would no longer be found.
