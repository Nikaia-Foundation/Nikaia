# A formal semantics of Nikaia? Decision basis

Owner's question 3 of [#796](https://github.com/Nikaia-Foundation/Nikaia/issues/796),
2026-10-24: before deciding, what a formal semantics is, where the work sits and
what it would look like. Companion to [`formal-verification.md`](formal-verification.md).
Nothing concrete needs it now: no program, user or
measurement waits on it. It is the precondition of claim (a), a compiler proved
to preserve meaning, which is not aimed at.

**How to read this paper.** It is a decision basis of 2026-10-24, and the
question it served is decided (*Decided*, at the end). Sections *The syntax is written*, *How a rule
becomes provable*, *Checking the rules without people* and *A reference
interpreter* were added on 2026-11-29 from the owner's discussion of the north
star ([`formal-verification.md`](formal-verification.md) section 5); they are
findings and ideas, not decisions. Issues that touch a formal semantics:
none for the language as a whole; "Write down the semantics of the reduced
Nikaia subset that copy-and-patch stencils are proved against" (#1593,
`blocked`, `future`) for a subset; termination, decided by the owner on
2026-11-30 (report first, require later; #1577).

## From zero

A program's **meaning** is what it does when it runs: the values it computes,
what it prints, where it stops. Today that meaning is written down in two
places: in the specification's prose (Parts I-III, about 6,700 lines), and in
what the compiler does, because a program is lowered to Rust and Rust decides
the rest. A **formal semantics** writes the meaning a third time, as rules in a
mathematical notation, so precise that a machine can check a proof about it.
It is to the prose what a grammar is to "a statement is roughly a line".

It has three parts: the **syntax** (which texts are programs), the **static
semantics** (typing, ownership, what is refused) and the **dynamic semantics**
(what a program does when it runs). The first exists already (*The syntax is
written*); the rest of this paper, the gaps included, is about the other two.

## The same three constructs, three ways

**Prose** (Part I, as written today):

* 2.2: *an arithmetic result that does not fit is an inconsistent program
  state, like an index past the end of a list or a division by zero, and the
  program stops.*
* 3.3: *a `while` loop repeats its body as long as its condition is true.*
* 3.4: *the `match` expression compares a value against a series of patterns*;
  `else` is *the arm taken when nothing above matched*.

**Formal, big-step** (one common notation; `σ` is the store, the values of the
names; `⇓` reads *evaluates to*; above the line what must hold, below it what
follows):

```
  ⟨e₁,σ⟩ ⇓ n₁    ⟨e₂,σ⟩ ⇓ n₂    n₁·n₂ ∈ [−2⁶³, 2⁶³−1]          ⟨e₁,σ⟩ ⇓ n₁    ⟨e₂,σ⟩ ⇓ n₂    n₁·n₂ ∉ [−2⁶³, 2⁶³−1]
 ───────────────────────────────────────────── MUL         ───────────────────────────────────────────── MUL-STOP
          ⟨e₁ * e₂, σ⟩ ⇓ n₁·n₂                                         ⟨e₁ * e₂, σ⟩ ⇓ stop(overflow)

      ⟨c,σ⟩ ⇓ false                         ⟨c,σ⟩ ⇓ true    ⟨b,σ⟩ ⇓ σ′    ⟨while c b, σ′⟩ ⇓ σ″
 ─────────────────────── WHILE-END        ──────────────────────────────────────────────── WHILE-TURN
  ⟨while c b, σ⟩ ⇓ σ                                   ⟨while c b, σ⟩ ⇓ σ″

  ⟨e,σ⟩ ⇓ v    armᵢ = pᵢ => eᵢ    ∀j<i: match(pⱼ,v) = no    match(pᵢ,v) = θ    ⟨eᵢ, σ ∪ θ⟩ ⇓ r
 ───────────────────────────────────────────────────────────────────────────────── MATCH
                          ⟨match e { arm₁ … armₖ }, σ⟩ ⇓ r
```

plus one rule per pattern shape for `match(p,v)` (seven plus eight in 3.4), a
rule for `stop` passing outward through every construct (*an `e₁` that stops
stops the product*), and the typing rules beside them: for example *a `match`
over an enum is complete when every variant is named*, the static side of
`NK1151`, which is what makes the `∀j<i … no` never run off the end.

**What writing them found at once** (checked in Parts I-II, 2026-10-24):

* **Operand order was not stated.** 8.1.1 fixed *statement* order only; nothing
  said whether `f() * g()` runs `f` or `g` first. MUL above silently chose left
  to right. With a `print` in each function the two choices are two different
  programs. 8.1.1 states it since 2026-12-30: as written, from left to right.
  The same day 3.3 got that a `while` condition is worked out before every
  turn, the first included.
* **Which `stop`?** 2.2 says *the program stops*; A.2 of Part III gives the
  exit status; the text a user sees is Rust's panic message. A formal rule must
  say whether the message is part of the meaning.
* **Big-step says nothing about a loop that never ends**: WHILE-TURN has no
  derivation then, which is the same as "no meaning". Non-termination, `async`
  pauses and `overlap` need small-step rules (one step at a time) or a
  coinductive reading. That is a choice of style with real cost.
* **A `match` reads what it binds** (3.4, 6.5): whether an arm takes a view or
  moves the value changes what `s` is afterwards. `σ ∪ θ` above hides that; the
  real rule needs a store that knows owned, viewed and moved places.

## The syntax is written

Of the three parts of a semantics, the syntax exists already in a formal
notation: the PEG in `crates/nikaia-compiler/src/parser_grammar.nika` (about 500
rules), which the compiler parses with
([ADR-grammar-syntax-v1](specification/adr/adr-grammar-syntax-v1.md)). What it
lacks to be the normative syntax: the specification does not cite it, and its ordered choice makes the order of its
alternatives part of what it says. A round trip `parse(fmt(t)) == t` would tie
it to the formatter. Everything below is about the other two parts.

## How a rule becomes provable

Take the rule for `*` (Part I 2.2: *an arithmetic result that does not fit
is an inconsistent program state, and the program stops*). Three pieces make
it provable, each written as a definition; in Nikaia, as a pure function that
never runs in the compiler and only stands for a meaning (a sketch):

```nika
enum Outcome { Value(i64), Stop }

// Part I 2.2
fn means_mul(a: i64, b: i64) -> Outcome sync {
    let p = a as i128 * b as i128          // exact
    if p < -9223372036854775808 || p > 9223372036854775807 {
        return Outcome::Stop
    }
    return Outcome::Value(p as i64)
}
```

1. **What Nikaia means**: `means_mul` above, one definition per construct,
   each citing its section.
2. **What the emitted code means**: a model of the few Rust operations the
   lowering writes, `checked_mul` where nothing is proved, a plain `*` (which
   wraps in a release build) where the check is dropped.
3. **The lowering rule as a relation** between the two.

The proof obligation is then one closed formula **per rule**, not per
program: for all `a` and `b`, where the facts that allowed dropping the check
hold, `means_mul(a, b) == Value(rust_mul(a, b))`. Our solver proves it and
writes a certificate, the checker replays it, and z3 or cvc5 can prove the
same formula through the SMT-LIB export (ADR-270 D6).

For `*` and `+` at `i32`, `u8` and `u32` this is built
(ADR-proven-lowerings-v1 D3): the formula is written from the compiler's table
of lowerings into `packages/semantics/src/lowerings.nika` and proved there. It
speaks of the exact product as one number, so it needs no non-linear
arithmetic. At `i64` and `u64` a number outside the type cannot be written
down in Nikaia; these, and every operation without a meaning function, are on
the list `crates/nikaia-compiler/src/proven_lowerings.axioms`.

**Where it gets hard.** Arithmetic and indexing are rules that stand alone. For
`while`, `match`, calls or ownership the statement becomes "for **every**
program, the emitted code does what the Nikaia program means". That needs the
full semantics of both sides and **induction over the structure of programs**:
what CompCert did in Coq. Whether our prover can grow that far, with induction
over trees and quantifiers, each step with a certificate for the small
checker, is the north star's research question.

**A step between: validation per build.** Instead of "for every program",
each build proves "this function and its Rust are equal". It needs no
induction over all programs, costs solver time per build, and not every
function will pass. It is how seL4 checks its binary.

**What it asks of the specification**: a second, formal form beside the prose,
in the three pieces above. Which form governs where they disagree has to be
decided; the Wasm specification has both and its formal rules govern.
`STYLE.md` would have to admit a notation; if the notation is Nikaia itself,
the rule that our tools are written in Nikaia holds and the rules are
executable, so the specification's examples can be run against them.

## The meaning of a row

A function body is one table of rows with cells
([ADR-body-steps-v1](specification/adr/adr-body-steps-v1.md)). This section
says what each of the ten kinds of row does, one line per case, so that the
lines can be moved into a proof assistant one by one. The same lines as a
program are `crates/nikaia-compiler/src/rows_run.nika`: an interpreter for
tests, with a body per kind. A line here and the program that disagree are a
defect of one of them.

It is level 2 of the table below for the *form* the compiler works on, not for
the language: that the rows of a construct mean what Part I says of it is an
obligation of its own (D11, 1).

### What a run is made of

| Sign | What it is |
| :--- | :--- |
| `P` | the places: for each name's place the value it holds, or `gone` (it moved or ended); a place no `set` reached is not in `P` |
| `s = p.f[i]…` | a spot: a place, then steps to a part of it, by a field's name or an index. A value nobody named has the place of its row |
| `V` | the views: for each its spot, and whether it is alive |
| `T` | the tasks that started and nobody waited for: for each its callee, what it was given, and what it changes, which is out of its place |
| `W`, `E` | what the calls wrote; which spots ended, in order |
| `S = (P, V, T, W, E)` | the state |
| `S ⊢ n ⇓ w, S'` | row `n` with everything it is made from, run in `S`, goes the way `w` and leaves `S'` |

A way `w` is one of `on v`, `break l`, `continue l`, `return v`, `throw v` and
`stop m`. **The rule of the way out**: where a part of a row goes another way
than `on`, the row runs no further part and goes that way itself, unless its
lines below say otherwise. A row for which no line fits is **stuck**: it has no
meaning, and the program that runs it is the compiler's mistake.

Four operations on the state are used below.

* **`hold(s)`**: the value at the spot `s`. Every step goes through the view
  that stands there, if one does. Stuck where a value on the way is `gone`, or
  where a view on the way is dead; `outside` where an index is not in the list.
* **`put(s, v)`**: `v` stands at `s`, and every view whose spot is `s`, a part
  of `s`, or something `s` is a part of, is dead from now on.
* **`look(s)`**: a new view of `s`, alive; where a view stands at `s`, that view.
* **`end(L)`**: for each entry of the list `L` in its order, which is a spot
  `s` of a place, fields and variants: `put(s, gone)`, and `s` is added to `E`. Where
  there is nothing at `s`, or `gone` stands there or on the way to it, it is
  stuck, unless the entry says *perhaps*: then nothing happens. A value that
  gave parts away and has nothing left that has to end counts as `gone` here.
  Stuck too where a part of the value at `s` is `gone` and another one still has
  to end: then the entries are the parts that are left. A **variant** on the way
  (`p.Shape::Pair.1`) is no step to a part: where the value there is another
  variant, there is nothing at `s`.

* **`receive(t)`**: task `t` is waited for. Where it is one of a value, `later t`,
  the row that waits for it runs, with what it holds at its places; the value it is
  `on` stands from now on wherever `later t` stood, and nothing where it goes another
  way. Where it is one with a handle, its result is there as for a `wait`, and its
  value is dropped. A `later t` that is used before is **stuck**.
* **`lost(t, e)`**: what stands where `later t` stood once `t` failed with `e`.
  Nothing is left of it that could end. The **first reader** in written order, the
  first task started that waits for `t`, or else the row itself, gets `e`, once.
  Every other read of it throws `task::Abandoned`, which carries `e`
  (ADR-async-v7 D8, D41, D43). A task that fails with that is cancelled: the row
  that waits for it does not run, so its fallback does not either, and the end of a
  block that waits for it goes on.

### Every row

1. The cell *waits* has three lists of rows that start tasks. `receive` runs for
   each task of the first list that nobody waited for yet, in the order they were
   started. Where one goes another way than `on`, the row goes that way and does not
   run; where that way is `throw`, the way out of this row is taken, as line
   4 of a `call` says. The second list is for the tasks that are waited for after the parts of the
   row have run and before the row itself does what its kind says; the third for a
   way out (`call`, 4, and `leave`).
2. Where the cell *read as* or *built* points to a block, that block runs in
   place of the row, with every line below. Otherwise the row runs by its kind.
3. After the way `on v`: where the cell *conversion* names a callee, `v` becomes
   what that callee gives for `v`. It is a call with one argument that cannot
   fail.
4. Then `end` runs on the first list of *ends here*. A row that goes another way
   does not run it.

### Kind by kind

**make.** With a text: `on` that number (the form
*decimal* one with a point), text, character (*scalar*), `true`, `false` or `null`. In the
block that catches, the form *caught* gives the error that was thrown. In the
block of a lambda, the form *given* gives the argument with that number. With
parts: they run in turn, then those of the block in the cell *filled in* (the
fields a literal leaves out), and it is `on` the value put together from what
they gave. A part of a struct is a `set` row of the form *part*, which carries the
name of its field and gives what its own part gave.

The form *code* is a lambda. Its part is its block and does not run. The `use` rows
of the block in the cell *filled in* run in turn, and it is `on` the lambda: the
block, and for each of these places what its `use` gave.

**use.** It stands for a spot: its place, or, where the row has no text and a view
stands at that place, what the view looks into (the program gave that place no
name); or the spot of its first part and a field; or the spot of its first part
and an index, which its second part works out, in its turn. A field that is a
number is that part in order; below zero it counts from the end. A first part
that is no `use` runs, and its value gets the place of its row. Then the cell *how* says what happens at this row:

| *how* | way | state |
| :--- | :--- | :--- |
| *read* | `on hold(s)`, with what it looks into in place of its views | the same |
| *copy* | `on hold(s)` | the same |
| *move* | `on hold(s)` | `put(s, gone)`: **the move happens at its own row** |
| *look* | `on look(s)` | the view is new |
| *change*, for an argument or a place a lambda takes | `on look(s)` | **the place is reserved**: this view has to be alive at the row of the call |
| *change*, for the target of a `set` | only the spot is worked out | the same: nothing is asked of the place yet |

Where `hold(s)` is `outside`, the way is `stop`. A `use` whose cell *name* says a
function of the program is `on` that function, and nothing else happens. **A move
through a view the program gave no name** (the fields `p with { … }` takes over)
leaves that view alive: it stands for what is left there.

A `use` of the form *type* is a type the program writes, with its type arguments
as its parts. It stands for no spot and never runs: where another row's parts run
in turn, it is not one of them.

**set.** One part: the target is the place in the cell *name*. Two parts: the
first is the target, a `use`, and its spot is worked out in its turn; the last
is the value. **The place is reached last** (D14): both parts have run, and now,
in one step,

1. the way is `stop` where the spot is `outside`. What stood at `s` itself may be
   `gone`: a part that moved out is set again, and the value is whole with it; a
   value on the way to `s` may not;
2. with a callee (`+=` and its like) the old value is read, `hold(s)`, and what
   is written is what the callee gives for the old and the new value; where the
   callee stops, the place is as it was;
3. a value that stood at `s` and has to be ended ends: the write ends it, and no
   cell says so;
4. `put(s, v)`, and it is `on` nothing.

So a right side that fails or stops leaves the target as it was, and a right
side that shortens the list is seen by the check of the index.

A `set` of the form *pattern* gives a place of a pattern its value and is a test
too: it is `on true`, or `on false` where its part is `outside` (a list pattern
names more than the list has). Where its part says *move*, the place holds `look`
of that part for now, and **the value moves when the arm is taken** (`branch`, 3).

The forms *new*, *changing* and *fixed* (`let`, `let mut`, `immutable`) say what
may be written later and through what; the form *gives* writes the value of the
block it ends, or of the branch that has the block. A run treats all four as the
plain `set` of one part. A `set` of the form *setting* is an option of a task or a
group: it is `on` its value, and no row takes it for an argument.

**call.** The parts run in turn, then those of the block in the cell *filled in*.
Then the callee gets what they gave. The full path of a variant as the callee asks
whether the one argument is that variant. What any other callee does is its ledger line's
matter; here it hands back the values of the places it may change, and a value,
an error or a stop. Then, at this row:

1. every view among the arguments, also a reserved place, has to be alive;
2. for each argument that says *change*: `put(s, v)` with what the callee left
   there, so **a change happens at the row of the call**, not at the `use`;
3. what the callee wrote is added to `W`;
4. it stopped: `stop`. It gave a value: `on v`, and a view it hands back of an
   argument is that argument's view. **It failed**: the tasks of the third list of
   *waits* are waited for, and a failure of theirs does not take the lead; `end` runs on the second
   list of *ends here*, and the way is `throw`. That list holds every value
   that ends on the way to where the error goes, so the blocks between run
   none of their own. What the call changed before it failed stays changed.

`emit` is a call that writes its argument to `W`: the item is handed out, and the
rule goes on.

An argument written with its name (`; by: 2`) is a `set` of the form *part*. It runs
where it is written, and the callee finds it by its name.

**A call of a value** has the callee `()`. What is called is the value at the place in
the cell *name*, used by the cell *how* after the arguments have run, or else the
value of the first part. A function of the program runs as any callee. A lambda runs
so:

1. what it holds stands at its places; a view it has of the place itself leaves the
   place as it is, and has to be alive;
2. its block runs with the arguments as *given*. An argument that says *change* is
   the value at that place, and what the parameter holds at the end is what the callee
   left there;
3. `on v` and `return v` are the value of the call, `throw e` is its failure, `stop`
   its stop. No other way leaves the block;
4. the places hold again what they held before. What the lambda owned has to be as it
   was where the lambda may be called again; where the call used it up (*move*, or a
   first part), what is left of it ends with the call. A change of a place around it
   stays, and the lambda may be called again.

**branch.** Its parts are pairs of a condition and a block, and perhaps a last
block alone.

1. The conditions run in turn until one says yes; its block runs, and no later
   condition does. Where none does, the last block alone runs; without one it is
   `on` nothing.
2. A condition is a row that says yes or no. For a pattern it is a block of the
   form *tests* (`block`), whose last part is the guard. So a guard that says no
   goes on to the next pair. A branch of the form *either* (the alternatives of a
   pattern) has only parts that say yes or no: the first that says yes decides,
   and it is `on` whether one did.
3. Where a condition says yes, the names of its pattern that wait for their value
   take it now: `hold(s)`, then `put(s, gone)`. A branch inside a guard takes only
   the names of its own patterns.
4. The value is what the place in the cell *name* holds, taken out of it. So each
   block writes its value with a `set`, and a block that leaves writes none.

`and`, `or` and `??` are branches. In the form *failure* (`catch`) the first block
runs, and where its way is `throw e` the second one runs, with `e` as *caught*;
every other way passes.

In the form *ready* (a race) the parts are pairs of a `start` and a block, behind
the settings. Every task starts. **Which one ends first is open**, and each order is
a run. Its block runs, and the `wait` without a part in it is for that task; before
it the others are cancelled: what they had is back in its place, and they give
nothing. With the setting `race` of `FirstOk`, a task that failed does not count;
where all failed, the way is `throw` with their errors, in the order they are
written.

**loop.** What its cell says holds at the start of a turn has to hold: a place it
names as set is there, one it names as moved is `gone`. Then the block runs.
`on`, and `continue` with no label or this loop's label: the next turn.
`break` with no label or this loop's label: `on` what the place in the cell
*name* holds, or nothing. Every other way passes.

**leave.** Its part runs, if there is one; then the tasks it leaves are waited for,
by the second list of *waits*, or for a `throw` by the third; then `end` runs on the second list of
*ends here*, which holds every value that ends on the way to where it leaves to;
then the way is `break`, `continue`, `return` or `throw`, by its form. The blocks
it leaves run no list.

**start.** The parts run as for a call. What the task may change is taken out of
its place until the `wait`; what it looks into has to stay alive until then. It
is `on` a task. **The callee may run here or at the `wait`**: a body means the
same with both, and the interpreter runs its tests with each. It ends before the
`wait` is done, and a value it was given that is still to come it waits for itself:
where that one failed, the task fails with the same.

What it may change is also what its lambda holds by *change*. In the form *handle*
the callees `join` (a `wait`), `cancel` (what it had is back, and it gives nothing)
and `start` take the task; with the setting `deferred` it starts only there, once.
The setting `catch` is a lambda that gives the value where the task fails. In the
form *free* nobody waits: the task runs at some time, and what it gives is dropped.
Every other task is waited for or cancelled before the function is over: a body that
leaves one is stuck.

**wait.** Its part gives the task; without a part it is the one that `receive` or
the race is about. What the task borrowed is back in its place,
and the lines 1 to 4 of a `call` follow, at this row.

**block.** The parts run in turn, then those of the block in the cell *filled in*
(whether the handler of a loop reads on or leaves it). Then it is `on` what the
place in the cell *name* holds, or nothing; its values end with the first list of
*ends here* (*Every row*, 4).

In the form *group* it is the same, and the second list of its *waits* names the
tasks started in it, so its value is what its last line gave, after they ended. In
the form *later* there are two parts, a `start` and the row that waits. The first
runs, then the `use` rows of the block in the cell *filled in*, which say what the
second takes along as for a lambda, and it is `on (later t)`. The second runs at
`receive`.

In the form *tests* each part says yes or no, and the first that says no decides:
the block is `on false`, nothing has moved, and the names of the pattern that
waited for their value are `gone`. Where none says no it is `on true`.

The form *unsafe* runs as the plain one: it says only that a row in it may call into
C, use a raw pointer or `assume`.

### What the owners' cells may not do

What a body gives does not depend on the cells of D7. A run without them, in
which every `use` reads the value and nothing ends, but a place is still changed
where the callee's declaration says so, gives the same value, the same way and
the same `W`. The interpreter runs each test with them and without them.

### The theorem

In words: **what the checker accepts never gets stuck.** A body whose cells the
checker of D8 confirms uses no value after it moved or ended, ends every value
once, and changes nothing under a view that is still read.

In signs. Let `ok(B)` say that the checker accepts the body `B`, with the ledger
lines of the functions it calls, `r` be the last row of `B`, and `S₀` a state
that holds just the parameters, each as its declaration says. Then for every run

```text
ok(B)  ⇒  S₀ ⊢ r is not stuck
ok(B) ∧ S₀ ⊢ r ⇓ w, S'  ⇒  w ∈ { on v, return v, throw v, stop m }
ok(B) ∧ S₀ ⊢ r ⇓ w, S' ∧ w ≠ stop m
      ⇒  every value of S' that has to be ended is in w or in a parameter
```

"Not stuck" is, line by line, what a use after the end and a change under a view
are here:

| What goes wrong in a program | The line that has no meaning |
| :--- | :--- |
| a value is used after it moved or ended | `hold(s)` with `gone` on the way |
| a value ends twice | `end` where `P(p)` is `gone` |
| a value never ends | the third line of the theorem |
| a value is changed under a view that is still read | `hold` through a dead view; line 1 of a `call` |
| a place is used before it was set | `hold(s)` where the place is not in `P` |
| a task's value is used before it was waited for | a use of `later t` |
| nobody waits for a task | the last line of `start` |
| the loop's cell is wrong | the first line of `loop` |

The proof goes by induction over the rows, which works because a row's parts stand
before it: what the checker holds of the state in front of a row (which places are
set, moved or perhaps moved, what each view looks into, what is still read) is
true of `S`, and the row keeps it true. At a `loop` the induction is over the
turns, and what is kept is the loop's cell. Nothing in it depends on how D7 found
the cells. It is not made yet; it stands on the list of obligations.

What the theorem does not say: that a run ends, that a program does what its author
meant, and anything about code outside the rows (`extern "C"`, `unsafe`, the bodies
of `std` in Rust), whose ledger lines it takes as given.

## Checking the rules without people

A proof shows that the compiler fits the rules; no proof can show that a rule
says what was meant, because what was meant is written nowhere formal. What
the language **should** mean is a choice, made by the owner as today; it is a
decision, not a check. Everything after it can be done by machine. A rule
written wrong leaves traces a machine finds:

1. **Properties proved of the semantics**: every rule total (an outcome for
   every input), the meaning unique (where concurrency does not allow several
   on purpose), type safety (a program the checker accepts never gets stuck),
   laws of the operations (`means_mul(a, b) == means_mul(b, a)`, a `Value`
   always inside its type).
2. **Two independent formulations proved equal**: the same meaning written
   twice, differently (big-step and small-step), from separate sources and by
   different models. A shared mistake is not ruled out, only unlikely.
3. **Agreement with formal models that are not ours** where they overlap:
   integers with the SMT-LIB theories z3 and cvc5 work in, the emitted Rust
   with the model Kani and CBMC work in (or MiniRust), floats with IEEE-754 as
   these tools formalise it.
4. **One form governs**: the formal rules are the specification and the prose
   explains them, so no step compares the two by hand; a disagreement is a
   defect of the explanation.

## A reference interpreter

A second implementation from the same specification, by the same kind of
author, can carry the same misreading; then a comparison finds nothing, and
it proves nothing either. What it does find are defects only one side has
(optimisations, dropped checks, the runtime, rustc), and an executable
specification can be tried on examples. Rules written in Nikaia (above) give
the second without building a second compiler; for the first, generated
programs with an oracle ([`formal-verification.md`](formal-verification.md)
7.5) need no interpreter. So the north star does not ask for one.

## What it would be used for

1. **Finding gaps in the prose**, as above: the cheapest and surest gain.
2. **The statement claim (a) is proved against** (semantic preservation): no
   formal source semantics, no theorem.
3. **The meaning the prover reasons about.** Today *proved* means proved about
   the compiler's own reading of a program (ADR-270's certificates are checked,
   the facts they start from are not). A formal semantics is what a soundness
   proof of the prover, or of the checker, is stated over.

