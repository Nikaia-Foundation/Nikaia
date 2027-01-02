# ADR-body-table-v1: The Table of a Body Is Flat Runs of Numbers in Columns a Few Bits Wide - Written by One Task, Frozen, Shared Without a Copy, Worked On a Function at a Time by Every Core, and an Optimiser Only Adds to It

**Status:** Accepted
**Date:** January 2, 2027
**Answers:** how the table of [ADR-body-steps-v1](adr-body-steps-v1.md) lies in
memory, who may write what while functions are worked on side by side, and
where an optimiser writes (owner, 2027-01-02: the table is as dense as it can
be, a column with a few states takes a few bits and the language makes reading
it comfortable; it is laid out by the questions asked of it; nothing in it may
close the way to the highest speed of the compiler or of the programs it
writes, on many cores and on the newest processors)
**Related:** [ADR-body-steps-v1](adr-body-steps-v1.md) (the rows and their
cells, which this record stores and does not change: D1, D2, D5, D6, D7, D8,
and its section 5, which leaves an optimiser open);
[ADR-372](adr-372.md) (a parallel fold with nothing shared, its order kept);
[ADR-363](adr-363.md) (the compiler's own Nikaia may use `par_iter`);
[ADR-373](adr-373.md) (a `Bytes` carries what owns its memory, and a mapping
is one); [ADR-389](adr-389.md) (`immutable`: a task reads it without a copy or
a count); [ADR-type-kinds-v1](adr-type-kinds-v1.md) (`T::kind`, decided while
the program is built); [ADR-377](adr-377.md) (vectors a program holds)

## 1. Question

ADR-body-steps-v1 says what a body is: numbered rows the parser writes, and
beside them columns of cells, each filled once by one pass. It does not say how
rows and cells lie in memory, which numbers hold where, in which order the
functions of a program go through the passes, or where an optimiser puts what
it finds.

The first version of the code answers the first of these with the plainest
form: a row is a struct of 28 bytes with a list of range starts beside it (8
more), a cell is a value and the number of its rule behind a mark for "open"
(16 to 128 bytes for every row up to the last filled one), and a cell that
holds a list owns memory of its own. A model over 963 functions of the
repository's scripts (107,614 rows, with the filling of the ownership columns
assumed, since the parser writes no rows of a real program yet) puts that at
about 350 bytes a row, most of it for cells that are open.

