# ADR-solver-euf-v1: Uninterpreted functions are decided by an e-graph inside the CDCL(T) engine, each of its clauses checked by replaying congruence closure, and combined with arithmetic by interface equalities taken from the models

**Status:** Accepted
**Date:** December 20, 2026 (the EUF lane; "The solver reads and answers
uninterpreted functions (EUF) by an e-graph" (#3895), "The solver decides
arrays (select, store) by read-over-write and extensionality lemmas" (#3897))
**Answers:** how the solver reads `declare-sort` and `declare-fun` with
arguments, decides equality with uninterpreted functions during the search,
certifies every conflict and propagation of that reasoning, combines it with
linear arithmetic, and gives a model that is checked
**Supersedes / Related:** [ADR-270](adr-270.md) D5 (one proof log, replayed
without search), D13 (further theories: an e-graph, model-based combination,
arrays by lemmas), D28 (the refinement lemmas of non-linear terms, whose loop
and schemas this record reuses); [ADR-solver-xor-v1](adr-solver-xor-v1.md)
(the pattern of a theory with its own proof step)

## 1. Question

ADR-270 D13 decides *that* uninterpreted functions are an e-graph with
congruence closure and *that* the combination with arithmetic is model-based.
It leaves open what reaches the e-graph, what the proof log writes for its
reasoning and how the checker accepts it without trusting the e-graph, how a
model-based combination fits an engine whose atoms are fixed before the search,
and what a model of a function is.

Without an answer the QF_UF, QF_UFLIA and QF_UFLRA logics stay closed
(`(declare-fun f (Int) Int)` is refused), and arrays (#3897), which ADR-270 D13
puts over the e-graph, cannot start.

## 2. How others do it

| solver | its answer | proofs | source |
| :--- | :--- | :--- | :--- |
| z3 | an e-graph is the core every theory hangs on; congruence closure with a proof forest; model-based theory combination | proof terms (`trans`, `monotonicity`), not checked by a small kernel | de Moura and Bjørner, "Model-based theory combination", SMT 2007; TACAS 2008 |
| cvc5 | an equality engine per theory, combined through a care graph of shared terms | Alethe and LFSC: `cong`, `trans`, `eq_transitive` steps | Barbosa et al., TACAS 2022 |
| Yices 2 | an e-graph core with theory solvers attached to its classes | none | Dutertre, CAV 2014 |
| veriT | congruence closure, Nelson-Oppen with LIA | Alethe, checked by Carcara | Bouton et al., CADE 2009 |
| the textbook procedure | union-find with a proof forest, a signature table and use lists; an explanation is the input equalities on the forest's paths | - | Nieuwenhuis and Oliveras, "Fast congruence closure and extensions", Inf. Comput. 2007 |

What does not transfer: the proof terms of z3 are not replayed by a kernel of
the size ADR-270 D5 sets, and the care graph of cvc5 is the eager
Nelson-Oppen exchange D13 rejected.

## 3. Options, weighed

* **A. Ackermann reduction.** The reader replaces each application by a
  variable and adds, for every pair of applications of one function, the
  clause "equal arguments give equal values". Nothing new in the engine or the
  checker; quadratic in the applications of one function (a QF_UF file with
  2 000 applications of `f` gets two million clauses).
* **B. Congruence lemmas on demand only.** The D28 loop runs the engine on the
  abstraction and adds the `congruence` lemma a model breaks. No new step and
  no e-graph; a chain `a1 = a2 = ... = an` with `f(a1) ≠ f(an)` needs a round
  per link the model happens to break, each round a run from the start.
* **C. An e-graph theory in the engine, its clauses checked by replaying
  congruence closure, the combination by interface equalities in rounds.**
  One proof step, a checker rule of a few hundred lines, the e-graph decides
  every pure-UF consequence during the search.
* **C'. As C, but each step carries the chain (congruence and transitivity
  hints).** The checker follows the chain in linear time instead of closing.

| | D1 the logics open | D2 the compiler works | D3 no cost for the common case | D4 consistent | if it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | yes, until the pairs explode | yes | yes | yes | the large QF_UF files are out of reach |
| **B** | yes, slowly | yes | yes | yes | transitivity chains cost a run per link |
| **C** | yes | yes | yes: a query without an application has no e-graph, one length test | yes: each clause is checked like a learned clause | the checker refuses the step and the answer is `wrong`, never trusted |
| **C'** | yes | yes | yes | yes | a larger log and a second rule for the same fact |

C over C': the closure the checker runs is bounded by the classes the clause's
equalities touch (D2), so the chain saves little; C' stays open as a measure if
the checker's time on QF_UF shows otherwise (§6).

## 4. Decision

Option C.

### D1 — An application is a column; the reader purifies it and keeps a table.

* **Sorts.** `(declare-sort S 0)` declares a sort whose values are integers:
  a column of sort `S` is an integer column no arithmetic atom names, because
  the script is well sorted. Sound for quantifier-free formulas, because the
  integers are infinite and a model of `S` needs only as many values as the
  formula has terms. A sort with parameters (`(declare-sort S 1)`) is refused,
  `unsupported`.
* **Functions.** `(declare-fun f (S1 ... Sn) R)` with `n >= 1` declares `f`.
  Each application `(f t1 ... tn)` becomes a fresh column `|sv!|uf:k`, the
  same way the non-linear terms of D28 become `|sv!|nl:k`: an argument that is
  not a variable gets its own `|sv!|arg:k` with its equality as a fact, and the
  same function over the same argument columns is one column (hash-consed).
  The table `SvApp { col, func, args }` stands beside `SvNl` in what the reader
  returns, and the encoding carries it into the query: `SvQuery.apps`, the
  application's column, the function's number and the argument columns.
* **Bool.** A Bool-valued application is a predicate: its column is a node
  of the e-graph, and its use as a formula is the equality `c = t` with one
  column `|sv!|uf:true` per query that stands for true. Congruence then
  decides a predicate as it decides any equality, with no arithmetic between
  (a 0/1 column read by `c >= 1` would leave the predicate's truth to the
  arithmetic, which the e-graph does not see). A Bool argument is the
  formula's 0/1 column.
* **Equalities.** An equality of two terms of an uninterpreted sort, or of two
  integer columns of which one is an application or an argument, is the atom
  `x - y = 0` (`SvRel::Eq`) the reader writes today; `distinct` is the pairwise
  negations. An `ite` of an uninterpreted sort is a fresh column with the two
  implications, as the reader does for integers; an application inside an
  `ite` branch is read like any other, its argument columns declared with it.

### D2 — One proof step, `EufClause(lits)`, checked by congruence closure.

* `EufClause(lits)` is a clause entry, accepted where congruence closure over
  `SvQuery.apps`, started from the equalities the clause's literals deny,
  puts the two columns of one equality the clause asserts into one class.
  Spelled out: for each literal `2a + 1` of the clause whose atom `a` is a
  two-column equality `x - y = 0`, `x` and `y` are merged; congruence merges
  two applications of one function whose arguments are pairwise merged; the
  clause is accepted when some literal `2b` names a two-column equality whose
  columns end in one class.
* The closure is the textbook one (union-find, use lists, a signature table),
  started empty for each step: its cost is bounded by the applications whose
  arguments the clause's equalities touch, not by the query.
* An equality of a column with a constant, or of more than two columns, is
  not an EUF atom: the rule ignores it, so a clause that needs it is refused.
  The reader never needs one (an argument constant is an `|sv!|arg:k` with its
  fact).
* The rule lives in its own file (`sv_check_euf.nika`), called from the
  dispatch of `sv_check`; it adds one rule to the checker in ADR-270 D5's
  budget, as D13 allows one per theory.

A learned clause that resolves EUF clauses with others is a `Learn` step,
checked by reverse unit propagation as before.

### D3 — The e-graph is a theory that wraps the arithmetic one.

`SvUf[T: SvTh]` is an `SvTh` that holds an `T` and an e-graph over the
columns that are applications or arguments:

* **Routing.** A literal over columns of uninterpreted sorts only goes to the
  e-graph alone; a two-column equality over e-graph nodes of integer sort goes
  to both; every other literal goes to `T` alone.
* **Closure.** Union-find with a proof forest, use lists and a signature table
  (Nieuwenhuis and Oliveras 2007); every merge and every signature entry is
  recorded on a trail per decision level and undone by `backtrack`.
* **Propagation.** An equality atom whose columns are in one class is
  propagated true; one whose classes are held apart by an asserted disequality
  is propagated false.
* **Conflict.** An asserted disequality whose two sides end in one class.
* **Explanation.** The input equality literals on the proof forest's paths,
  a congruence edge explained by its arguments' paths in turn; the clause is
  the negated explanation with the conclusion, logged as `EufClause` once, when
  the conflict analysis asks for it, as the XOR clauses are (lazily).

A query with no application builds no `SvUf` and runs `T` directly.

### D4 — The combination adds interface equalities in rounds, as tautologies.

The engine's atoms are fixed before the search, so an equality the combination
needs is added between runs, by the loop of D28:

* When the engine answers sat, the round holds the arithmetic model against
  the e-graph: two applications of one function whose argument values agree
  but whose values differ break that function's table. Each of the two is
  then paired with every application of its function, by each pair of
  distinct argument columns and by the pair of the applications: one broken
  model names all the rivals of an application at once, so the rounds grow
  with the functions, not with the pairs met one by one.
* For each such pair the round adds the interface equality
  `(or (= x y) (not (= x y)))` to the facts. The check of a proof re-derives
  these formulas from the pairs alone (`sv_euf_facts`), never takes them from
  the solver, and checks the log against the facts with them; sound because
  each is a tautology. It gives the engine the atom; the e-graph and the
  arithmetic then decide it in the next run.
* A run with no such pair is a model of the query (D5). The rounds share D28's
  budget; past it the answer is `unknown (combination, budget)`.
* A query with non-linear terms and applications runs both kinds of lemma in
  the same loop.

### D5 — A model gives every function a table, and it is checked.

* The value of a column of an uninterpreted sort is an integer: the classes
  of the e-graph numbered, distinct classes distinct numbers, unless the
  arithmetic fixed it.
* A function's interpretation is the table of its applications' argument
  values to their values, and a default value for every other argument;
  printed as a `define-fun` with a nested `ite`.
* An answer of sat is given only where the model passes the verifier: every
  two applications of one function with equal argument values have equal
  values (the table is a function), and every fact holds with each application
  read as its column. A model that fails is a defect, answered `unknown`, never
  sat.

### D6 — Arrays are an uninterpreted sort with `select` as a function, and their axioms are lemma schemas.

For #3897: `(Array I E)` is a sort of the kind of D1, `select` a function of
two arguments, `store` an application whose column is the new array. The
axioms are schemas of `sv_lemma.nika` over the table of D1:

* `row-hit`: `select(store(a, i, v), i) = v`, added for every `store` before
  the first run;
* `row-miss`: `i ≠ j` gives `select(store(a, i, v), j) = select(a, j)`,
  added where a model breaks it, with the fresh application `select(a, j)`;
* `ext`: `a ≠ b` gives `select(a, k) ≠ select(b, k)` for a fresh index column
  `k`, added once per disequality of two arrays the model holds apart.

The checker derives each instance as for D28; no further proof step.

### D7 — Where it lives.

The e-graph is `sv_egraph.nika`, the theory `sv_egraph_theory.nika`, the
checker's rule `sv_check_euf.nika`. The files other lanes share (the SMT-LIB
reader, the encoding, `sv_proof`, `sv_check`'s dispatch, `sv_trim`, `sv_ask`,
the lemma schemas) change only by the lines that join these in, each in a
commit of its own.

## 5. Consequences

* QF_UF, QF_UFLIA and QF_UFLRA are read and answered, each answer checked: an
  unsat by the log with `EufClause` steps and the lemmas the checker derives,
  a sat by evaluating the model with its tables.
* The checker grows by one rule; it trusts neither the e-graph nor the
  rounds, only the closure it runs itself.
* A pure-UF query never runs a round; a mixed one may run several, each a run
  from the start. Measured against z3 on the compared set
  (`docs/solver-workload.md` §9).
* The walk can name a call whose result it does not know as an application,
  and two calls with equal arguments are equal (#3895).

## 6. What this does not decide

* Interface equalities found during the search instead of between runs (new
  atoms in a running engine); a later version, if the rounds dominate the time
  on QF_UFLIA.
* The chain hints of C' in the proof step, if the checker's closure dominates
  its time.
* Theory propagation from the arithmetic to the e-graph beyond the equality
  atoms the query has (bounds implying equalities).
* Quantifiers, and sorts with parameters.
* The Alethe export of an `EufClause` (it maps to `eq_congruent` and
  `eq_transitive` steps); built with the export when it is asked for.
