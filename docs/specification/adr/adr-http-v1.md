# ADR-http-v1: HTTP Is Derived From a Service by Convention, and Only the Exception Is Written as a Route

**Status:** Accepted
**Date:** December 22, 2026
**History:** the records this one replaces are archived in [`docs/history/adr`](../../history/adr/README.md); read them only for how the decisions were reached
**Answers:** what a program writes to answer over HTTP, what follows from the
names and types of its functions, and what a handler is given and gives back
([#4631](https://github.com/Nikaia-Foundation/Nikaia/issues/4631))
**Supersedes / Related:**
takes the decisions on routes, extractors, bare results and views of a request from the records before;
[ADR-service-v1](adr-service-v1.md): what a service is, who may call it.
[ADR-function-reflection-v1](adr-function-reflection-v1.md): a function's parameters, read while the program is built.
[ADR-http-server-v1](adr-http-server-v1.md), [ADR-http-body-v1](adr-http-body-v1.md),
[ADR-http-layers-v1](adr-http-layers-v1.md): the server's limits, a response's body, layers.
[ADR-329](adr-329.md): compiled forms.
[ADR-333](adr-333.md): value parameters.
[ADR-338](adr-338.md) D2, [ADR-344](adr-344.md) D1: official packages.

## 1. Question

A shop has a service with orders ([ADR-service-v1](adr-service-v1.md)). A web
page asks for order 7, a script posts a new one, a load balancer asks whether
the program is alive. Which of the URLs, methods, status codes and conversions
does the author write?

Written by hand, each function has a route that repeats its name, its
parameters and their types. The route and the function drift apart, and the
part that is really a choice is lost among the lines that are not.

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Rails, Laravel (`resources :orders`) | a line per resource gives seven routes with fixed names | the controller's methods have no types; a route can name one that is missing | from memory, not checked |
| FastAPI, Axum | a route per function; path, query and body come from the parameters' types | every function has its route line | from memory, not checked |
| Encore (Go, TypeScript) | a function marked as an API is an endpoint; its path follows from its name unless written | the mark, on every function | from memory, not checked |
| tRPC | functions are offered under their names, `query` or `mutation` written by hand | only its own clients understand it | from memory, not checked |

What transfers: names that everybody already uses for the same five actions,
and types that decide where a value is read from.

## 3. Options, weighed

**Option A: a route per function**, in a tree that is built while compiling.

```nika
comptime ROUTES = http::Routes()
    .get("/orders/{id}") fn(id: i64, orders: State[Orders]) -> Order throws { orders.value.get(id) }
    .post("/orders") fn(data: Body[NewOrder], orders: State[Orders]) -> Order throws { orders.value.create(data.value) }
```

**Option B: an attribute per function**, `@http::Get("/orders/{id}")`.

**Option C: convention, and a route for the exception.**

```nika
http::Server(Orders { db }; caller: User)
    .get("/health") fn { "ok" }
    .listen(":8080")
```

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| A tree | no: a route per function | no | yes | a second description | a function has no route, and nobody is told |
| B attributes | no: a mark per function | no | yes | the service names a protocol | the same |
| **C convention** | yes | yes | yes: worked out while building | one description | a URL is not the one wished for; one line changes it |

A and B are rejected for their cost on every function; A remains as the form of
the exception (D8).

## 4. Decision

### D1 — `http` is an official package, and it reaches the network through `std::net`.

Nothing in it needs the compiler, so it is a package
([ADR-338](adr-338.md) D2) in `packages/http` ([ADR-344](adr-344.md) D1). The
socket is `std`'s ([ADR-net-serve-v1](adr-net-serve-v1.md) D1).

*A module of `std`* is rejected: taking a module out of `std` later breaks every
program that uses it.

### D2 — A server is given a service, and what it offers follows from it.

```nika
http::Server(Orders { db }; caller: User).listen(":8080")
```

| Argument | What it says | Without it |
| :--- | :--- | :--- |
| the service | whose functions are offered ([ADR-service-v1](adr-service-v1.md) D2) | `http::Server()` answers only its own routes (D8) |
| `caller:` | the type of who is asking ([ADR-service-v1](adr-service-v1.md) D5) | the service is open |
| `state:` | values for `State[T]` (D14) | none |
| `formats:` | the formats of bodies and results (D11) | `[json::Format]` |
| `protocols:` | the protocols derived from the service, `[http::Rest, graphql::Api]` | `[http::Rest]` |

`http::Rest` is what D3 to D7 describe.

### D3 — The URL follows from the names.

The struct's name in lower case, words joined by `-`, is the first segment:
`Orders` is `/orders`, `OrderItems` is `/order-items`.

| Function | Request | Success |
| :--- | :--- | :--- |
| `list(…)` | `GET /orders` | 200 |
| `get(id)` | `GET /orders/{id}` | 200 |
| `create(…)` | `POST /orders` | 201 |
| `update(id, …)` | `PATCH /orders/{id}` | 200 |
| `delete(id)` | `DELETE /orders/{id}` | 200 |
| another, with `id`: `cancel(id)` | `/orders/{id}/cancel` | 200 |
| another, without `id`: `open_orders()` | `/orders/open-orders` | 200 |

A function without a result answers 204. A literal segment wins over `{id}`
(D9), so `/orders/open-orders` is not an order's `id`.

`update` is `PATCH` and not `PUT`: `PUT` promises that sending it twice does
the same as once, and nobody has shown that.

*The verb in every URL* (`POST /orders/get`) is rejected: caches, browsers and
other programs know the five common forms.

### D4 — The method follows from what the function does: reading is GET, changing is POST.

This holds for every function without a method of its own in D3. Whether it
reads or changes is [ADR-service-v1](adr-service-v1.md) D3. `HEAD` is answered
for every GET.

A `get` or `list` that changes something is refused while the program is built,
and the message offers both marks of [ADR-service-v1](adr-service-v1.md) D4.
Another function that begins to change turns from GET to POST, and the
interface file shows it ([ADR-service-v1](adr-service-v1.md) D10).

### D5 — Where a parameter is read from follows from its place and its type.

| Parameter | Read from |
| :--- | :--- |
| `id` | the path |
| of the caller's type | the server ([ADR-service-v1](adr-service-v1.md) D5) |
| any other, GET and DELETE | the query, under its name |
| a single struct, POST and PATCH | the body is this struct |
| any others, POST and PATCH | members of the body's object, under their names |

A default makes a parameter optional. A GET with a parameter a query cannot
express, such as a nested struct, is refused while the program is built; the
message shows the route that takes it in a body:
`.post("/orders/search", Orders::search)`.

### D6 — An error answers with the status of its kind, as `application/problem+json`.

| What happened | Status |
| :--- | :--- |
| a parameter or a body that does not convert | 400 |
| no valid caller | 401 |
| the caller lacks a right | 403 |
| not found ([ADR-service-v1](adr-service-v1.md) D11) | 404 |
| a body's format the server does not name | 415 |
| refused by the service | 422 |
| failure | 500, without a text; the error is logged |

The body is RFC 9457's: `title` is the name of the variant, `detail` its
message.

### D7 — How the caller is found is written once, as an extractor of the caller's type.

```nika
impl http::Extract for User {
    fn extract(token: Header[http::AUTHORIZATION]?) -> User throws {
        return sessions::user(token?.value) ?? throw http::Reject(401)
    }
}
```

For a function open to everybody ([ADR-service-v1](adr-service-v1.md) D6) whose
parameter is `User?`, a `Reject` with 401 gives `null`. Every other error stays
one.

### D8 — The exception is a route at the server; it takes a function of the service or a handler of its own.

```nika
http::Server(Orders { db }; caller: User)
    .delete("/orders/{id}", Orders::cancel)
    .get("/health") fn { "ok" }
    .get("/invoices/{id}.pdf") fn(id: i64, user: User) -> Bytes throws { … }
    .listen(":8080")
```

* A function of the service named in a route is reached there **instead of** by
  D3. Its caller, its rights and its error kinds stay what the service says.
* A handler of one's own belongs to no service. It is open unless it declares an
  extractor that refuses (D10), and it may use values of the surrounding
  function as any lambda does.
* A route that meets one derived by D3 is refused while the program is built.

Each of these calls gives a server of a new type that carries the route, so that
D15 can check them all. **What it costs:** a route cannot be added inside an
`if`, since the two branches have different types.

*Checking conflicts when the server starts* is rejected: the mistake would be
found by the first deployment and not by the build.

### D9 — A route's path and query name their values; the handler's parameters of those names give their types.

```nika
.get("/orders/{id}?expand&page-size={page_size}") fn(id: i64, expand: bool = false, page_size: i64 = 20) -> Order { … }
.get("/reports/{year}.pdf")                       fn(year: i64) -> Bytes { … }
.get("/files/{path...}")                          fn(path: fs::Path) -> http::File { … }
.route([http::GET, http::HEAD], "/health")        fn { "ok" }
```

* `{name}` is a whole segment, or part of one (`{year}.pdf`).
* `{name...}` is the rest of the path: named, last, its value without the
  leading `/`; `/files/` matches with `""`, `/files` does not. The raw path is
  split at `/` before each segment is decoded; a `.` or `..` segment, or a
  `%2F`, in the rest answers `400`. Nothing is normalised: a trailing `/` stays,
  `a//b` keeps its empty segment.
* `?name` is a query value named as the parameter; `?wire={name}` one whose
  name on the wire differs.
* There are no optional segments.
* The parameter's type decides what arrives - `String`, `Vec[String]` for the
  rest's segments, `fs::Path`, `i64`, an `enum` for a choice of words - and a
  value that does not convert answers `400`. A default makes a value optional.
* A name in the string without a parameter, and a parameter of a plain type the
  string does not name, are refused while the program is built.
* A literal segment wins over a partial one, a partial one over `{name}`, and
  `{name}` over `{name...}`; two routes as specific as each other are refused
  while the program is built. A parameter's type plays no part.
* The path is a `comptime` parameter, `fn get[F: Fn](self, comptime path: String,
  handler: F)` ([ADR-333](adr-333.md) D3); a path that does not read is refused at
  the string in the call.
* The method is the call: `.get`, `.post`, `.put`, `.patch`, `.delete`, … and
  `.route(methods, path)` for several.

### D10 — Every other input is a type that extracts itself, from inputs it declares as a handler does.

```nika
impl http::Extract for Session {
    fn extract(cookie: Cookie["session"]) -> Session throws {
        return sessions::load(cookie.value) ?? throw http::Reject(401)
    }
}

.get("/me") fn(session: Session, key: Header["X-Api-Key"], agent: Header[http::USER_AGENT]?) -> Profile { … }
```

`Header[name]` and `Cookie[name]` take the name on the wire as a value
parameter ([ADR-333](adr-333.md)); `http` declares the standard names as
constants, `http::USER_AGENT`, `http::AUTHORIZATION`, and a name that is not a
header's form is refused while the program is built. `http::Extract`'s
`extract` takes its inputs as typed parameters, read by `http` as a handler's
are (D9). Only `http`'s own extractors - path, query, header, cookie, body -
read the raw request. A failed extraction answers its `Reject`'s status, and
the handler does not run.

### D11 — The body is `Body[T]`, in no format of its own; the server names the formats, and the request chooses.

```nika
http::Server(; formats: [json::Format, form::Format])
    .post("/users") fn(data: Body[CreateUser]) -> User { … data.value … }
```

`Content-Type` chooses the format a body is read in, `Accept` the one a result
is written in; a format not named answers `415`. `data.format` says which one
came. A format that cannot express `T` - a form and a nested struct - is
refused while the program is built.

### D12 — A written type is the type: a wrapper is read with `.value`.

`key.value`, `data.value`. A wrapper may carry more than the value - the name
it arrived under, the format.

### D13 — A handler reaches only what its signature declares.

`fn { "ok" }` declares nothing and takes nothing. An input the request brings
and no parameter declares is not reachable, and no lookup by text reaches a
typed handler. A handler that needs the raw request declares
`req: http::Request`. There is no response to fill in: one is returned (D17).
Whether the body reads a parameter is not checked.

*A hidden `current_request()`* is rejected: a handler can continue on another
thread, and a test could not set it. *A mutable response as a second argument*
is rejected: whether it was sent already becomes a question for every layer.

### D14 — Shared state is an extractor, `State[T]`, filled from what the server is given.

`http::Server(…; state: [db, cache])` hands the values over when the program
runs; a handler or an extractor that declares `State[Db]` receives `db`.
`state` holds one value per type. A `State[T]` no value of `T` is given for,
and two values of one type, are refused while the program is built. A service
needs none: what it shares is in its fields.

### D15 — Everything a server answers is checked, described and compiled while the program is built.

Two routes that meet (D9), a body's type against the formats, every `State[T]`
against `state:`, and the API description as a constant
([ADR-329](adr-329.md)). The matcher decides on the path's segments and is
built from the routes rather than searched while the program runs.

### D16 — An API description follows from the service, the routes, their parameters and every extractor's inputs.

The path, the query, each header and cookie, the body's formats, the result,
and what an extractor such as `AuthUser` asks for, are read while the program
is built ([ADR-329](adr-329.md)).

### D17 — A handler returns something that answers the request, and the library says which types do.

| returns | becomes |
| :--- | :--- |
| `String` | 200, `text/plain; charset=utf-8` |
| `html::Raw` | 200, `text/html; charset=utf-8` |
| `Bytes` | 200, `application/octet-stream` ([ADR-http-body-v1](adr-http-body-v1.md) D1) |
| any other type | 200, in the format D11 chooses |
| nothing | 204 |
| `Response` | itself |
| `T throws` | the value on success; an error by D6 |

`html::Raw` earning `text/html` is [ADR-017](adr-017.md) D2 read from the other
end; a `String` may not be sent as markup.

### D18 — A status, a header or a body of one's own is a `Response`, a value built where it is returned.

Named fields, no builder chain; headers are a field like the others.

### D19 — The request's strings are views, and the request owns the buffer.

`path()`, `header(name)` and `query(name)` are views into the bytes the
connection read ([ADR-tether-v1](adr-tether-v1.md)); one kept past the response is owned
first. The surface is small because each entry is a promise: `method()` an
`enum`, `path()`, `query(name)` and `header(name)` nullable rather than empty,
`header` case-insensitive, `body()` the bytes. No `params` map, cookies or
multipart.

## 5. Consequences

* The ordinary service is offered with one line. What stands in the program
  beside it is the exceptions.
* The five common names have a meaning. A `delete` that does something else needs
  a route or another name.
* **What it costs:** a function renamed in the program is a changed URL. The
  interface file shows it, and a route keeps the old one.
* **What it costs:** an API that has to follow a given description, someone
  else's OpenAPI file, is written with routes throughout.

## 6. What this does not decide

* The interface a protocol implements to stand in `protocols:`; it is decided
  with the second protocol.
* Streams of values, events sent by the server, WebSocket.
* Several services behind one server, and versions in a URL.
* Caching headers, `ETag` and conditional requests for derived functions.
* Multipart bodies.