## Where the work is

| Part of the language | Difficulty | Why |
| :--- | :--- | :--- |
| Syntax | **written** | the grammar; declaring it normative and a round-trip test (*The syntax is written*) |
| Integers, overflow, `wrapping_`/`checked_`, `if`, loops, `match`, structs, enums, calls | low | textbook; the rules above; floats need IEEE-754 as a library |
| `T?`, `??`, `throws`/`try`, `panic`, `break`/`continue`/`return` | low-medium | one outcome kind each, passed outward |
| Ownership, `ref`, views, the four doors (Ch. 6), the tether and the ledger | **high** | RustBelt and Stacked/Tree Borrows show the size: research-level; the typing side (what is refused) is larger than the running side |
| `async` by default, `overlap`, `spawn`, `user_parallelism` (Ch. 8) | **high** | needs small-step, interleavings and a memory model for shared data |
| `comptime`, build-time code (Part II) | medium | the same rules run at build time; the hard part is what the build may observe |
| Traits, generics, monomorphisation | medium | elaboration into a core first, then the core's rules |
| Text (bytes, scalars, graphemes), collections, `std` | medium, large | each `std` entry is a rule or a model; Unicode tables as data |
| Effects, input/output, `extern "C"`, `unsafe`, `assume` | outside | modelled as an oracle; `unsafe` is where the semantics stops promising |

