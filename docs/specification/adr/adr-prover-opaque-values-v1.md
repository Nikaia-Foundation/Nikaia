# ADR-prover-opaque-values-v1: A Value the Prover Cannot Count Is Still a Value It Can Compare for Equality - Text, Fields of Any Type and Their Literals

**Status:** Accepted
**Date:** December 20, 2026
**Answers:** whether the prover may read a claim `a == b` or `a != b` whose
sides are not whole numbers - a `String`, a field of any type, an enum
value - the first class of the checker's soundness census that is not
#798's;
[#4264](https://github.com/Nikaia-Foundation/Nikaia/issues/4264) (the census
classes of ADR-270 D30 item 2)
**Related:** [ADR-270](adr-270.md) D30 (the checker proved sound by the
language's own prover; what it cannot yet prove is the language's work list),
D5 (every proof has a certificate a small checker reads), D6 (the
certificates exported as Alethe);
[ADR-contracts-v1](adr-contracts-v1.md) D8 (what the prover reads), §7 ("claims over text,
lists, fields and calls beyond `len()`: the prover grows a theory at a
time, each by its own record");
[ADR-prover-walk-v1](adr-prover-walk-v1.md) D4 (a field path is a name of the
walk while nothing can change it);
[ADR-381](adr-381.md) D1 (a pure `bool` function is a named property; its
body is not read)

## 1. Question

The census of `packages/logic-sound` (#4310, #4263) found 43 + 21 claims and
proved none. Fourteen fail before any rule over elements is reached: the
claim is

```nika
let ruled = logic::sv_rule_input(query, c, query.atoms.len())
assert(ruled.why == "")
```

and `nikaia check --asserts` reports *it is not a comparison of whole
numbers the prover reads*. `why` is a `String`; the prover reads only
comparisons of whole numbers (`prove_terms.nika`, `claim_term`;
`is_whole_number` admits the integer types alone).

**Should the prover read `==` and `!=` between values it cannot count?**

## 2. How others do it

Every SMT-based verifier reads equality over any sort: an uninterpreted sort
with equality is the base theory of SMT (EUF), and Dafny, SPARK, Why3 and
Viper translate a string or a record field to a term of such a sort when
only equality is asked. Strings with length, concatenation and order are a
theory of their own (SMT-LIB `QF_S`); none of that is asked here.

## 3. Decision

### D1 - A value of any type is a name the prover compares for equality.

Where a claim, a condition or an assignment the walk follows is `a == b` or
`a != b` and the sides are not whole numbers, each side is read as a
**value name**:

* a local, a parameter or a field path (ADR-prover-walk-v1 D4: while nothing
  can change it) of any type whose `==` is the type's structural equality -
  a `String`, a `bool`, an enum without data, a struct or enum that
  `equates` by its fields;
* a literal of such a type (`""`, `"x"`, `Kind::A`) is a **value constant**:
  the same literal is the same constant, two different literals are two
  different constants.

A type with a written `Eq` of its own is not read: its `==` is a function.
`<`, `<=` and every other operation on a value name is not read; the claim
keeps its message.

### D2 - Value names are whole-number names of the solver, apart from all others.

The solver's logic stays what it is (ADR-270: linear arithmetic, certified,
exported as `QF_LIA`). A value name becomes a whole-number variable of a
sort the frontend keeps apart: it is never compared with a number and never
summed. A value constant becomes a fixed whole number, one per distinct
literal of its type in the query, so two different literals are unequal by
arithmetic and the certificate and its Alethe export need no new rule. Only
`=` and `≠` between names of one type, and between a name and a constant of
its type, reach the solver; nothing else can, so the numbers chosen for the
constants say nothing a program could see.

### D3 - The walk keeps what an assignment and a branch say of a value name.

`x.f = ""` makes `x.f` equal to the constant of `""`; a branch on
`s == "x"` adds the equality or its negation on each side, as for whole
numbers (ADR-prover-walk-v1). A struct literal `S { why: "", … }` that a
function returns gives the callee's result path that equality where a
single `return` states it (ADR-prover-stated-facts-v1 D3).

## 4. Consequences

* The fourteen `ruled.why == ""` claims no longer stop at *not a comparison
  of whole numbers*: they are read, and where they stay unproved the reason
  is the callee's body, which is a loop or a call over lists - the class of
  #798 and of the owner's question on rules over elements (#4264).
* A `bool` field and an enum field compare the same way; a `bool` local that
  the walk already reads as `0`/`1` keeps that reading.

## 5. What this does not decide

* Rules over list elements, induction, and reading a `bool` function's body
  (ADR-381 keeps it a name): #4264 and its decision for the owner.
* `std::bigint` read as an unbounded whole number, and the products of two
  unknowns (#386).
* Order, length beyond `len()`, concatenation of text: a theory of strings,
  asked when a claim needs it.
