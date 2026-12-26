# ADR-service-v1: A Service Is Ordinary Nikaia, and Every Protocol Is Derived From It

**Status:** Accepted
**Date:** December 22, 2026
**Answers:** how a program offers its functions to other programs, over HTTP,
GraphQL and Protobuf, without writing the offer down a second time
([#4631](https://github.com/Nikaia-Foundation/Nikaia/issues/4631))
**Supersedes / Related:**
[ADR-http-v1](adr-http-v1.md): how HTTP is derived from a service.
[ADR-331](adr-331.md): attributes.
[ADR-function-reflection-v1](adr-function-reflection-v1.md): a service's functions, read while the program is built.
[ADR-292](adr-292.md) D3 and [ADR-touch-kinds-v2](adr-touch-kinds-v2.md): what a function reaches.
[ADR-type-kinds-v1](adr-type-kinds-v1.md): a type as an argument.

## 1. Question

A shop has orders. They can be looked up, listed, placed and cancelled. A web
page asks over HTTP, an app over GraphQL, another service over Protobuf. What
does the author write, and what is worked out?

Written per protocol, one function is described up to four times: in Nikaia, as
a route, as a GraphQL field and as a numbered Protobuf method. The descriptions
drift apart, and a right that is checked in one of them is missing in another.

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Feathers (JavaScript) | a service has fixed methods (`find`, `get`, `create`, `patch`, `remove`); REST and sockets follow from them | whatever does not fit the fixed methods needs a second form | Feathers documentation |
| Ash (Elixir) | a resource declares its actions, each `read`, `create`, `update` or `destroy`; JSON:API and GraphQL are extensions; policies belong to the action | the kind of each action is written by hand, and so is a mapping per protocol | Ash documentation |
| API Platform (PHP) | a class gives REST and GraphQL; security is an expression on each operation | security set on the REST operations did not cover the GraphQL ones; published as security advisories | API Platform documentation and advisories |
| Goa (Go), Smithy, TypeSpec | a description language of its own; code and protocols are generated | every signature exists twice, and a build step lies between them | their documentation |
| Encore, Dropshot, ServiceStack | an attribute on every function that is offered | a line per function that mostly repeats its name | their documentation |
| Connect, gRPC | a `.proto` file first; a method may be marked free of side effects, and is then a GET | numbers and marks are kept by hand | Connect documentation |

What transfers: rights belong to the service and not to a protocol (API
Platform's advisories are the price of the other way), and names carry most of
the mapping (Feathers). What does not: the hand-written kind of an action. The
Nikaia compiler already knows what a function reaches.

## 3. Options, weighed

### Option A — Routes, one per function

```nika
app.get("/orders/{id}", fn(id: i64) -> Order { orders.get(id) })
app.post("/orders", fn(body: http::Json[NewOrder]) -> Order { orders.create(body.value) })
```

Describes HTTP only. GraphQL and Protobuf each need their own list.

### Option B — An attribute on every offered function

```nika
@http::Get("/orders/{id}") @graphql::Query("order") @protobuf::Method(1)
pub fn get(self, id: i64) -> Order throws { … }
```

Everything stands in one place, and every function carries three lines that
repeat its name.

### Option C — The functions as they are; a mark only where the convention does not fit

```nika
pub struct Orders { db: shop::Db }

impl Orders {
    pub fn get(self, id: i64) -> Order throws { … }
    pub fn create(self, customer: i64, items: Vec[Item]) -> Order throws { … }

    @service::Internal
    pub fn rebuild_index(self) throws { … }
}
```

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| A routes | no: every function pays | no | yes | a second description | a protocol is forgotten |
| B attributes everywhere | no: every function pays | no | yes | names written twice | a number is given twice |
| **C convention** | yes | yes | yes: worked out while building | one description | a function is offered that was not meant to be; the interface file (D10) shows it |

A and B are rejected for their cost on every function. C's weakness is that an
offer can grow without a line that says so, and D10 is the answer to it.

## 4. Decision

### D1 — A service is a struct with functions, and it knows no protocol.

A service is an ordinary struct. Nothing marks it as a service; it becomes one
by being handed to a server. A protocol is a package that reads the service
while the program is built (D9) and derives its own form from it. HTTP is
the official package `http` ([ADR-http-v1](adr-http-v1.md)); GraphQL and Protobuf
are packages too.

The names that belong to no protocol (`Internal`, `Public`, `Allow`,
`Incidental`, `Read`, `Caller`) are in `std`'s module `service`: the compiler
reads them (D3, D4), and no protocol owns them.

### D2 — What is `pub` on a service can be called from outside; `@service::Internal` takes a function out.

The functions offered are those declared `pub` with `self` in the `impl` blocks
of the struct itself. Functions of a trait the struct implements are not
offered: a trait serves the program.

A struct that is not handed to a server offers nothing, whatever is `pub` on it.

*A mark on every offered function* is rejected: it is Option B.

### D3 — Whether a function reads or changes is worked out by the compiler, and nobody writes it.

A function **changes** when its touch set holds a write to a file, a socket, a
lock, a database, a channel, a handle or a process. A write to `stdout` or
`stderr` does not count: a log line changes nothing a caller could ask for. A
function whose touch set is unknown counts as changing.

On its own the answer refuses no function. A protocol uses it for its own
distinction: GET and POST, query and mutation.

*Writing `reads` or `changes` on the function* is rejected: the compiler knows
it, and a written answer can be wrong.

### D4 — A reading function may write on the side: the helper is marked `@service::Incidental`, or the function itself `@service::Read`.

An access log, a counter for a usage limit: a function that looks up an order may
write them and remains a lookup. There are two ways to say so.

```nika
@service::Incidental                       // whoever calls this is not changed by it
fn count_access(self, user: i64) throws { … }

@service::Read                             // this function reads, whatever it calls
pub fn get(self, id: i64) -> Order throws { … }
```

`Incidental` stands on a function or a method; what it reaches does not count
in D3 for its callers. `Read` stands on a function of a service and settles D3
for that function. Neither changes the touch set: the check for races
([ADR-async-v7](adr-async-v7.md) D46) still sees every write.

When a function whose name promises a lookup is found to change something, the
build refuses it, names the write and the call that reaches it, and offers both marks.

*Refusing the write* is rejected: access logs and limits are legitimate. *Only
one of the two marks* is rejected: the helper's mark serves many callers, the
function's own mark serves code whose helpers belong to someone else.

### D5 — The server names the caller's type once, and then every function needs a valid caller.

```nika
http::Server(Orders { db }; caller: User).listen(":8080")
```

`caller` takes a type ([ADR-type-kinds-v1](adr-type-kinds-v1.md)). How a `User`
is found in a request is the protocol's matter; when none is found, the
function does not run. Without `caller:` the whole service is open.

A function that wants to know who is calling takes a parameter of that type. It
is recognised by its type, is filled by the server, and does not appear in the
interface: a request cannot supply it.

```nika
pub fn list(self, caller: User) -> Vec[Order] throws { … }
```

*A guard per function or per group of routes* is rejected: a forgotten guard is
an open door, a forgotten `@service::Public` is a closed one.

### D6 — `@service::Public` opens one function to everybody.

Such a function runs without a caller. If it takes one, the parameter is
optional, `caller: User?`, and is `null` when nobody is logged in. A `Public`
function with a required caller is refused.

### D7 — A right to an action is a mark on the function, `@service::Allow(right)`, checked before it runs, in every protocol.

```nika
enum Right { CancelOrder, SeeReports }

impl service::Caller for User {
    type Right = Right
    fn may(self, right: Right) -> bool { self.rights.contains(right) }
}

@service::Allow(Right::CancelOrder)
pub fn cancel(self, id: i64) -> Order throws { … }
```

The rights are the program's own type, usually an enum; `service::Caller` has
it as an associated type, and the program says in `may` who has which. The
argument of `Allow` is checked against that type where the server is built. A
service with an `Allow` on a server without `caller:` is refused, and so is
`Allow` together with `Public`. The mark may stand several times; then every
right is needed.

### D8 — A right to one object is ordinary code in the function.

```nika
pub fn get(self, id: i64, caller: User) -> Order throws {
    let order = self.db.order(id)
    if order.owner != caller.id { throw ShopError::NotFound(id) }
    return order
}
```

Whether an order belongs to the caller is known only once it is loaded.

*A rule language in attributes* is rejected: it would be a second language for
what an `if` says. What this costs is in section 5.

### D9 — A protocol package reads the service through `S::functions`, and only `std` checks who may call.

A package gets the functions, their parameters and the call from
[ADR-function-reflection-v1](adr-function-reflection-v1.md). It calls through
`service::call(f, service, caller) fn(p) { … }`, which checks D5 to D7 first, so
no protocol can forget it. `service::offered(f)` says whether D2 offers `f`.

A function with `mut self` is refused on a service unless it is `Internal`:
requests run beside each other, so what they share is held in a lock or a
database. A function with type parameters is refused in the same way, since no
protocol can say which type is meant.

### D10 — The interface is written to a file that is committed, and a change to it is seen in review.

The build writes `interface/<service>.toml` for each service handed to a server:
per function its name, whether it reads or changes, who may call it, its
parameters and its result, and a number for each function, parameter and field.
The numbers are Protobuf's. A new entry takes the next free number; the number
of a removed one stays recorded and is not given again.

The build keeps the file up to date the way it keeps `nikaia.lock`. With
`--locked` a difference is an error, so that a function that became reachable,
or turned from reading into changing, does not pass unnoticed.

*Numbers written on the fields* is rejected: they are bookkeeping, and a
machine keeps them without mistakes. *Numbers computed from the names* is
rejected: a rename would change the wire format without a word.

### D11 — An error is one of three kinds, and a protocol maps the kinds.

| Error | Kind | What the caller learns |
| :--- | :--- | :--- |
| a variant named `NotFound` of an error type the service's package declares | not found | its message |
| any other variant of such a type | refused by the service | its message |
| everything else: a lost database, a full disk | failure | only that something failed; the error goes to the log |

An error declared next to the service is written for its callers. Any other
could carry a path, a query or a secret.

## 5. Consequences

* The ordinary service has no line that names a protocol, a number, or whether
  a function reads. A second protocol is one more word at the server.
* A protocol cannot forget a right: rights are checked in `service::call` (D9)
  and not by the protocol package.
* The driver of a database has to say which statements read
  ([ADR-database-v2](adr-database-v2.md)); without that every function with a
  database counts as changing.
* **What it costs:** a forgotten check of D8 is not noticed. A function that
  takes an `id` and no `caller` looks the same whether the object is public or
  the check is missing.
* **What it costs:** a rename of a function changes the interface. D10 shows it;
  a protocol's own mark can keep the old name.

## 6. What this does not decide

* Caching the answer of a function that is shown to read and to write nothing
  on the side. D3 and D4 keep the two apart, so that it can be added.
* GraphQL's and Protobuf's own conventions; they come with their packages.
* Several services behind one server, and versions of one interface.
* Streams of values as a parameter or a result.