Rough size, from comparable work and from memory, not measured: a core
(first two rows, no ownership, no concurrency) is a few hundred rules, some
thousands of lines in a proof assistant; the whole of Part I with ownership
and concurrency is comparable to the Wasm or CompCert C semantics, tens of
thousands of lines and person-years.

**Tools.** A machine-checked proof today needs a proof assistant: Lean 4, Rocq
(Coq) or Isabelle (Wasm has all three; CompCert Rocq; CakeML HOL4); the K
framework gives executable semantics with less proof power. Rules written in
Nikaia keep the rule that our tools are Nikaia and can be run, but today they
cannot be proved: the prover is linear arithmetic, not a logic for theorems
about programs. Whether it can grow into one is the north star's research
question; under it an outside proof assistant would be one more independent
check, not the foundation, and whether one may enter the repository at all is
the owner's.

## Cheaper forms, in order of cost

| Level | What | Serves | Cost |
| :--- | :--- | :--- | :--- |
| 0 | Prose as today; the syntax already a grammar the compiler parses with | - | - |
| 1 | Paper rules for a core, beside the prose (as the Wasm specification does), not machine-checked | gaps (1) | small; drifts unless kept with the prose |
| 2 | **Executable semantics**: the rules as Nikaia functions, one per rule, each citing its section, run on the specification's examples | gaps (1), a check of the rules themselves | medium; not a reference interpreter beside the compiler (*A reference interpreter*) |
| 3 | Mechanised core in a proof assistant; type soundness of the core | (2), (3) for the core | large; another language |
| 4 | CompCert-style preservation of the lowering | (2) in full | person-years |

