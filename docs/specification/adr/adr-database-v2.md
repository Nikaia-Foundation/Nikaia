# ADR-database-v2: A Database Statement Is SQL the Driver Checks at Build Time Against a Schema, It Runs on a Connection Typed by That Schema, and the Driver Says Whether It Only Reads

**Status:** Accepted
**Date:** December 22, 2026
**History:** the records this one replaces are archived in [`docs/history/adr`](../../history/adr/README.md); read them only for how the decisions were reached
**Answers:** the ask for *"LINQ and an ORM"*, read as LINQ to SQL; [ADR-304](adr-304.md)
§3's open question, *expression capture*, closed by not adding it; where the
connection goes when a checked statement runs - the owner chose **the
connection is the subject**, and added that the connection is typed by its
schema ([#89](https://github.com/Nikaia-Foundation/Nikaia/issues/89),
[#114](https://github.com/Nikaia-Foundation/Nikaia/issues/114),
[#485](https://github.com/Nikaia-Foundation/Nikaia/issues/485),
[#518](https://github.com/Nikaia-Foundation/Nikaia/issues/518),
[#904](https://github.com/Nikaia-Foundation/Nikaia/issues/904)); how a program
knows that a statement only reads ([#4632](https://github.com/Nikaia-Foundation/Nikaia/issues/4632))
**Supersedes / Related:** takes every
decision of the record before with its number; D5 and D8 are changed, D23 to
D26 are new;
[ADR-touch-kinds-v2](adr-touch-kinds-v2.md) D7 (the resource `database`);
[ADR-service-v1](adr-service-v1.md) (what a statement that only reads is good
for);
[ADR-338](adr-338.md) D2 (the database protocol is the official package `db`,
not a module of `std`: D4 and D8 read so);
[ADR-287](adr-287.md) D20 (the schema is bound as `comptime APP = asset(…)`;
there is no `comptime` expression);
[ADR-grammar-build-time-v1](adr-grammar-build-time-v1.md) D7, D8 (the
grammar returns a `meta::Statement` whose `row` is a `meta::Type`; there is no
`meta::column`), D12 (the typed spread, which a driver does not write for
`execute`);
[ADR-grammar-typed-read-v2](adr-grammar-typed-read-v2.md) D3, D9 (one mapping
rule with a grammar's `members[S]`, which the column mapping below follows) ·
Part II 10.5 (the `dsl` protocol and its hybrid binding) ·
Part I 5.1 (*Subject `;` Config*) ·
[ADR-http-v1](adr-http-v1.md) (`http` leaves `std`; the argument read from the other side) ·
[ADR-310](adr-310.md) (`asset("…")` in a `comptime` initialiser) ·
[ADR-105](adr-105.md) (`Seq[T]`) ·
[ADR-133](adr-133.md) (an argument list of options alone) ·
[ADR-010](adr-010.md) D1 (fail closed)

## 1. Question

**How does a program talk to a SQL database so that a mistake in a query is
found while the program is built, and the rows it gets back have fields?**

Two halves:

* **Where the SQL is checked, and by whom.** The compiler knows no SQL and must
  not learn one - there are a dozen dialects, and a company's own database is a
  thirteenth. What it knows is the `dsl` protocol of Part II 10.5: cut the
  block out at `eod`, hand the bytes to a grammar, take what the grammar
  declares. The protocol alone has no **schema** and no **result**.
* **Where the connection goes when a checked statement runs.** A statement is
  checked against one schema while the program is built; a connection is a
  runtime value. Unless something makes the two agree, a statement checked
  against one database can run on another, and its typed row describes columns
  that database does not have - found at runtime, which is what the first half
  promises does not happen.

## 2. How others do it

* **LINQ to objects** - `where`, `select`, `orderBy` over a collection in
  memory - is `filter`, `map` and `fold` over a `Vec` and a `Seq` here, with
  lambdas; nothing is missing but a keyword spelling.
* **LINQ to SQL** keeps `u.age > 18` as an expression tree, and a provider
  translates it to SQL at runtime. An expression the provider cannot translate
  fails at runtime, the SQL it emits is nobody's, and an N+1 query is
  invisible in the source.
* **An ORM** maps rows onto declared classes and generates the SQL; the same
  three costs, and a second model of the schema to keep in step.
* **Part II 10.5** already wrote the SQL as SQL, in the dialect the database
  runs, inside `dsl mysql { … } eod`, parsed while the program is built, with
  every `:hole` a typed named parameter - but a column the table lacks is
  found only by the database.

## 3. Options, weighed

| Question | Option | Verdict |
| :--- | :--- | :--- |
| Who checks the SQL | the compiler, with a built-in dialect | **rejected** - a dozen dialects, and a vendor's own would need a compiler change |
| | the driver's grammar, run by the compiler as every grammar is | **chosen** (D1) |
| Queries from code | expression capture and a provider (LINQ to SQL) | **rejected** - fails at runtime, SQL nobody wrote; [ADR-304](adr-304.md) closed without it (D5) |
| | an ORM | **rejected** - the row type is the mapping (D5) |
| Where the dialect lives | in `std` | **rejected** - nothing a second party needs |
| | in a driver package; the official package `db` only the protocol two drivers share | **chosen** (D4) |
| Where the connection goes | the statement's subject, `by_age.execute(db; …)` | **chosen** by the owner (D7) |
| | a method of the connection | not chosen |
| | a build-time argument of the block | not chosen - a connection is a runtime value |
| Statement and connection agree | by a check at runtime | **rejected** - the error the build promised to find |
| | by the connection's type carrying its schema | **chosen** by the owner (D9-D11) |

## 4. Decision


### D1 — The dialect is a grammar in a driver package, and the compiler runs it as it runs every grammar.

`dsl sqlite::Sql { … } eod` names the grammar `Sql` of the `sqlite` package
(D20), `dsl postgres::Sql` the grammar of another, and a vendor's database is a
package its vendor writes without a change here. The compiler parses the rest
of the file in parallel, hands the slice to the grammar at build time, and
builds the statement's types from what the grammar hands back. Nothing
SQL-shaped is in the compiler, and nothing will be.

### D2 — A grammar describes the statement's row, and the compiler derives the row type.

The block's grammar returns a `meta::Statement` from the entry the block runs,
and its `row` is a `Record` of `std::meta::Type`s that describes one result row
([ADR-grammar-build-time-v1](adr-grammar-build-time-v1.md) D7, D8); a block
whose entry returns a `meta::Statement` is a statement. The compiler writes
the statement's **row type** from it: one field per described column, named
and typed, grouped as D12-D14 and D22 say.

A statement's value is a prepared statement whose `execute` takes a
connection as its subject (D7) and the parameters by name, and returns
`Seq[Row]` ([ADR-105](adr-105.md)), where `Row` is a struct the compiler wrote
from the columns: `SELECT name, email FROM users` gives `name: String` and
`email: String?` where the schema says the column is nullable, and `u.emial`
is `NK1117`. `SELECT *` describes every column, in the schema's order. A
computed column without a name (`count(*)`) is a build error from the grammar
asking for `AS`. The row type is not a struct the program can declare a second
time, and it needs no `use`.

### D3 — The schema is a build-time input of the block, and the driver's grammar reads it.

```nika
comptime APP = asset("schema.sql")                // ADR-310: read while the program is built

let db = sqlite::open("app.db"; schema: APP)       // D9

let by_age = dsl sqlite::Sql(schema: APP) {
    SELECT name, email FROM users WHERE age >= :min_age
} eod

for u in by_age.execute(db; min_age: 18) { println(u.email ?? "-") }
```

The schema is bound as a `comptime` name ([ADR-287](adr-287.md) D20). A `dsl`
block may take **build-time arguments**, named, in parentheses after the
grammar's name - options only, so no `;` ([ADR-133](adr-133.md)). Each
resolves at build time to a `comptime` value of the surrounding scope:
`meta::capture`'s meaning given an explicit place. The grammar declares which
arguments it takes and their types; a block that leaves one out or passes one
it does not know is refused at the block, in the grammar's words.

The `sqlite` grammar parses `schema` with the driver's own DDL grammar (tables,
columns, types, nullability) and checks the statement against it: a table or
column the schema lacks is a build error **at the query**, a hole compared with
a column of another type is one, and the described columns carry the schema's
types. A live database is never opened while the program is built
([ADR-287](adr-287.md)), which is why the schema is a file in the repository.
Whether the database opened at runtime still matches that file is the driver's
to verify at `open`, throwing a named error there rather than failing on the
first query.

### D4 — The package `db` is the protocol and nothing more; every dialect lives in a driver package.

The official package `db` ([ADR-338](adr-338.md) D2) holds what two drivers
must agree on without depending on one another: the `Connection` and
`Transaction` traits, the `Statement` protocol the compiler's prepared
statement speaks, and the values a row may carry - the language's numbers,
`bool`, `String`, `Bytes`, and `T?` for `NULL`. No grammar, no SQL, no dialect,
no binding to a database library. A driver package brings the dialect grammar,
the DDL grammar, the connection, and the target adapter (the runtime's I/O
thread on native, a Web Worker on the web). The protocol is one package of its
own rather than a part of each driver because a **second party** - two drivers
and every program that changes drivers - depends on it
([ADR-http-v1](adr-http-v1.md) reads the same argument from the other side).

### D5 — No expression capture, and no ORM.

No expression is captured as a tree and no provider translates one; a query in
memory is the `Seq` combinators. The row type **is** the mapping: a program
that wants a `User` writes `User { name: u.name, … }` or `with`, or names the
struct with `-> T` (D15), and a migration is a SQL file the DDL grammar can
read. Dynamic SQL is not refused: a driver offers `raw(text)`, which returns
untyped rows and is `Untrusted` on the way in. It counts as a change (D25).

### D6 — The sentence for the reader who asked for LINQ.

*Nikaia does not translate your code into SQL. You write the SQL your database
runs, and your database driver checks it while the program is built - the
syntax, every parameter, every column against your schema - and the compiler
turns the result into a type, so a misspelled column is a compile error and a
row has fields. What LINQ promised, without the provider; and a vendor adds its
database by writing a package.*

### D7 — The connection is the statement's subject.

`by_age.execute(db; min_age: 18)`: the statement is the receiver, the
connection stands before the `;` and the parameters after it, as Part I 5.1's
*Subject `;` Config* reads anywhere else. A statement is not tied to a
connection for its life, so one prepared statement serves every connection of
a pool.

### D8 — The package `db` declares the `Connection` trait, and the compiler writes the conversion.

The trait has two methods. Both run a text with named `db::Value`s and hand
back rows of `db::Value`: `run` for a statement that may change something, and
`read` for one that only reads, which the database is told to hold to that
(D24). A driver implements both; `read` has no default body, because a default
that calls `run` would drop the promise in silence. The **compiler** turns a
row of values into the row type it derived (D2), in the one place that derived
it, so a driver never names a per-statement type and the conversion cannot
disagree with the row type. A driver does not write `execute(self;
...args: Self::dsl)` for a checked statement; the typed spread of
[ADR-grammar-build-time-v1](adr-grammar-build-time-v1.md) D12 stays for every
other DSL a library drives.

### D9 — A connection's type carries the schema it was opened for.

A driver's `open` takes the schema - `sqlite::open("app.db"; schema: APP)` -
the same build-time value a statement's block names (D3), and the connection
it hands back is typed by that schema. D3's check at `open` that the database
matches the file is then part of the type.

### D10 — A statement handed a connection of another schema is refused while the program is built.

`by_age` was checked against a schema and `db` is typed by one; where they are
not the same schema, `by_age.execute(db; …)` is refused at the call, naming
both. Swapping two connections in a program with two databases fails the
build.

### D11 — The same schema is the same build-time value.

Two blocks that name `APP` are checked against one schema; a block that names
`APP` and a connection opened with `reporting` are two, even where the two
files say the same thing - the fail-closed reading ([ADR-010](adr-010.md) D1).
A program that means one database names one schema.

### D12 — A column is a field of its table's namespace, and is also reached by its own name where that is unique.

```nika
let q = dsl sqlite::Sql(schema: APP) {
    SELECT a.id, b.id, a.name FROM accounts AS a JOIN banks AS b ON a.bank = b.id
} eod
for u in q.execute(db) {
    println(f"{u.name} {u.a.id} {u.b.id}")   // u.id: NK1107, two tables have one
}
```

A database driver puts one namespace in the row per table of the query, named
by its alias or, without one, by the table's name, holding the columns that
table contributes; a column named with `AS` is a field of the row itself. By
D22 a column is then also reached by its own name where nothing else in the
row answers to it: `SELECT name, email FROM users` gives `u.name` and
`u.users.name`.

### D13 — A name two fields would share is no short name, and the message names the ways.

Where two fields of the row's namespaces share a name, or one's name is a
field of the row (a namespace, or a column named with `AS`), neither is
reached by the short name. Reading it is `NK1107`, and the help names each
full path and, for a query, `AS`: *`id` is in two tables here: write `u.a.id`
or `u.b.id`, or name it with `AS`.* A field is never renamed by the compiler.

### D14 — A column whose name cannot be a field is refused at the query, asking for `AS`.

A name with a character a field cannot have (`"created-at"`, `"Order Date"`)
is refused by the grammar while the program is built, as an unnamed computed
column is (D2). A reserved word is a field like any other name: after `.` it is
a name ([ADR-298](adr-298.md) D3). There is no automatic spelling of an
unusual name.

### D15 — A block may name the struct its rows are: `dsl … -> T { … } eod`, and the compiler checks the columns against it.

```nika
struct Contact { name: String, email: String? }

let q = dsl sqlite::Sql(schema: APP) -> Contact {
    SELECT email, name FROM users
} eod
for c in q.execute(db) { send(c) }          // c is a Contact
```

`-> T` stands where a function's result type does, after the build-time
arguments. `T` is a struct the program declares; each row is a `T`, so a
function that takes a `T` takes it as it is. The compiler matches the columns
the grammar described (D2) against `T`'s fields, while the program is built;
the grammar is not told about `T`. Without `-> T` the row is D12's.

**Rejected:** the row struct written by the compiler as a second, structurally
equal type, which the program converts field by field - a type is nominal here
(`NK1102`), and the conversion is code nobody needs to read.

### D16 — Columns match fields by name, and only by name.

*D16-D18 are one mapping rule with a grammar's `members[S]`, stated once in
Part II 10.8 ([ADR-grammar-typed-read-v2](adr-grammar-typed-read-v2.md) D3,
D9); SQL keeps its strict settings and checks them while building.*

The order of the columns is not read. A field of a scalar type matches the
column of its name reached by D12-D13 and D22; a field whose type is a struct
matches the namespace of its name (an alias or a table of the query), and its
fields are matched against that namespace's fields by the same rules,
recursively:

```nika
struct Account { id: i64, name: String }
struct Bank    { id: i64 }
struct Line    { a: Account, b: Bank }

dsl sqlite::Sql(schema: APP) -> Line {
    SELECT a.id, a.name, b.id FROM accounts AS a JOIN banks AS b ON a.bank = b.id
} eod
```

What a field is decides which it matches: a column is a scalar, so a field of a
scalar type is a column and a field of a struct type is a namespace. A scalar
field whose name two tables' columns share is refused (`NK1222`), and the help names
`AS`, a namespace field, and the query without `-> T`. The compiler never
guesses by position or type.

### D17 — Every column has a field and every field a column, unless the block says otherwise.

A column without a field is `NK1219`; a field without a column is `NK1220`. Two
build-time arguments relax it, each `false` by default:

* `extra_columns: true` - a column without a field is not read.
* `missing_fields: true` - a field without a column is `null`. Only a `T?` field
  can be; a field that is not one stays `NK1220`.

```nika
dsl sqlite::Sql(schema: APP, extra_columns: true) -> Contact { SELECT * FROM users } eod
```

Both belong to the compiler, not to the grammar: they are taken from any `dsl`
block with `-> T`, never handed to the grammar, and a grammar that declares
either name is refused (`NK1223`). Without `-> T` either reaches the grammar,
which refuses it as an argument it does not know (D3).

**Rejected:** relaxed by default, which turns a renamed column into a field
that is silently `null`; and one flag for both directions, which grants the
risky direction to a block that only wanted the harmless one.

### D18 — A column that may be `NULL` goes only into a `T?` field, and a `NULL` that arrives anyway is an error.

A column the grammar describes as `Maybe(T)`
([ADR-grammar-build-time-v1](adr-grammar-build-time-v1.md) D7) into a field of
type `T` is `NK1221`, and the help names `T?`, `COALESCE(…)` and
`WHERE … IS NOT NULL`. A column that cannot be `NULL` may go into a `T?` field.
Otherwise a column goes into a field of its own type.

How exactly a driver knows that a column cannot be `NULL` is the driver's
(the schema, an outer join, a `WHERE`); a more precise driver refuses less and
never changes the rule. Where the conversion (D8) meets a `NULL` for a field
that is not a `T?` while the program runs, `execute` fails with an error that
names the field, the column and its table - a driver's mistake becomes a
named error, never a value the type promised away.

### D19 — A target struct's field is a type a column can be, or a namespace.

A scalar [ADR-grammar-build-time-v1](adr-grammar-build-time-v1.md) D7 names,
its `T?`, or a struct for a namespace (D16). Any other field type is `NK1218`,
`Shared[T]` among them: whether the conversion may share equal values is
[#475](https://github.com/Nikaia-Foundation/Nikaia/issues/475)'s, and a refusal
can later become a permission without changing a program.

### D20 — A block names a grammar from a package as `package::Grammar`, always.

```nika
use sqlite

let q = dsl sqlite::Sql(schema: APP) { SELECT name FROM users } eod
```

The grammar is reached as every other name from a package is (Part I 9.2): the
package, `::`, the `pub grammar`'s name. There is no short form, not even where
the package and its grammar share a name or the package has one grammar: a
package that gains a second grammar, or renames its only one, changes no
program that names the one it has. A grammar the program declares itself is
named bare, as any of its own names. A block that names a package where a
grammar stands is `NK1228`, and the help names the package's `pub` grammars.

**Rejected:** a bare name for a package's grammar, the package's name standing
for it - a block then reads differently by what the package contains; and `use`
bringing a grammar's name in, the one exception to Part I 9.2.

### D21 — A block names the entry it runs where the grammar has more than one, unless the grammar marks one `main`.

`dsl Json::value { … } eod` runs the entry `value`, written as the call
`Json::value(text)` is; from a package, `dsl json::Json::value { … } eod`. A
grammar with one entry needs no name: `dsl Num { 42 } eod`. A grammar with
several may mark one `main entry rule`, and `dsl Json { … } eod` runs it. A
block over a grammar with several entries and none marked `main` is `NK1242`,
naming the entries and both ways out; a grammar with two `main` entries is
`NK1243`. `A::B` is a rule where `A` is a grammar and a grammar where `a` is a
package, and one name denotes one thing (Part I 9.1), so the path is never read
both ways.

**Why.** The block is the call with its text written in place, so it is spelled
as the call is. The short form stays where it cannot choose wrong: one entry,
or the one the author named. A grammar that gains a second entry and marks
none breaks its bare blocks loudly, naming the entries, never silently.

### D22 — A row is the record the grammar describes, and a field one level down is also reached by its own name where that is unique.

The row is the `row` of the `meta::Statement` the block's grammar returns
([ADR-grammar-build-time-v1](adr-grammar-build-time-v1.md) D8). A field whose
type is a `Record` is a namespace, and its fields are reached through it:
`u.a.id`. A field of such a namespace, one level down and never deeper, is
also reached by its own name, `u.name`, where nothing else in the row answers
to that name: no field of the row and no field of another namespace. Otherwise
reading the short name is `NK1107`, and the help names each full path (D13).
Deeper fields are reached only by their full path: `r.user.address.city`, not
`r.city` and not `r.address.city`. Under `-> T` (D16) a field whose type is a
struct matches the namespace of its name. The compiler knows records, not
tables: what D12 and D13 say of a query's tables is what a database driver
puts in the row.

**Why one level.** In nested data the path carries meaning. In
`user { address { city } company { city } }` the short `r.city` is either
ambiguous or hides which one is meant, and a field added anywhere in the query
turns it into `NK1107` at lines nobody touched. One level is what a query's
aliases need; for a nested shape a program names its own struct with `-> T`
(D15).

### D23 — The driver's grammar says whether a statement only reads, and says so only where it can show it.

The `meta::Statement` a block's grammar returns carries `reads: bool`. The
grammar sets it while the program is built, and `false`, *may change
something*, is the default. It may say `true` only where every part of the
statement is one it knows to read:

| In the statement | It counts as |
| :--- | :--- |
| `SELECT` over tables, with functions the grammar's list names as reading | reading |
| `WITH x AS (INSERT … RETURNING …) SELECT …` | a change: a part of it changes |
| `SELECT nextval('orders_id')`, `SELECT … INTO`, `SELECT … FOR UPDATE` | a change |
| a function the list does not name, the program's own database functions among them | a change |
| a view | what its own definition in the schema counts as |
| any other statement or clause | a change |

The first word of a statement decides nothing. The list of reading functions
belongs to the driver, which knows its database.

**Why this direction.** A statement wrongly counted as a change costs a mark
in the program ([ADR-service-v1](adr-service-v1.md)). One wrongly counted as
reading would be offered as a GET, which a browser or a crawler repeats without
asking. **Rejected:** asking the database library while the program runs, as
SQLite's `sqlite3_stmt_readonly` allows: the answer comes after the program was
built, and SQLite's own documentation says that a function called by the
statement may still change the database.

### D24 — The database holds a reading statement to its promise.

The compiler calls `Connection::read` for a statement whose `reads` is `true`,
and `run` for every other. `read` runs the statement so that the database
itself refuses a change: PostgreSQL in a read-only transaction, SQLite with
`query_only` on. A mistake in D23 is then an error that is thrown, never a
change nobody noticed. The connection is given back in the state it was taken
in, also when the statement throws.

Inside a transaction the program opened, `read` changes nothing about that
transaction for the statements after it. A database that cannot switch for one
statement there may leave the switch out inside a transaction, and its driver's
record says so.

**Rejected:** trusting D23 alone (a gap in a grammar becomes a silent change);
the database alone, without D23 (it answers only while the program runs, and
the convention of a service needs the answer while it is built).

### D25 — A statement written while the program runs is a change, unless the program asks for a read.

No grammar has seen the text of `raw(text)`. `raw(text)` therefore goes
through `run`. `raw(text; reads: true)` goes through `read`: the program says
it, and the database holds it to that (D24). `reads` is a value the call
writes out; one computed while the program runs counts as a change for the
compiler, and as what it says for the database.

### D26 — What a statement reaches is the resource `database`, not a socket.

`Connection::read` touches `database(self) read` and `Connection::run`
`database(self) write` ([ADR-touch-kinds-v2](adr-touch-kinds-v2.md) D7), and
`execute` touches what the method it goes through touches, on the connection it
is handed. A driver does not list the socket or the file the database is
reached through: to the program the two are the way there, and naming them
would make every read a change again. The trait declares these sets, and an
implementation answers for the database behind it.

## 5. Consequences

* The compiler stays dialect-free, and a vendor's database is a package.
* A query's mistakes - a column, a parameter, the wrong database - are found
  before it runs.
* A row has fields, so `u.email` is checked, completed and documented.
* A function that only runs reading statements is seen as reading, so a service
  can offer it as a GET without a mark (D23, D26).
* The package `db` is a page of traits and stays one; its first trait is
  `Connection` (D8), declared where the checker reads it, since an `impl` of an
  undeclared trait is a refusal.
* **What it costs:** the description a grammar returns
  ([ADR-grammar-build-time-v1](adr-grammar-build-time-v1.md) D8) and the
  derived row type in the compiler; build-time arguments on a `dsl` block;
  `db`'s traits; a connection type that carries a schema; and per driver a
  dialect grammar, a DDL grammar, a connection with two methods, and a list of
  the functions that only read. In PostgreSQL a reading statement outside a
  transaction needs a read-only one around it; what that costs is not measured.
* **Costs if wrong:** a database type no `db::Value` carries grows the
  `Connection` trait by a method - an addition, not a break.

## 6. What this does not decide

* **How the program says that a function of its own database only reads.**
  Until it can, such a function counts as a change (D23).
* **An effect outside the database**, such as a database function that sends a
  message. Neither D23 nor D24 sees it where the driver's list is wrong.
* **Keeping the result of a reading statement** for the next caller.
* **A column of one number type into a field of another** under `-> T`
  (D18 asks for the column's own type until it is decided).
* **Sharing equal values, and a row as a view into the driver's buffer**:
  [#475](https://github.com/Nikaia-Foundation/Nikaia/issues/475), after the MVP.
* **The type of D18's error**, which `db` declares when it is built.
* **Migrations tooling** - ordering, applying, recording; the DDL grammar reads
  them, and what runs them is a driver's or a tool's.
* **Which SQLite binding** the `sqlite` driver stands on - the driver's record,
  by [ADR-303](adr-303.md)'s standard.
* **Schema drift at runtime** beyond the driver's check at `open`.
* **How the schema is spelled in a written type**, for a program that writes a
  connection's type; it is inferred from `open`, and its spelling is not decided
  here.
* **The code of D10's refusal**, assigned when it is built, in Part III C.3.
* **How `app` itself is written at file level** - a top-level `let` is not an
  item; see `open-decisions.md`, *How a schema is bound while the program is
  built*.
