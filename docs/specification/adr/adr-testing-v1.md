# ADR-testing-v1: A Test Is a `test` Block, a Program in `tests/` or a Few Files; What It Must Produce Is a Blessed File Beside It; and a Test With Parameters Is Proved for All Values Where the Prover Can, and Sampled Where It Cannot

**Status:** Accepted
**Date:** December 31, 2026 (D18, owner); D1-D4 October 2, D5 October 9, D6-D10 September 28, D11-D17 November 18, 2026
**History:** the records this one replaces are archived in [`docs/history/adr`](../../history/adr/README.md); read them only for how the decisions were reached
**Answers:** what a test is and where it stands
([#190](https://github.com/Nikaia-Foundation/Nikaia/issues/190)); whether a
program whose result is a file it writes needs a command of its own; how a test
sees that an operation kept a buffer or copied it (#2088); how a test reaches a
function that is not public API (#2130); and whether a test with parameters is
proved or only sampled
([#1367](https://github.com/Nikaia-Foundation/Nikaia/issues/1367), option B)
**Supersedes / Related:**
[ADR-contracts-v1](adr-contracts-v1.md) (an `assert` is a contract; D4, a claim
about a parameter is a precondition; D5, a claim about data from outside; D6,
`--asserts`; D18-D20, a type's rule; D29, an unproved claim refuses the program,
a test's claim excepted);
[ADR-270](adr-270.md) D19-D23 (`nikaia.proofs` and `--locked`);
[ADR-381](adr-381.md) (a property, a named claim a type's rule may state);
[ADR-prover-loops-v1](adr-prover-loops-v1.md) D5, D6 (values seen in test runs
are candidates for a loop's invariant, each checked) and D14 (`NAME.bounds`);
[ADR-registry-v2](adr-registry-v2.md) D18 (a package's examples are `test`
blocks, and the registry reads D18's record of them);
[ADR-threads-v3](adr-threads-v3.md) (one build; `user-pool` sets the number of
threads that run the user's code);
[ADR-108](adr-108.md) (a path goes under a `Root`);
[ADR-286](adr-286.md) D2, D3, D19, D38 (a package is its own crate, rustc
enforces what is private, test programs are packages of the test build);
[ADR-rust-boundary-1](adr-rust-boundary-1.md) D24-D28 (a package's Nikaia code
calls its own `pub(crate)` Rust, described with `pub = false`);
[ADR-327](adr-327.md) D9, D10 (the program's counting allocator);
[ADR-371](adr-371.md) (architecture functions in `std::backend::<arch>`);
[ADR-c-boundary-v2](adr-c-boundary-v2.md) (`unsafe` is for C calls);
[ADR-292](adr-292.md) D2 (the `--sharing` report);
[ADR-243](adr-243.md) D6 (a deciding condition passed in);
Part III 14.1 and 14.3

## 1. Question

**What is a test, what does it compare, what may it see, and how much does a
passing test say?**

Four things are asked together, because each answer shapes the others:

* **Where a test stands.** A check of one function belongs beside the
  function; a check of the whole program is the program run on given input.
* **What a test of output compares.** Some programs print, some write files,
  some must be refused by the compiler; an expectation typed by hand is a chore
  for every intended change.
* **What a test may see.** A branch no program reaches becomes a pure function
  with the deciding condition as an input, and a test calls it directly. Such a
  function is not API. A test of `std` also has to see whether an operation
  allocated, and a Nikaia program has no address of a value.
* **What a pass says.** A test with parameters claims something about every
  value of them:

  ```nika
  fn square(x: i32) -> i64 { return (x as i64) * (x as i64) }

  test "a square is not negative" (x: i32) {
      assert(square(x) >= 0)
  }
  ```

  Run on generated values it is a sample: for `i32` a thousand of four billion
  values, and a pass says *nothing found*. The compiler has a prover that shows
  an `assert` for every value of a function's parameters
  ([ADR-contracts-v1](adr-contracts-v1.md)). Does such a test go to that
  prover?

## 2. How others do it

| layer | what it holds | in other languages and tools |
| :--- | :--- | :--- |
| the language | test blocks, `assert` | Zig `test "…" {}`, D `unittest`, Go `func TestX`, Rust `#[test]` |
| the standard library | a fresh directory per test, cleaned up | Go `t.TempDir()`, Zig `std.testing.tmpDir()`, pytest `tmp_path`, ExUnit `@tag :tmp_dir` |
| the test tool | run a program, compare its output and the files it wrote with expectations | Go's `testscript`, Rust's `trycmd`, rustc's UI tests, LLVM's `lit` |

No language has syntax for a comparison of output. The tools that do it agree
on four things: every test runs in a directory of its own; what goes in and
what must come out are trees (`trycmd`'s `.in/` and `.out/`); an expectation is
blessed, not typed (`rustc --bless`, `cargo insta review`, `jest -u`, Go's
`-update`), and reviewed in version control; and a failure is shown as a
difference.

**What a test sees.** Rust's unit tests, Go's `_test.go` in the same package,
Java's package-private and Zig's `test` blocks give the tests of a module what
the module sees; Kotlin's `internal`, C#'s `InternalsVisibleTo` and Swift's
`@testable import` widen the view for named test code.

**What a test with parameters is.**

| Tool | What a test with parameters is | Covers all values? |
| :--- | :--- | :--- |
| QuickCheck, Hypothesis, proptest | random generation, shrinking of a failing case | no, a sample |
| SmallCheck (Haskell) | all values up to a size | only up to the bound |
| Dafny, F\* lemmas, Lean theorems | a lemma with parameters, proved for all | yes, and a failed proof is an error, not a fallback |
| Liquid Haskell, SPARK | contracts proved; tests stay separate | yes, for contracts |
| Kani (Rust), CBMC | symbolic inputs, bounded model checking | yes, within loop bounds |

Kani is the closest: a harness like a test whose inputs are symbolic, so a pass
covers all of them. None of these falls back from proof to sampling inside the
same test. All of the above is from memory, not checked.

## 3. Options, weighed

For a test with parameters:

### Option A — sampled only

The runner generates inputs; nothing is proved.

### Option B — proved first, sampled only where the prover does not decide

```nika
test "a percentage of a part is at most 100" (part: i64, whole: i64) {
    assert(0 <= part && part <= whole && whole < 1_000_000)   // the domain
    assert(part * 100 / whole <= 100)                          // refuted: whole = 0
}
```

### Option C — proved only; a test that is not proved fails

### Option D — sampled, then what the samples suggest is proved as a contract

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | every test pays its runs | the strongest tool of the language is unused where the author already wrote a claim over all inputs | each run generates and executes | a claim over all values is proved in a function and only tried in a test | a pass keeps meaning *nothing found* |
| **B** | only a test the prover does not decide is sampled | the compiler proves, refutes with the failing input, or samples, and says which | a proved test is not run | a test's parameters are read as a function's are; a domain is the `assert` a precondition is | a test the prover decides wrongly: the confirming run of a counterexample catches the one direction, the checked certificate the other |
| **C** | a test over text or a heavy loop fails for the prover's reasons | the developer reshapes tests until the prover reads them | nothing at run time | against ADR-contracts-v1 D9: the prover's reach would decide what a test may say | honest tests are deleted |
| **D** | as A | contracts appear that nobody wrote | as A | a published contract the author did not write, against ADR-contracts-v1 D10 | an interface changes with a test run |

**B wins on D2 and D4** and is no worse than A anywhere: where the prover gives
up, the test is sampled as under A. C loses on D1, D on D4; what D wants for
loops is already decided ([ADR-prover-loops-v1](adr-prover-loops-v1.md) D5,
D6).

## 4. Decision

### What a test is

### D1 — A test is a `test "name" { … }` block in the package it tests.

```nika
test "a blank line is counted" {
    let (lines, blank) = count("a\n\nb\n")
    assert(lines == 3)
    assert(blank == 1; message: "an empty line is blank")
}
```

* A `test` block stands where a `fn` may, in any file of the package, and sees
  what the package sees, private names included.
* It is compiled only by `nikaia test`; `nikaia build` and `nikaia run` leave it
  out.
* Its body may pause and may fail. An error that leaves the body fails the
  test and is printed in its long form (`error.full()`: the site and the chain).
* A test fails on an error that leaves it, a false `assert`, or a `panic`. A
  failing test does not stop the others: each test runs in a process of its
  own, so one that stops the program (Part III A.2) ends only itself.
* A test may declare parameters, `test "name" (x: T, y: U) { … }`. It then
  claims its `assert`s for every value of them, and D18 says how that is
  shown.

`test` is a reserved word, for this construct.

### D2 — An `assert` in a `test` block is the test's verdict.

A test without parameters exists to run code and look at the result (D1); its
`assert`s are checked when it runs, and a false one fails the test. The prover
does not read the body of such a test, and
[ADR-contracts-v1](adr-contracts-v1.md) D5 does not apply to it: a test looks
at what the program computed, from whatever input it was given. For the one
case it names, running it is exact.

In a test with parameters the `assert`s are the verdict too, and they are a
claim over every value of the parameters. Such a test goes to the prover first
(D18).

### D3 — `nikaia test` runs at the project's setting; both settings on request.

Each test runs at the `user-pool` its runtime configuration names
([ADR-threads-v3](adr-threads-v3.md)). `nikaia test --both-settings` runs each
test at `user-pool = 1` and at the default, and a test whose outcome differs
between the two fails with both outcomes shown. The meaning of a program is
the same at every number of workers (Part I 1.2); a difference is a compiler
fault, and this is how a project asks for it to be looked for.

### D4 — An output test is files and no code.

In a package's `tests/` directory, `NAME.stdout` or `NAME.out/` makes `NAME` a
test of the package's program:

| file | is |
| :--- | :--- |
| `NAME.stdout` | what the program must print, compared byte for byte |
| `NAME.stdin` | optional: what it is given on standard input (empty otherwise) |
| `NAME.args` | optional: its arguments, one per line |

The program must also end successfully. D6 gives an output test a directory of
its own, D7 `NAME.in/` and `NAME.out/`, and D8 `--bless`.

### D5 — A test program is `tests/NAME.nika`, and what it must produce is a file beside it, a refusal included.

`tests/NAME.nika` is a program of its own that may `use` the package; D14 says
what it sees of it. What it must produce stands beside it: `NAME.stdout` for
what it prints, and `NAME.stderr` for what it writes to standard error where it
runs, or for the compiler's whole message where it is refused - code, line and
help, with the path written `tests/NAME.nika`. What happened is compared with
what is written: a program refused where no `NAME.stderr` holds the refusal
fails, and so does one that builds where `NAME.stderr` holds one.
`nikaia test --bless` writes both files. The package's own output tests (D4)
take a `NAME.stderr` the same way.

**An expected stop is declared by `NAME.stops`** beside the program, holding
what the stop writes on standard error. The test passes when the run ends with
a stop - the program's own `panic` or a broken run-time check, exit code 101,
not a success, a signal or another bad end - and its standard error equals
`NAME.stops`; `NAME.stdout`, where there is one, is compared too (what was
printed before the stop). A run that ends well while `NAME.stops` is there
fails, and so does a stop without one. `--bless` rewrites a `NAME.stops` that
exists and never creates one: a stop nobody declared stays a failure, so a new
`panic` can never bless itself. Output tests (D4) take a `NAME.stops` the same
way.

**A test program reaches the package's `[dependencies]`**: where the package's
`nikaia.toml` names `pk` under `[dependencies]`, `tests/NAME.nika` may `use pk`
as the package's own code may, in `nikaia test` and in
`nikaia check tests/NAME.nika` alike. A test program declares no dependencies
of its own; what it needs beyond the package is a dependency of the package.

**`NAME.sharing` holds the program's `--sharing` report** (which reference
count each `Shared` value gets and why, [ADR-292](adr-292.md) D2) and is
compared the same way, like `NAME.bounds`
([ADR-prover-loops-v1](adr-prover-loops-v1.md) D14); `--bless` rewrites it
where it exists and never creates one.

**A test program runs in the package's directory**, as a `test` block does
(D6): it is code of the package, checking the package, so it reads what the
package holds by relative name, and what it writes goes under `fs::scratch()`
(D10). A copy of its data into a fresh directory, as an output test has with
`NAME.in/`, would cost a copy per run and setting for no gain; an output test
keeps its empty directory because it tests the program's effect on the
directory it starts in.

**Why a file and not a mark in the source.** One form for every test, the one
D4 already has: what a test expects is a file, written by `--bless` and read in
review as a diff. A changed message fails until it is blessed, so no message
gets worse unseen; rustc's UI tests work this way.

**What it costs to run.** A refused program is refused by the checker and never
reaches the backend, so it costs a parse and a check. The programs that build
are compiled together, each a package of the test build
([ADR-286](adr-286.md) D38); one that the checker should have refused and the
backend rejects is built again alone to name it.

### Output tests, blessing and the scratch directory

### D6 — An output test runs in a directory of its own.

`nikaia test` creates a fresh, empty directory for each output test at each
setting, runs the program with it as the working directory, and removes it
afterwards. Nothing the program writes reaches the package. A `test` block
runs in the package's directory, as Go's tests do, so it can read what the
package holds, and D10 is how it writes.

### D7 — What goes in is `NAME.in/`, and what must come out is `NAME.out/`.

| file | is |
| :--- | :--- |
| `NAME.stdout` | what the program must print, byte for byte |
| `NAME.out/` | files the program must have written, byte for byte, each under the name it has in the working directory |
| `NAME.in/` | optional: copied into the working directory before the run |
| `NAME.stdin` | optional: standard input |
| `NAME.args` | optional: the arguments, one per line |

A test is named by a `NAME.stdout` or a `NAME.out/`, and has at least one of
the two. Standard output is compared where `NAME.stdout` exists. A file under
`NAME.out/` must exist with the same bytes; a file the program writes that
`NAME.out/` does not name is not compared - a test says what it is about. The
program must end successfully, as D4 says.

An input file is `NAME.in/FILE`, and the arguments name it as `FILE`, never as
`tests/FILE`.

**Rejected:** `NAME.files/` beside `NAME.stdout`. It says what must come out
and not what goes in, and it kept inputs as loose files in `tests/`, reachable
only because the test ran in the package's directory, which D6 removes.

### D8 — `nikaia test --bless` writes the expectations from what the program did.

For each output test, `--bless` writes what the program printed into
`NAME.stdout` (where the test has one) and each file it wrote into the
`NAME.out/` entry of the same name. It blesses only a run that ended
successfully, and at `--both-settings` only one whose two runs agree - an
outcome that differs between the settings is a fault to report, never an
expectation. A `test` block has no expectation to bless: its claims are
written in its body. The review is the difference in version control.

A new output test is started by creating the empty `NAME.stdout`, or the
`NAME.out/` entries it should compare, and blessing.

**Rejected:** expectations written by hand only. Every intended change of
output becomes editing files to match a run, and that chore is where mistakes
come from; it is the reason every tool compared has a bless mode.

### D9 — A failure shows the difference.

Where standard output or a written file differs from its expectation, the
report is a line difference - `-` the expected line, `+` the one the program
produced, and two lines of context - rather than both texts. A file the
program did not write is reported as not written.

### D10 — `fs::scratch()` is a fresh directory as a `Root`.

```nika
test "the page is written where it is asked for" {
    let root = fs::scratch()
    publish(entries, "page.html", root)
    let page = fs::read_to_string("page.html", root)
    assert(page.contains("<table>"))
}
```

`fs::scratch() -> fs::Root throws` creates an empty directory and hands it
back as `fs::Root::Dir`, so what a test writes is checked to stay inside it
([ADR-108](adr-108.md) D3). Under `nikaia test` it is created inside the
test's own directory, which is removed when the test's process ends. Outside a
test it is a new directory under the system's temporary directory, and removing
it is the operating system's business, as it is for any temporary file.

A function that writes takes the directory it writes under
([ADR-108](adr-108.md)), so a test hands it a directory of the test's own.
Computing the content in a function and writing it in one call lets most tests
check the function and a few check the file.

### What a test measures

### D11 — `mem::allocations()` counts the calling thread's allocations.

```nika
test "joining keeps the left side's buffer" {
    let mut left = String(capacity: 64)
    left.push("left-")
    let before = mem::allocations()
    let joined = left + "right"
    assert(mem::allocations() == before)
}
```

`std::mem::allocations() -> int` is how many times the calling thread has
requested memory since it started. A test reads it before and after an
operation; equal values mean the operation requested nothing. It counts per
thread, so `std`'s own helper threads (the runtime's workers, a timer) do not
change it while a test runs.

**Why a count.** *Did this operation allocate?* is the question every test of
a reused buffer asks, and a count answers it without saying where memory is. It
does not pin which value lives where: the compiler may still copy or share as
it decides (Part I, `update`), and a test fails only if the observable cost
changes. The program's allocator counts every allocation and free already
([ADR-327](adr-327.md) D9, D10); the two functions read a per-thread counter
beside it.

**Rejected:** `mem::keeps_memory(value, fn)`, the operation passed as a
function (it reads badly in a test); `mem::same_memory(a, b)` (the left side of
`left + "right"` is moved, and nothing is left to compare with); bytes in use
alone (a copy that frees the old buffer leaves them unchanged).

### D12 — `mem::usage()` gives the calling thread's bytes in use.

`std::mem::usage() -> int` is the bytes the calling thread holds now: what it
allocated less what it freed. Read before and after, it shows what an
operation kept (as PHP's `memory_get_usage` does). A free on another thread
than the allocating one counts on the freeing thread ([ADR-327](adr-327.md)
D9), so the value can be negative on a thread that frees more than it
allocated.

### D13 — No address is readable.

Neither function hands out an address. A value's address as a number belongs
with the hardware-near work of `std::backend::<arch>`
([ADR-371](adr-371.md)), and writing through an address with `unsafe`; both are
a later question (§6).

**Rejected:** a value's address as a number, readable without `unsafe` (it
leaks the memory layout, which defeats address randomisation, and it pins what
the compiler may decide); Rust inside an `unsafe` block (`unsafe` is for C
calls only, [ADR-c-boundary-v2](adr-c-boundary-v2.md), and a test written in
Rust is not a Nikaia test); an address of a type that allows only `==` (a type
with no other use is foreign to the language).

### What a test sees

### D14 — A program in a package's `tests/` sees what the package sees.

```nika
// crates/nikaia-std/src/runtime/abort.nika  (package `runtime`, within std)
fn lookup(table: ref Vec[(int, String, int)], generated: int) -> (String, int)? { ... }
```

`tests/NAME.nika` of a package that `use`s the package reaches its names that
are not `pub` - functions, types, fields, methods - by the same paths as its
public ones, as a `test` block in the package's own files does (D1). The
program is still its own program, built and run as D5 says, and its `.stdout`,
`.stderr` and `.stops` are judged the same way.

### D15 — Nothing else does.

Another package, a program outside the package's `tests/`, an example and a
`tests/` program of a package that depends on this one see only `pub` names.
That a test reaches a name publishes nothing: no contract enters the ledger
for it, no `std.contracts` entry is needed, and the name may change without a
version raise.

### D16 — std's packages test their private names with `test` blocks.

A part of std written in Nikaia with its own manifest (`runtime`, `compiler`,
`within = "std"`) reaches its private names from a `test` block in its own
files (D1), not from a `tests/` directory. `lower-std` lowers the blocks as
functions with the list that names them, compiled into the compiler with no
`#[cfg(test)]`, and `nikaia test --std` runs every package's list. A program
in std's `tests/compiler/tests/` is not inside those packages and sees std's
public API only.

std's packages are not packages of their own in the build: their lowered code
is part of `nikaia-std` and calls `pub(crate)` Rust beside it (`env::pairs`
from `runtime/env.nika`), they have no `src/` directory, and a `within = "std"`
package used as a dependency is not checked as std. A `test` block sees what
D14 gives and needs none of that: one way, not two. The `pub(crate)` Rust these
packages call is described in `std.contracts` with `pub = false`, by the rule
every package's own Rust has
([ADR-rust-boundary-1](adr-rust-boundary-1.md) D24-D28).

### D17 — A package is built for its own tests as its own crate, with every item `pub`.

A `tests/` program is its own Rust crate and the package another
([ADR-286](adr-286.md) D19), and the package's private items are emitted
without `pub`, so rustc would refuse what D14 allows. The package a `tests/`
program of its own links is therefore lowered from its source for that program
with every item `pub`: a build of its own, with that choice in its cache key,
linked by the package's own `tests/` programs and by nothing else. The
package's ordinary build is unchanged and stays private, so rustc remains the
one enforcer [ADR-286](adr-286.md) D2-D3 keep: no second build sees the
widened one. The `nikaia-std` crate gains no `pub` item for any test.

### A test with parameters

### D18 — A test with parameters is handed to the prover first, with its parameters free; it is proved for every value, refuted with the failing input, or sampled.

`nikaia test` hands a test with parameters to the prover as it hands it a
function's body. A parameter the prover knows nothing about stands for every
value of its type, as a function's parameter does, so the logic needs no
`forall`. There are three outcomes:

| the prover | then |
| :--- | :--- |
| **proves** every `assert` of the test | the test holds for every value of its parameters and is not run. The proof is kept in `nikaia.proofs` ([ADR-270](adr-270.md) D19), and `--locked` checks it again without searching |
| **refutes** one | the solver's counterexample is the failing input. It is shown in the report and the test is run again with it, as a test without parameters is, to confirm it. A counterexample that does not fail when run is a fault of the prover and is reported as one, never as a pass |
| **does neither** (a loop without an invariant found, text, the budget spent) | the test is sampled: run on generated values of its parameters. The report says *sampled*, not *proved* |

**A parameter's domain** is stated in one of two ways, and both are read by
the prover and by the sampling:

* an `assert` at the top of the test, read as the test's precondition, the way
  [ADR-contracts-v1](adr-contracts-v1.md) D4 reads one in a function: values
  outside it are not inputs, and the prover assumes it rather than proving it;
* the type's own rule ([ADR-contracts-v1](adr-contracts-v1.md) D18-D20, a
  property of [ADR-381](adr-381.md)): a `User` whose rule says `age >= 0`
  brings it with it.

```nika
test "an age is printed without a sign" (age: i32) {
    assert(age >= 0 && age < 150)            // the domain: a precondition
    assert(!show(age).starts_with("-"))
}
```

**Sampling.** The runner generates values for the parameters: whole numbers,
text and `bool`s directly, a struct field by field. A type whose values need a
shape implements `Generator`: `arbitrary()` gives a sample and `edge_cases()`
the values tried first. Only values inside the domain are inputs. The prover
does not read `Generator`: `arbitrary()` written with `random_range(0, 100)` is
code, not a domain, and serves the sampling only.

**A test without parameters is run** (D2): for the one case it names, running
it is exact, and the prover does not read it.

**What is recorded.** For each test the build records how it was held -
*proved for all values*, *sampled*, or *run for one case* - and which `pub`
functions the test calls. `nikaia test` prints the first for each test, and
[ADR-registry-v2](adr-registry-v2.md) D18 reads the record.

**Why.** Each test gets the strongest answer that can be had, and the report
says which one it was. Where the prover succeeds, *tried many values* becomes
*holds for all values*; where it does not, the test is no worse off than a
sampled one. A counterexample comes from the solver's model, not from chance,
so a refuted test needs no shrinking. The confirming run is what keeps a
prover fault from failing a correct program silently in one direction, and
the checked certificate ([ADR-270](adr-270.md)) from passing a wrong one in the
other. A failed proof does not fail the test, because the prover never refuses
what it cannot read ([ADR-contracts-v1](adr-contracts-v1.md) D9); so the
exception of [ADR-contracts-v1](adr-contracts-v1.md) D29 stands for a test with
parameters too: an `assert` in a test that is not proved is not `NK1300`.

## 5. Consequences

* Part III 14.1 states D1-D10 and D14-D17, and 14.3 states D18; Part I gains
  the module `std::mem` with D11 and D12; `std.contracts` carries
  `fs::scratch`.
* An example whose result is a file is a package with `NAME.in/` and
  `NAME.out/`; its input files are in `NAME.in/`, not loose in `tests/`.
* A test that counts allocations fails when an operation starts allocating
  where it did not; that is what it is for. The cost is two per-thread counters
  in the program's allocator.
* The pure functions written for a branch no program reaches are tested
  directly by `test` blocks beside them, with no new public `std` API (D16),
  and a compiler pass entry is called by a `test` block in the compiler
  package's own file.
* A `tests/` program can depend on a private name: a refactor of the package
  changes its own tests, which is where that cost belongs.
* **A proved test costs no run, and its proof is one more entry of
  `nikaia.proofs`.** `nikaia test` asks the prover for every test with
  parameters, under the build's counted budget.
* **The prover's reach decides how often D18 pays.** It reads whole numbers,
  indexes and lengths; a test over text or nested structures is *sampled* until
  the prover reads more. The report says so for each test, so the gain is
  visible where it exists and not claimed where it does not.
* **A `test` block is how a package describes a function by example**, and the
  registry weighs an example by D18's outcome
  ([ADR-registry-v2](adr-registry-v2.md) D18).

## 6. What this does not decide

* **Placeholders for what differs between runs** - a timestamp, a path, a
  process id. `trycmd` writes `[..]`, `insta` redacts; a program that prints
  the time cannot have an output test.
* **A file system in memory.** A `Root` is a directory; D10 is the disk-backed
  half.
* **A value's address**, as a number or to write through (D13).
* **A test of one std package reaching another's private names** (`compiler`
  calling into `runtime`): D15 refuses it; a case that needs it is a new
  question.
* **Where D18's record of a test is kept, and how many values a sampled test is
  given.** Both are settled by the build of D18.
* **Contracts proposed from what samples show** (option D). What a package
  publishes without its author writing it is a question of its own;
  [ADR-prover-loops-v1](adr-prover-loops-v1.md) D5 and D6 cover the candidates
  for a loop's invariant.