## Risks

* **Freezing too early.** The language moves every day; each change
  to Part I would change rules too. Level 1 or 2 bounds that to the core.
* **Drift.** A third description that disagrees with the prose and the
  compiler is worse than two; it needs a check that ties it (level 2 runs the
  specification's examples against the rules; *Checking the rules without
  people*).
* **The wrong target.** The meaning is partly Rust's today (the panic text,
  operand order); formalising Nikaia without settling those formalises the
  lowering's accidents.
* **Cost against self-hosting**: every builder on semantics is one not on #125.
* **Without level 3**, *proved* (claim b) stays
  relative to the compiler's reading; a prover bug that agrees with itself is
  not caught.

## Decided

The owner (#796, question 3, 2026-11-30): a **proof of concept** of level 2,
for three constructs only, `*` with its stop on overflow, `while` and `match`
(*The same three constructs, three ways*): the rules as pure Nikaia functions,
each citing its Part I section, run against that section's examples ("A formal
semantics in Nikaia, as a proof of concept", #3006). It is the package
`packages/semantics`, run by `nikaia test --project packages/semantics`. The prose
stays normative; a rule that disagrees with it is a finding. Whether the work goes further, the
other levels, a notation for `STYLE.md` and whether a proof assistant may enter
the repository are decided after its findings.
