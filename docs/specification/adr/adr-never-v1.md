# ADR-never-v1: A function that never comes back says `-> never`, and a call of it is a jump

**Status:** Accepted
**Date:** 2026-12-12; D11: 2026-12-13
**Answers:** May a program write the type a jump has, so that a function that
never comes back (one that only fails, one that runs forever) says so, and
what does the compiler then check? It is [ADR-276](adr-276.md) §6's open
question *a `never` a program can write in a declaration*.
**Supersedes / Related:**
* [ADR-276](adr-276.md) D20, D27: `throw`, `return`, `break`, `continue` and
  the prelude's `panic(…)` have the type never; it fits every expected type
  without widening it. D27 rejected a `never` the compiler would infer for
  every function that does not return, because that needs a call graph
  nothing reads. This record lets the program write it instead.
* [ADR-276](adr-276.md) D6, D7: a body whose last statement is a `while true`
  no `break` leaves does not reach its end.
* [ADR-termination-v1](adr-termination-v1.md): `while true` is the visible
  mark of a loop meant to run forever.
* [ADR-258](adr-258.md): the four weights the options are weighed against.

## 1. Question

Should `never`, the type Part I 7.1 already gives a jump, be a word a program
can write, and where?

Without it, a function that only fails cannot be called where a jump stands.
`let user = find(id) ?? fail(f"no user {id}")` does not type: `fail` hands
back `()` as far as the caller knows, so the `??` has two answers that do not
agree, and an arm `else => fail("…")` is one of the answers of its `match`.
The program writes the `throw` or the `panic` out at every place instead, or
a dummy value after the call that nothing reaches. A server's accept loop,
written as a function, says `-> ()` and hides that it never comes back.

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Rust | `!`, written as a function's result (`fn exit(code: i32) -> !`); as a type anywhere else it has been unstable for years | the type in other positions (`Result<T, !>`) waits on coercion and inference questions; `std::convert::Infallible` stands in | from memory, not checked |
| Swift | `Never`, an enum with no cases, usable in any position; `fatalError` returns it | none worth naming; `Result<T, Never>` is common | from memory, not checked |
| Kotlin | `Nothing`, the bottom type; `throw` and `TODO()` are of it, any position | `List<Nothing>` and similar need the reader to know subtyping | from memory, not checked |
| TypeScript | `never`, the bottom type; a function declared `never` must not reach its end | used mainly for exhaustiveness checks, which Nikaia's `match` has without it | from memory, not checked |
| C / C++ | `_Noreturn`, `[[noreturn]]`: an attribute on the function, not a type | a second concept beside the type system; a function pointer loses it | from memory, not checked |

What does not transfer: Kotlin's and TypeScript's subtyping, which makes a
bottom type meaningful inside other types. Nikaia has no subtyping beyond
*fits*, and Rust below accepts `!` only as a result. A type that is useful in
every position needs both; a result needs neither.

## 3. Options, weighed

### Option A — Nothing is written (as today)

```nika
fn fail(message: String) throws {
    throw Invalid(message)
}

let user = find(id) ?? throw Invalid(f"no user {id}")   // fail(…) does not type here
```

### Option B — An attribute on the function

```nika
fn fail(message: String) noreturn throws {
    throw Invalid(message)
}
```

### Option C — `never` as the result of a function or of a function type

```nika
fn fail(message: String) -> never throws {
    throw Invalid(message)
}

let user = find(id) ?? fail(f"no user {id}")
```

### Option D — `never` as a type in every position

```nika
fn parse(text: ref String) -> Result[Config, never] { … }
struct Pending { reason: never }
```

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | every caller of a failing helper pays, at every call | the developer writes the jump out or a dummy value | none | a jump is never but a helper of one is not | nothing to undo |
| **B** | only the function that never comes back writes a word | the compiler checks the body as for C | none | a second spelling for a type the language already names | a new word to retire |
| **C** | only that function writes `-> never` | the compiler checks the body never reaches its end and types each call as a jump | none: below it is a type with no value, turned into Rust's `!` at each call | the type 7.1 gives a jump, now with a name a program writes | a narrow rule, widened by a later version |
| **D** | as C, and every generic position learns about a type with no value | the matching rules for a value that cannot exist, an empty `match`, an uninhabited struct | none at run time; the lowering stands `!` in for positions Rust refuses it in | as C | widening positions nobody uses, then keeping them |

C decides. B is the same check spelled as something other than the type the
specification already names (D4). D answers questions no program has asked
yet; C does not close them, and a later version widens the positions where a
program needs one.

## 4. Decision

### D1 — `never` is written as the result of a function or of a function type, and nowhere else.

`fn fail(message: String) -> never throws`, `fn serve(port: u16) -> never`,
a parameter `on_fatal: fn(String) -> never`. It is a type name of the
language, as `bool` is. Written as a parameter's type, a field's, a `let`'s,
a type argument (`Vec[never]`) or inside `never?` it is refused (`NK1390`):
no value of it exists, so in those places it says nothing a program uses.