How is the table stored, shared and worked on, so that the compiler is as fast
as the form allows on one core and on many, and so that no later optimisation
of the compiler or of the programs it writes has to take the form apart?

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Apache Arrow (a format for tables in memory) | A column is flat buffers: the values side by side, one bit a slot that says whether it holds a value, and for values of different lengths a buffer of offsets into one buffer of data. Its stated aims are reading in sequence, vector instructions, and sharing between processes with no copy and no pointer to fix. | A value is reached through an offset and, where slots are empty, through the bit. | [Columnar format 1.5](https://arrow.apache.org/docs/format/Columnar.html) |
| DuckDB (a database) | A column is stored with the lightest encoding that fits: the unneeded leading zero bits of its values are left out, a run of one value is stored once, few distinct values become a dictionary. | A value is unpacked when it is read. | [Lightweight compression](https://duckdb.org/2022/10/28/lightweight-compression.html) (2022) |
| Zig's compiler | A node of the syntax tree is a tag, a token and two numbers, each field in a block of memory of its own; what does not fit stands in a list aside that a number points into. | A reader that wants a whole node reads several blocks. | [Zig parser internals](https://mitchellh.com/zig/parser) (2022; today's layout not checked) |
| Carbon's toolchain | The parse tree is stored in postorder, and a node tracks the size of its subtree. The team tries not to rely on the size and may drop it. | Without the size a reader cannot step over a subtree. | [Parse](https://docs.carbon-lang.dev/toolchain/docs/parse.html) |
| Rust's compiler | The state of a flow analysis over a body (which places are set, moved, borrowed) is a set of bits. | A set over many places that holds few is mostly zeros. | from memory, not checked |
| WebAssembly | A function is steps in the order they run with nested blocks and no jumps, made to be checked and compiled in one pass; the compilers that make the fastest code from it build a form of their own first. | The fast compilers pay for the second form. | from memory, not checked |
| Cranelift's optimiser | A rewrite adds the new form of a value beside the old one and joins the two; nothing is taken out, and the form to emit is chosen at the end. | Both forms are kept until then. | [RFC](https://github.com/bytecodealliance/rfcs/blob/main/accepted/cranelift-egraph.md) |

What transfers: flat buffers, a bit for "filled", offsets into one buffer for
lists, a width that fits the values, sets as bits, and adding beside instead of
changing. What does not: a database compresses because it reads from a disk
and scans whole columns; a pass of a compiler mostly asks for one row after
another and sometimes for a row anywhere, so a store whose value cannot be
found from its row in a fixed number of steps (a run stored once, a block
packed as a whole) is not taken.

## 3. Options, weighed

### Option A: the plain form

A row is a struct, a column is a list of `T?`, a cell that is a list owns one.

```nika
struct Row { kind: RowKind, form: RowForm, construct: u32, parts: u32, text: u32?, at: Span }
struct RowsColumn[T] { cells: Vec[RowFilled[T]?] }
```

### Option B: columns with a store each, as types written in Nikaia

Each column names one of a few stores. A store is a generic type over any value
that says its number; its width in bits follows from the value's type while the
compiler is built. A reader calls `read(row)` and does not see the store.

```nika
let mut how: Marked[RowHow] = Marked { width: 3, filled: [], before: [], words: [], count: 0 }
how.fill(3, RowHow::Move)
how.fill(200, RowHow::Look)
let moved = how.read(3)          // RowHow::Move
let open = how.read(4)           // null: the cell of row 4 is open
```

### Option C: a `table` the language lays out

A declaration names the columns and their types, and the compiler chooses the
stores and writes the functions that read them.

```nika
table Rows {
    shape: Shape,
    how: RowHow?,
    fails: bool?,
}
```

### Option D: packed by hand where it is read

Each pass shifts and masks the words itself.

```nika
let how = (body.how_words[at / 21] >> ((at % 21) * 3)) & 7
```

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | every row pays for every cell it does not have | nothing to write | a read is one index; each filled list is a piece of memory of its own | a list of optionals, as anywhere | it is today's form |
| **B** | a rare cell costs a bit and a half; a packed read costs a shift and a mask, a marked one a count of bits | the pass writes `read(row)`; the store is chosen once, in the list of columns | a column nearly every row fills stays one index | generics, a trait and `T::kind`, all there | a column changes its store in one line of that list |
| **C** | as B | least to write | as B | a new kind of declaration beside `struct`, for one user so far | a construct of the language is hard to take back |
| **D** | as B | every reader knows every width | as B | no | a width changes in every reader |

B is taken. C gives the same memory and needs a new construct before the first
table can use it, with the compiler as its only known user; it stays open
(section 6). D puts the layout into every pass. A is what the goal rules out.

## 4. Decision

### D1 - A table is flat runs of numbers, and a cell holds no memory of its own.

The rows of a body, each of its columns and one list of numbers of the body are
each one run of numbers of a fixed width.

* A cell whose value is a list (what a value looks into, what ends at a row,
  the tasks waited for, the sets at the start of a loop's turn) holds where its
  stretch of the body's list of numbers begins. The stretch ends where the next
  one begins.
* A body is a small, fixed number of pieces of memory however many rows it has,
  and they are handed back together.
* A table holds no pointer. It is written to the cache as it is and read back
  without a step that puts anything right.

### D2 - A row is its shape, its extent, its text and its place in the source, each a column.

* The **shape** is the number of one row of one entry of the table of
  constructs (ADR-body-steps-v1 D4). The kind, the form, the construct, the
  cells that have to be filled and those that may be are read from a table the
  build makes of the entries. A row does not store them.
* The **extent** is how many rows the row is made from. Its range is that many
  rows before it. The parser writes how many parts a row has, since a rule
  cannot read what it wrote; `settle` makes the extent of it, and the count of
  parts is not kept. The parts of a row are walked by stepping back over
  extents.
* The **text** is the number of the name or text the row writes, and 0 where it
  writes none.
* The **place in the source** is a start and a length, in columns only a
  message and the emitter's map of places read. They count in the file of the
  row's body. A row that comes from another file, such as a default value of a
  callee declared elsewhere (ADR-body-steps-v1 D6), names that file in a marked
  column (D3) of its own.

The shape and the extent take 16 bits each, the text and the start 32, the
length 16: 14 bytes a row. A pass that goes through a body reads the first two.

### D3 - A column is stored in one of five ways, chosen by how it is read and said once in the list of columns.

| Store | For | A row costs | A read by the row |
| :--- | :--- | :--- | :--- |
| *full* | a number most rows have, and one of a few states | a byte or 32 bits, one value of which says "open" | one index |
| *flags* | a yes or no | two bits, one for "filled" and one for "yes" | one word of each, and a shift |
| *joined* | a yes or no, or one of a few states, asked together with others for one row | the bits of its codes and "open", beside the other cells of its group in one number | one index, a shift and a mask; a condition over several cells of the group is one comparison |
| *marked* | a wide cell few rows have | a bit and a half, and the width for each filled row | a count of bits before the index |
| *run* | a list | its length and its items in one list of the column, and where it begins in a *full* or a *marked* column | as that column |

* **A cell that is read by its row at any place is full, flags or joined.** A
  count of bits costs more than the memory it saves where nearly every pass
  asks: the first build of the stores, with every column marked, read a
  made-up table of 100,000 rows in 60 instructions a cell where the plain form
  takes 11 ([`benches/columns`](../../../benches/columns/src/main.nika)).
* **What is asked about many rows is flags, what is asked about one row is
  joined.** In flags a word answers for 64 rows, and a condition over several
  columns is an `and`, an `or` or a `not` of their words (D4). In a group the
  cells of a row stand in one number, and the optimiser makes one mask and one
  comparison of a condition over any of them, known while the compiler is
  built. Counted on 100,000 rows and a condition over five cells
  ([`benches/columns`](../../../benches/columns/src/main.nika)): a row asked by
  itself takes 14.0 instructions joined and 13.9 in a column each, but a
  processor guesses 3 branches wrong in 1,000 rows joined and 296 in columns.
  The search through all rows takes 9.0 instructions a row joined and 5.1 in
  columns, and a row 4 bytes and 2.75. So a group is worth it only where a pass
  asks one row for several of its cells and finds the row through another one;
  every other small cell has a column of its own. The cells of a group are
  filled by one pass, so two passes that run at the same time never write one
  number.
* **The place of a cell in its group is worked out while the compiler is
  built.** A cell is a `comptime` that names the group's width, how many states
  it has and the cell before it, and carries its type. A group that does not
  fit its number stops the build, and no pass writes a shift or a mask:

  ```nika
  comptime HOW: columns::Cell[RowHow, u8] = columns::first_u8(5)
  comptime FAILS: columns::Cell[bool, u8] = columns::after(HOW, 2)

  let row = small.row(n)
  if row.holds(HOW, RowHow::Move) && row.holds(FAILS, true) { ... }
  ```

* **A pass that reads the rows in order reads a marked column through a reader
  that goes along**, which keeps how many cells it has passed and counts
  nothing (D10).
* **The width is part of the column's type**, so nothing asks for it while the
  compiler runs: a byte for an enum, 32 bits for the number of a row, a place,
  a text or a type. A store that keeps its width as a number costs a question
  at every read: a state took 9.9 instructions a row so and 6.1 with the width
  in the type, where a list written by hand takes 4.7.
* **A full column has no list aside**: a value whose number its cell does not
  hold is refused. In a marked column, and in the columns of a row (D2), a
  value that does not fit its width stands in a short list aside, and its place
  holds the mark for "aside". A body of more than 65,535 rows, or a file of
  more texts than a width holds, is stored like any other.
* **A marked column has one bit a row, set where the cell is filled, and the
  values of the filled rows side by side.** The value of a row is found by
  counting the bits before it: a count kept for every 64 rows and the bits of
  one word. A fill in rising order of rows is appended. One out of order is
  kept aside and put in its place when the pass ends.
* **The bits that say "filled" answer a question about the whole column in
  words**: the rows that must have the cell, taken from their shapes, and not
  the rows that have it, is every row a pass left open (ADR-body-steps-v1 D2).
* Marked columns one pass fills for the same rows share their bits.
* The list of columns (ADR-body-steps-v1 D5) names each column's store beside
  its pass. A column that is never filled in a body takes no memory there.

### D4 - A reader asks by the row and gets the value, and no reader sees the store.

Every store answers the same calls: `fill(row, value, rule)`, `read(row)`,
`open(row)`, `rule(row)`, and the first row of a set whose cell is open. `read`
gives the value and not a view into the column, so a value may be packed. A
cell that is a list is read as a part of the body's list of numbers; no list is
made for it. A marked column and a run also hand out the reader that goes
along (D3). The calls of a group take the name of the cell in front. A store refuses a second fill of a cell. Which pass may fill and
read a column, and that reading an open cell is an error of the compiler
(ADR-body-steps-v1 D2, D5), is asked by the table around the stores, as
before.

**A question about many rows is asked of 64 at a time.** Every store that can
gives the 64 bits of a word: the rows that hold one value, in a flags column
yes or no, in a full column or a cell of a group one of its states. An open cell
holds none of them. The question is a lambda over the number of a word, so it
joins any number of columns with `&`, `|` and `!`, and the walk hands out the
rows it holds for. Nothing is made or kept for a question:

```nika
let mut rows = columns::Matches()
let at = rows.next(count, fn(word) { how.word(word, RowHow::Move) & fails.word(word, true) })
```

**What is read through another column looks like a column.** `kind(row)`,
`form(row)` and `construct(row)` read the shape's table; the first row of a
range and the parts of a row read the extent. A reader does not know which of
them is stored.

A store is a generic type, and a value that can stand in one says its number
and is made from one:

```nika
trait Coded {
	fn code(self) -> u64
	fn of(code: u64) -> Self
}

impl Coded for RowHow {
	fn code(self) -> u64 {
		return match self {
			RowHow::Read => 0,
			RowHow::Copy => 1,
			RowHow::Move => 2,
			RowHow::Look => 3,
			RowHow::Change => 4,
		}
	}

	fn of(code: u64) -> RowHow {
		return match code {
			0 => RowHow::Read,
			1 => RowHow::Copy,
			2 => RowHow::Move,
			3 => RowHow::Look,
			else => RowHow::Change,
		}
	}
}
```

The stores are a package of the toolchain of their own, which knows nothing
of rows. No pass shifts or masks a word itself.

### D5 - A set of places is a row of bits.

The places of a body are numbered from 0. What the computation of
ADR-body-steps-v1 D7 and the checker of D8 hold about them at a row (set,
moved, perhaps moved, read later) is one bit a place in words of 64. Two ways
that meet are joined word by word. The sets in the cell at a loop are stretches
of such words in the body's list of numbers (D1).

### D6 - A cell follows the rule of its column unless its fill names another.

A filled cell names the rule it follows from (ADR-body-steps-v1 D2). Each
column has the rule that holds where nothing else is said. A fill that names
another rule is kept in a marked column of rules beside it.

### D7 - A number says where it holds, and none depends on the order of the work.

| Number of | Holds in | Given by |
| :--- | :--- | :--- |
| a row, a place | its body | the parser, the pass of the names |
| a text | its source file | the parser of that file |
| a declaration | the program | the step that joins the declarations of all files, in the order of the files and of their lines |
| a type the declarations name | the program | that step |
| a type only a body makes | that body, above the program's | the pass of the types |

* Two files share no store of texts, so they are parsed side by side.
* The numbers of the program are fixed before any body is checked and do not
  change while bodies are worked on. A body that needs a type of its own counts
  on for itself.
* A cell that means a declaration holds the number of the declaration, not the
  number of a text.
* What is kept between two runs names a declaration and a type of the program
  by its path. The number of one run says nothing in the next.

### D8 - A table is written by one task and then frozen, and a frozen table is read by any number of tasks and never copied.

While a pass fills the columns of a body, the task that runs it holds them, and
no other task reads them. Afterwards they are handed on as views. The language
refuses a write through a view, and refuses a lambda of a parallel walk that
changes a name outside it (`NK2107`), so the freeze is checked by the compiler
that builds the compiler.

A copy of a function made for one call has columns of its own over the frozen
rows (ADR-body-steps-v1 D6). So has everything else that holds for one use of a
body and not for the body (D11).

### D9 - The compiler works a function at a time on every core, and no function writes into what another reads.

1. **The files are parsed side by side.** Each gives its rows, its texts and
   its declarations.
2. **The declarations are joined and fixed** (D7), by one task.
3. **Names and types, a body at a time.** A worker takes one body through both
   passes before it takes the next.
4. **The calls between the functions give the order**: circles of functions
   that call each other, and the circles that call none that is still open
   first. One task.
5. **Everything else, a function at a time**: what it touches, who owns what,
   the check of that, the proofs, the optimiser, the emitter. A function goes
   through all of them before its worker takes the next, and it is written out
   as soon as it is confirmed, while others are still worked on. Functions
   that do not wait for each other run side by side.
6. **The results are put together in the order of the declarations**:
   messages, the emitted text, the ledger. The output is the same on any
   number of cores.

* A worker hands back what it made (the columns, the messages, the ledger
  line) and changes nothing it was handed. The walks are `par_iter` chains,
  and a `fold` keeps the order of its input ([ADR-372](adr-372.md)).
* **With the ledger lines of the last run, step 5 begins every function at
  once.** A function whose callee's line came out different from the one it
  read is worked out again. Without them a chain of calls is worked out one
  function after another.
* Packages that do not depend on each other are built side by side, each with
  these steps.

### D10 - A pass goes through the rows once and makes no list on the way.

Forwards it meets every part before its whole and keeps what it needs on a
stack of its own; backwards it meets every whole before its parts. A reader
that goes from a row to its parts walks them (D2). No pass asks for the parts
of a row as a list.

### D11 - An optimiser adds to the table and changes nothing in it.

An optimiser of our own
([#1235](https://github.com/Nikaia-Foundation/Nikaia/issues/1235)) reads rows
and cells that are confirmed and writes in three places only:

* **A decision about a row is a cell** in a column of the optimiser: the value
  is not needed, the value is known, the value is that of another row, the
  callee is written in place of the call.
* **What holds for one call and not for the callee is a set of columns of its
  own** over the callee's rows (D8). The rows of a callee written in place are
  not copied: the emitter goes through them where the call stands.
* **Code that no row has is a block appended** to the body, which a cell of the
  row it belongs to points to (ADR-body-steps-v1 D6). Its cells are filled by
  the optimiser and confirmed by the checker, as every cell is.

The emitter carries the decisions out while it writes. Each kind of decision
has a check that searches nothing and a form in the emitter's table. No row
and no filled cell is changed, and there is no second table of rows. What is
done on jumps and registers is the backend's.

### D12 - What the turns of a loop do to each other is a cell of the loop.

Whether two turns of a loop touch the same place, and whether a turn can fail
or pause, are cells of the `loop` row, filled by the pass that works out what a
function touches (ADR-body-steps-v1 D10). With them the emitter may write a
loop over numbers as vector code and may run independent turns side by side.
A call such as `map` or `sort` stays one row (ADR-body-steps-v1 D3), so the
form that works on many elements at once is chosen for the whole call.

## 5. Consequences

* The same model puts the rows at 14 bytes and the cells at about 13 bytes a
  row, where the plain form has 36 and about 310. The figure is the model's,
  not a count of real rows; it is counted when the parser writes them
  ([#6164](https://github.com/Nikaia-Foundation/Nikaia/issues/6164)).
* `Row`, `Rows.firsts`, `RowsColumn[T]`, and the cell types that hold lists
  (`RowEnd`, `RowTurn`, `RowsWaits`) change their form. A pass that calls
  `rows.row(n).kind` calls `rows.kind(n)`, and one that takes `ref T` from a
  column takes `T`.
* A read of a full cell is one bound and one index. A read of a marked cell by
  its row costs a count of bits as well, which is why only a wide cell that few
  rows have is marked.
* The stores are held to two counts on the made-up table of
  [`benches/columns`](../../../benches/columns/src/main.nika): against the
  plain form, instructions and waiting for memory together, and against the
  same columns written by hand, so that the cost of the calls themselves is
  seen ([#6406](https://github.com/Nikaia-Foundation/Nikaia/issues/6406)). On
  that table every read by the row and in order takes less than the plain form
  so weighed, every cell by its row 15.3 million against 25.5; a cell takes less
  than 2 instructions more than by hand; and its memory is 21 bytes a row
  against 303.
* Each enum that stands in a column writes its numbers out once (D4).
* The checker of ADR-body-steps-v1 D8 gets its sets as rows of bits before its
  theorem is proved
  ([#6204](https://github.com/Nikaia-Foundation/Nikaia/issues/6204)), so that
  the proof is about the form that stays.
* Every pass is a function from frozen rows and columns to new columns and
  messages. A pass that keeps a list of errors or a cache of its own between
  two functions does not fit D9.
* An optimisation that can only be said by changing rows is not written. What
  it wanted is a decision, a column of its own, or an appended block.

## 6. What this does not decide

* **Whether the compiler lays out any program's list of structs in columns**,
  whether the language gets a `table` for it (option C), and whether `std`
  offers the stores to every program
  ([#6407](https://github.com/Nikaia-Foundation/Nikaia/issues/6407)).
* **Which columns form a group** (D3). The questions the passes ask of real
  bodies say it, and a column changes its store in one line.
* **How a variant gives its number and a number its variant.** No rule of the
  language says either: an `as` to a variant's type is refused (`NK1122`), and
  a reflected variant has no value (`NK1180`). So D4's `code` and `of` are a
  `match` written by hand
  ([#6403](https://github.com/Nikaia-Foundation/Nikaia/issues/6403)).
* **Vectors over a list of numbers.** `simd::load` reads a `Bytes`. A walk over
  the words of a column is a chain, and the backend makes vector code of it.
* **Whether a stored table is read in place from a mapping** or copied into
  memory when it is loaded.
* **Whether one file is parsed in pieces.** Files are the pieces of D9.
* **How an optimiser decides**, and which optimisations there are: #1235.
