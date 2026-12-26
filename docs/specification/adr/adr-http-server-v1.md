# ADR-http-server-v1: The Server Belongs to the Application, and Its Limits Are Options With Safe Defaults

**Status:** Accepted
**Date:** December 22, 2026
**History:** the records this one replaces are archived in [`docs/history/adr`](../../history/adr/README.md); read them only for how the decisions were reached
**Answers:** who decides about a server's address and limits, which HTTP it
speaks, and how long a client may take
**Supersedes / Related:**
takes the decisions on the HTTP server and its limits from the records before;
[ADR-net-serve-v1](adr-net-serve-v1.md): accepting, admission, one task per connection, TLS.
[ADR-http-v1](adr-http-v1.md): what the server answers.
[ADR-108](adr-108.md): ways around a check are listed by `--trust`.
[ADR-rust-boundary-1](adr-rust-boundary-1.md) D17: the text half of HTTP/1.1 in Nikaia.

## 1. Question

A program starts a server. A client connects and sends nothing, or a gigabyte,
or one byte a second. Who says what happens, and where is it written?

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Python, `python -m http.server` | a file server as a command, on every interface | unsafe by default, and no application | from memory, not checked |
| Go, `net/http` | timeouts are fields of `Server`; zero means none | a program that sets nothing can be held open for ever | from memory, not checked |
| nginx | every limit in the operator's file, with defaults | the operator must know the application | from memory, not checked |
| Kestrel (.NET) | limits as options; a minimum rate for bodies instead of a total time | more options to know | from memory, not checked |

What transfers: options with defaults that hold, and a rate rather than a total
time for bodies.

## 3. Options, weighed

**Option A: a command**, `nikaia serve [dir]`, whose settings are the operator's.

**Option B: options at the call**, each with a default that is a server and not
an open door.

```nika
http::Server(Orders { db }; caller: User)
    .listen(":8080"; body_cap: 10_000_000)
```

**Option C: no limit unless one is written**, as in Go.

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| A command | no: an application is the common case | yes | yes | a second product | nothing |
| **B options with defaults** | yes | yes | yes | as every option | a default is too tight and one option changes it |
| C none | no: every safe program writes them | no | yes | yes | a server is held open by one client |

## 4. Decision

### D1 — There is one server, and it is the application's.

What answers, on which address, within which limits is the program's; no tool
overrides it. There is no `nikaia serve`: a standard file server would be a
second product whose every setting is the operator's, and nothing waits for it.

### D2 — The limits and the address are the program's, as options of `listen`.

| Option | Limits | Default |
| :--- | :--- | :--- |
| `head_cap` | the bytes of a request's head | 16 KiB |
| `body_cap` | the bytes of a body | 1 MiB |
| `head_timeout` | the time a head may take (D5) | 10 s |
| `body_bytes_per_second` | how slow a body may come (D6) | 500 |
| `idle_timeout` | the wait for the next request (D7) | 75 s |
| `connections` | nothing: a test's tool (D4) | 0, for ever |

`.listen(at; …)` on a server and the smallest form, `http::listen(at) fn(request) { … }`,
take the same options. The address has no default. How many connections are
open is not a number here but a strategy
([ADR-net-serve-v1](adr-net-serve-v1.md) D9). Listening beyond localhost is
listed by `nikaia --trust` ([ADR-108](adr-108.md)).

### D3 — The server speaks HTTP/1.1, and its parser is a grammar written in Nikaia.

Where a head ends and what its lines say is read by the package `http1`; what
they mean is `http`'s ([ADR-rust-boundary-1](adr-rust-boundary-1.md) D17).

### D4 — `connections:` is a number of connections after which the server returns.

A test's tool, not a limit.

### D5 — The head of a request must arrive within `head_timeout`, ten seconds by default.

`http::listen(at; head_timeout: time::Duration = 10.seconds())`. The clock runs
from the accept for a connection's first request and from the first byte for
every later one, and covers the whole head: a client that sends a byte now and
then is held to it as one that sends nothing. Past it the server answers `408`
and closes the connection. A fixed default fits here, where the number of
connections did not: it says how long a client may take, which is the
protocol's, not the machine's load.

### D6 — A body must keep `body_bytes_per_second`, 500 by default, on average since it began.

`http::listen(at; body_bytes_per_second: i64 = 500)`. The rate is the bytes so
far over the time since the body's first byte, checked after a start-up period
of `std`'s, so a burst or a stall of the network is not a refusal, a slow upload
that keeps coming is never cut off, and a body sent a byte at a time is. Past
it the server answers `408` and closes. The unit is in the name because no type
carries it.

### D7 — HTTP/1.1 connections are kept alive, `idle_timeout` 75 seconds between requests, and closed early only after a response.

`http::listen(at; idle_timeout: time::Duration = 75.seconds())`. A connection
waits for its next request this long, and then closes. The default lies above
the 60 seconds of common load balancers, because a service that closes a quiet
connection before the balancer in front of it does loses the request the
balancer sends into it at that moment. Under load the admission strategy ([ADR-net-serve-v1](adr-net-serve-v1.md) D9)
may end connections early, and only in order: the next response on such a
connection says `Connection: close`; a quiet connection is never closed into
its silence before `idle_timeout`.

### D8 — What a handler touches neither refuses its route nor is listed.

A refusal would mostly refuse correct programs: almost every route reaches a
file, a socket or a database. A report in which nearly every row appears tells
a reviewer nothing; [ADR-108](adr-108.md) D4's listing works because it holds
only ways around a check. What a function touches is used where it decides
something, reading or changing ([ADR-service-v1](adr-service-v1.md) D3).

## 5. Consequences

* A program that names no limit has one for everything a client can send or
  leave out.
* A slow upload that keeps coming is never cut off.
* **What it costs:** a program with large uploads must raise `body_cap`, and
  learns it from a `413`.
* **What it costs:** the convenience of a one-word file server is given up.

## 6. What this does not decide

* A limit on requests per connection, and pipelining.
* HTTP/2 and its keep-alive.
* Whether another command ever serves a directory.
* A later listing of what routes touch, with a filter.
* Ending a server while requests are running.