### D2 — A `never` function's body does not reach its end.

Its last statement leaves: a `throw`, a `panic(…)`, a call of a `never`
function, a `while true` no `break` leaves (ADR-276 D6, D7), or an `if` with
an `else` and a `match` whose every branch ends so. Otherwise the function is
refused (`NK1391`), at its last statement. A function declared `extern` has
no body to check; its declaration is the claim (`exit`, `abort`).

### D3 — A `return` in a `never` function is refused.

A `return` comes back, with or without a value (`NK1392`). A `return` in a
lambda inside it is the lambda's.

### D4 — A call of a `never` function is a jump.

Its type is never, as `panic(…)`'s is (ADR-276 D27): it fits every expected
type, `m[k] ?? fail("…")` is what the map holds, an arm `else => fail("…")`
is not one of the answers that have to agree, and a branch that ends in it
leaves, so what the branch took before it is not read after it.

### D5 — `never` is about coming back, not about failing or pausing.

`-> never throws` comes back by no path but may fail; what it throws is the
body's, as for every function (Part I 7.1). A `never` function may pause and
may be `sync`.

### D6 — A function type's `never` is part of the type.

A lambda handed to `fn(String) -> never` ends as D2 says. A function whose
result is `never` fits a place whose function type says `never`.

### D7 — `never` is in the ledger's type language.

The ledger writes a function's result as `never`, so a change from it is a
change of the function's contract and is shown to its callers as any other
(Part III, 13.5).

### D8 — `std`'s `process::exit` is `-> never throws`.

It throws `process::Exit` on every path (ADR-345), so it never comes back,
and its ledger entry says so: `let n = find() ?? process::exit(2)` is what
the option holds, as D4 says of a program's own `never` function. Added on
2026-12-12, after the first build.

*Changed by [ADR-exit-v1](adr-exit-v1.md) D2: it is `-> never` without
`throws`, and there is no `process::Exit`. Not built yet.*

### D9 — A `never` function fits a function type that asks for a result.

Never fits every type (D4), so a function declared `-> never` is handed
where `fn(String) -> i64` or `fn(String)` is asked for, as it is where
`fn(String) -> never` is (D6): `pick(3, stop)`. Its `throws` and pausing are
checked as for any function handed over. Added on 2026-12-12, after the
first build; it is the rule Part I 7.1 gives a jump, applied to a function's
result.

### D10 — A statement after one that leaves is refused.

`NK1133` refuses a statement after a `break` or a `continue` in the same
block; it refuses one after any other statement that leaves the block on
every path too: a `return`, a `throw`, a call that never comes back (D4), a
`while true` no `break` leaves, an `if` or a `match` every branch of which
leaves. It is never reached, which is the diagnostic ADR-276 §6 asks for in
place of silence. The `return` ADR-276 D6 leaves legal after a `while true`
stays legal. Added on 2026-12-12, after the first build.

### D11 — `main` hands back nothing, or is `-> never`; any other result is `NK1393` (owner, 2026-12-13).

```nika
fn main() -> never throws {
	let server = net::listen(8080)?
	while true {
		serve(server.accept()?)
	}
}
```

`main` may be declared `-> never`, with or without `throws`, and is then
checked as every `never` function is (D2, D3: `NK1391`, `NK1392`); a call of it
is a jump (D4). Any other declared result of `main` is refused (`NK1393`):
`main` ends the program, and its exit status is set by a fatal error or
`process::exit` (Part III A.2), not by a returned value. The wrapper the
runtime starts takes such a `main` as one that returns nothing.

**Why.** `never` means for `main` what it means for every function: Part I 5.5
calls a call of `main` an ordinary call, so an exception for it would be the
one place a function may not say it never comes back, and the checker could
not prove a server's promise. Before, every declared result of `main` passed
the checker and ended in rustc (an internal error). A returned exit status
(`-> i64`, as C's `int main`) would be a second way beside a fatal error and
`process::exit`, and is not taken. Rust allows `fn main() -> !`; Go, Swift and
Kotlin give `main` no result (from memory, not checked). Decided by the owner
on the decision paper of 2026-12-13 (option C of A-D).

## 5. Consequences

* A failing helper is called where a jump stands; a function that runs
  forever says so in its head.
* Three diagnostics carry the rules: `NK1390` (D1), `NK1391` (D2) and
  `NK1392` (D3), in Part III C.3.
* Below, `never` is a type of which no value exists, the same in every
  position: Rust accepts its `!` only as a function's result, not in the
  `Result` of one that can fail or in a function type's result. A call -
  of a function, a method or a function value - is followed by the
  conversion of that value into `!`, so it stands wherever a jump does.
* **What it costs:** a function's head carries one more word where it never
  comes back; a `return` in it, which ADR-276 D6 leaves legal after a
  `while true`, is not legal here.

## 6. What this does not decide

* **`never` in other positions** (D1): a type argument (`Result[T, never]`),
  a field, a parameter. Asked again when a program needs one.
