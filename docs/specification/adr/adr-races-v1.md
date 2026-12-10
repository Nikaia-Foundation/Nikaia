# ADR-races-v1: Whole Lines and Commuting Updates Run in Any Order; Every Other Update Is Refused Unless Its Resource Says So; a Report Lists Every Meeting

**Status:** Accepted
**Date:** December 6, 2026 (owner, "ja zu H")
**Answers:** where tasks may write standard output or update a `SharedMut` in
any order: never, always, or where the program says so
([#3212](https://github.com/Nikaia-Foundation/Nikaia/issues/3212))
**Supersedes / Related:**
[ADR-async-v7](adr-async-v7.md) D7: a task that changes a name bound outside it is refused; D46: `NK2104` compares touch sets and skips what it cannot read.
[ADR-touch-kinds-v1](adr-touch-kinds-v1.md) D1-D6: the resources a touch set names; a `SharedMut` is named as `lock(p)`, by the binding that holds it.
[ADR-output-buffering-v1](adr-output-buffering-v1.md): standard output is buffered by line or by block.

## 1. Question

`NK2104` refuses every pair of a task and a statement of its window that meet on
a resource. Two tasks that each print a line are refused, and so are two tasks
that each add one to a counter. Both are what most concurrent programs do, and
in both the order cannot change what the program means: a line stays whole, and
a sum is the same in every order. Where does order matter enough to refuse, who
says so, and how does a program whose output order does matter find the places
it no longer refuses?

## 2. How others do it

The comparison is in #3212 (*How other languages do it*). In short: Go, Java,
Erlang and Rust keep a printed line whole and leave the order between threads
open, and check nothing when building; Rust and Swift check values but not
output; OpenMP's `reduction(+: x)` and Clojure's `commute` say that an update
commutes and nobody checks that it does; race detectors (ThreadSanitizer, `go
-race`) see only the run that happened. What transfers: a whole line in any
order is what every one of them accepts. What does not: none proves that an
update commutes, and none lists, before the program runs, every place where
order is left open.

## 3. Options, weighed

#3212 weighs A (refuse everything, today), B (whole lines free), C (commuting
updates free, checked), E1-E3 (a marker on the resource, on the task, or
both), F (lines held back and printed in source order), G (E3 and F per
resource) and H (the owner's proposal, 2026-12-06). E1 alone puts a word on
what is normal; F holds output back, so a long task delays every line after it;
G needs two markers in two places. H is chosen.

## 4. Decision

### D1 - A whole line on standard output or standard error meets nothing.

`println` and `eprintln` write a line and its newline as one piece: the
runtime puts it into the buffer, or onto the stream, whole, and no other
task's line comes into it. Two tasks, or a task and its window, that both
write whole lines to the same stream are not refused; the order of their lines
is open. `print` and `eprint` write part of a line; a pair in which either side
writes part of a line to the stream the other writes meets as before
(`NK2104`). Reading standard input stays a write (touch-kinds-v1 D2).

*Since December 10, 2026 ([ADR-output-buffering-v1](adr-output-buffering-v1.md)
D5):* on standard output the piece that arrives whole is a whole call, a line
end or not, and a `whole` block of several calls; a `print` inside a `whole`
block counts as writing whole lines here. The order of the pieces across tasks
stays open. Calls that belong together outside a block are not found.

### D2 - A file written only in whole lines through an appending handle meets nothing.

`File::line(mut self, text: String) throws` writes `text` and a newline in one
write; a newline inside `text` is refused when it runs (it would make two
lines from one call). A handle opened with `append: true` puts each such write
at the file's end whole. Two places that write the same file, both only
through `line` on a handle opened with `append: true`, are not refused; the
order of their lines is open. Any other write to that file - `write`, `seek`,
`fs::write`, a handle opened without `append` - meets as before. The file is
the same where both paths are the same `file(path)` the touch sets name.

### D3 - Updates of one `SharedMut` that commute meet nothing; the compiler checks that they do.

Two `update` calls on the same `SharedMut` from two sides commute when each
lambda's body is one statement of one family:

* a number: `v += k` and `v -= k`, where `k` does not read the value;
* a number: `v = max(v, k)`, or `v = min(v, k)`, every update of the pair the
  same of the two;
* a set: `v.insert(x)`.

Such a pair is not refused. Any other update, any `set`, and any `get` or
`access` of the same value beside an update meets as before (`NK2104`): what
it reads or leaves depends on the order. `+ k` and `- k` commute where no step
overflows; a step that overflows panics in whatever order reaches it, as it
would on one line.

### D4 - A `SharedMut` created with `SharedMut::any_order(v)` may be updated from tasks in any order.

The program says it at the resource, once, where it is created. Every pair of
`update` and `set` calls on such a value is accepted; a `get` or `access`
beside them still meets, since what it reads is open. `SharedMut::any_order`
makes the same value as `SharedMut(v)`; only the check differs. The name is
the one #3212 used and may still be changed before it is built.

### D5 - A fixed order is written by the program, and `NK2104` proves it.

A program whose output order matters returns results from its tasks and prints
after the `join`, or keeps all writing on one line of control. Nothing holds
output back (F); a form that writes this for the program may come later as
sugar for it.

### D6 - `nikaia build --races` lists every meeting, for every kind of resource.

Each row: the resource, both places (file and line), the task, and one status:
`refused` (`NK2104`), `allowed: whole lines` (D1, D2), `allowed: commuting`
(D3), `allowed: marked` (D4) or `unchecked` (a call with no touch set,
`NK2127`). `--races=KIND` (`stdout`, `stderr`, `file`, `shared`, `stdin`,
`channel`, `lock`, ...), `--races=file:app.log` or `--races=shared:n` (one
resource), `--races-status=STATUS` and `--races-module=M` filter it;
`--json` prints the rows as JSON. A file is named by its path where that is
known when building, otherwise by the handle's binding and the line it was
opened on.

### D7 - The manifest's `[races]` table sets a level per kind.

```toml
[races]
stdout = "allow"
stderr = "allow"
files  = "allow"
shared = "allow"
```

`allow` (the default for every key) accepts what D1-D4 accept. `warn` accepts
it with the warning `NK2128`, naming the resource and both places. `deny`
refuses it with `NK2104`: every meeting on that kind is refused again, the
marker of D4 included, so a program whose output order matters proves it
everywhere. Read from the program only; a dependency's is ignored.

### D8 - `nikaia test` compares order-free lines as a multiset.

Where the program writes standard output or standard error from places D1
let run in any order, the output test compares the lines of that stream as a
multiset: every line as often as it is expected, in any order. A stream no
task wrote in any order is compared as written. A file of D2 that `NAME.out/`
names is compared the same way.

## 5. Consequences

* `NK2104` gains the exceptions D1-D4 and the levels D7; `NK2128` is the
  warning of `warn`.
* `File::line` and `SharedMut::any_order` are new `std` API.
* The runtime writes a `println` and an `eprintln` as one piece, also under
  block buffering.
* Tests that expect `NK2104` for two tasks printing lines, or for two
  counting updates, are rewritten to expect acceptance; tests for the
  refusals that stay are added.
* `--races` needs a touch set on every `std` function or shows `unchecked`
  rows; #3211 gave most of them one.

## 6. What this does not decide

* F, output held back and printed in source order: a later sugar for D5.
* Other commuting families (`*`, bitwise `|` and `&`, a map's counter): added
  when a program needs them.
* `par_iter` lambdas: Part II 12.6 asks `NK2104` of them, so D1-D4 hold for
  them as they hold for tasks.
