# ADR-net-serve-v1: `std` Lends the Socket and Runs Each Connection in Its Own Task, Below Every Protocol

**Status:** Accepted
**Date:** December 22, 2026
**History:** the records this one replaces are archived in [`docs/history/adr`](../../history/adr/README.md); read them only for how the decisions were reached
**Answers:** what `std::net` is, and how a server takes many connections at once
without a number someone guessed, a panic that ends it, or a word such as `async`
**Supersedes / Related:**
takes the decisions on accepting and serving connections from the records before;
[ADR-http-server-v1](adr-http-server-v1.md) (HTTP on top of this);
[ADR-303](adr-303.md) (the runtime, readiness for sockets);
[ADR-package-interface-v1](adr-package-interface-v1.md) D7 (who implements TLS);
[ADR-297](adr-297.md) (cleanup on the way out);
[ADR-327](adr-327.md) (shared state after a panic, memory budgets);
Part II 11-12, Part III A.2

## 1. Question

**Which part of a network server belongs to `std`, so that a small service, a
page of documentation or a protocol of its own does not run into a dead end, a
busy machine is not overrun, and one bad request does not take the server down?**

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Erlang/Elixir (Ranch, Cowboy) | an acceptor pool below every protocol; a crash ends its own process | `max_connections` is configured, 1024 by default | from memory, not checked |
| Go `net/http` | a goroutine per connection, no limit | the operating system says no; a panic ends the process unless `recover` is written | from memory, not checked |
| Rust (tokio, hyper, tonic) | the program's loop, `spawn` per connection | a runtime is picked before a socket is bound, `async` stands in every signature | from memory, not checked |
| Netflix concurrency-limits, Envoy | the limit is computed from measured latency by an exchangeable algorithm | an algorithm to choose and tune | from memory, not checked |

What transfers: Ranch's layering, the adaptive limit and its exchangeable
algorithm, and a crash that ends only its own unit of work.

## 3. Options, weighed

| Option | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** `net::serve` below every protocol, a strategy admits | a program with a load of its own writes a strategy | nobody writes a loop or a number | a compare and a count per connection | one place accepts, limits and stops | another strategy is a value |
| **B** many connections inside `http` only | every other protocol pays: it writes the loop, limits and timeouts again | the developer writes them | the same | two ways to serve | the loop has to move down later |
| **C** a maximum number of connections, configured | everybody picks a number | the developer guesses | the same | a number stands for a load | wrong at most moments of the day |
| **D** an adaptive limit computed on every request | - | nobody writes anything | measuring costs most when the machine has least to spare | - | the hot path has to be cleared again |

## 4. Decision

### D1 — The socket is `std`'s and the protocol is the package's.

A socket is an operating-system resource of the kind `fs` and `io` own, and a Nikaia package cannot make a
syscall. `std` lends the socket; the package speaks HTTP. (The text half of
HTTP/1.1 — where a head ends, what its lines say — is the package `http1`'s, reaching no
socket, by [ADR-rust-boundary-1](adr-rust-boundary-1.md)'s route; the protocol's meaning stays the
package's.)

### D2 — Four verbs and two types, and nothing else.

```nika
net::listen(address) -> Listener          // bind and listen
net::connect(address) -> Connection       // the other end, for a client
Listener.accept() -> Connection           // the next one, waiting
Listener.address() -> String              // what port 0 turned into
Connection.read() -> Bytes                // what the peer sent
Connection.write(bytes)                   // all of it
Connection.peer() -> String               // who
Connection.close()                        // now rather than at the drop
```

`read` returns `Bytes`, [ADR-tether-v1](adr-tether-v1.md) D19's one shared buffer, because
what comes back may be kept. `write` takes all of it; the loop a partial write
would need is inside. An empty read is the peer closing.

### D3 — What comes off a socket is `untrusted`, and it is the first such source in `std`.

`net::Connection::read` carries `provenance = "untrusted"` in the ledger;
[ADR-010](adr-010.md) D2's analysis reads it unchanged.

### D4 — `touches` gains `socket`, and it names no socket.

A connection is what a program touches, and telling two apart is the alias
analysis [ADR-281](adr-281.md) D30 refuses. Two reads never conflict; a write
orders against every socket touch.

### D5 — Everything that waits gives the thread up, and the program cannot tell.

`accept`, `read` and `write` are non-blocking underneath and await
[ADR-121](adr-121.md) D4's readiness (served by [ADR-303](adr-303.md)'s
registrations), so one thread serves many connections, and the same source runs
on one user thread or on many. Nothing in a `.nika` file that binds a socket
says `async`, `await`, `epoll`, `io_uring` or `poll` ([ADR-303](adr-303.md) D3).
A handler does I/O, so it is not `sync`. `bind` answers immediately and
`connect` **blocks**: stated, not hidden; a non-blocking `connect` would be a
second readiness shape for a case nothing has.

### D6 — Closing is the drop, and a `Cleanup` is not waited for.

`close` names the moment where a program wants one.

### D7 — TLS is an option of the listener: `tls: net::Tls`, read from PEM files; past the handshake a connection is a `net::Connection` like any other.

```nika
let tls = net::Tls::files("cert.pem", "key.pem")   // certificate, key; throws on a bad file
http::Server(Orders { … }).listen("0.0.0.0:8443"; tls: tls)
let listener = net::listen("0.0.0.0:8443"; tls: tls)
```

`net::listen`, `net::serve` and an HTTP server's `listen` take `tls:`; without it they
speak plain TCP, as before. The handshake runs in the connection's task
(D8), so a slow handshake holds up only itself and is
under the protocol's read deadlines (D13, and [ADR-http-server-v1](adr-http-server-v1.md) D5); a failed one closes the
connection and is not a status. `read` and `write` carry plaintext, so `http`
and every other protocol above `net` are unchanged. The cryptography is not
`std`'s: `tls:` takes a value of the interface package `tls`, and the program
chooses which package implements it (`tls-aws-lc` recommended), by
[ADR-package-interface-v1](adr-package-interface-v1.md) D7.
A client connects with `net::connect(at; tls: net::Tls::trusting("cert.pem"))`,
which trusts that certificate besides the system's roots, so a test can talk to
its own server. `net::Tls::system()` is a client's trust in the system's roots
and nothing else, which is what a public host is reached with
(`net::connect("example.org:443"; tls: net::Tls::system())`); it throws where
the system's root store gives no certificate. Certificate reloading, ALPN and client certificates are not
decided here.

### D8 — `std::net::serve` accepts connections and runs each in a task of its own; every protocol stands on it.

```nika
net::serve("0.0.0.0:7000") fn(conn) { echo(conn) }
```

It is the one place that accepts, limits and stops; `http` is one of its users,
and WebSocket, gRPC or a program's own protocol are others.

### D9 — There is no number of connections to configure; a strategy decides admission, beside the hot path.

`serve` takes an `admission:` strategy, a value implementing `net::Admission`:

```nika
pub trait Admission {
    fn decide(ref mut self, load: net::Load) -> net::Decision sync
}
```

`decide` runs on the runtime's side, on a beat it chooses itself: `Load` carries
what the runtime counts anyway - connections open, accepted and finished, the
tasks waiting to run, the descriptors in use and allowed - and `Decision` the
limit until the next decision and when that is. Per connection the hot path
compares and counts, nothing else. `std` provides the default, which adapts the
limit to the load; a package may provide another, a fixed number read from a
file among them. `Load` grows and never shrinks.

### D10 — What no strategy can change, the runtime enforces.

Not more descriptors than the system allows; at the ceiling or over the limit
the server stops accepting and the system's queue holds the next connection - it
never accepts to fail, and a ceiling never ends the server. A strategy is `sync`.

### D11 — `Listener.serve` is `serve` on a bound listener, with `connections:`; an HTTP server stands on it.

```nika
let listener = net::listen(at)
println(f"http: listening on {listener.address()}")
listener.serve(fn(conn) { answer(conn, handler) }; connections: connections)
```

`net::serve(at, handler)` is `net::listen(at).serve(handler)`. A program that
must know the bound address before it serves - port `0` in a test, the line a
server prints - binds first and serves the listener. `connections:` counts
accepted connections: after that many, `serve` accepts no more and returns once
they have finished; `0`, the default, serves until the program ends. `http`
keeps no accept loop of its own.

### D12 — A panic in a task ends that task, not the program.

The task's cleanups run ([ADR-297](adr-297.md)), the panic hook runs first as on
every panic, and the program goes on. A panic in `main` ends the program. Where
the machine cannot unwind - `wasm32-unknown` traps - the module ends, as before.
For `serve`, the connection is closed; `http` answers `500` where the response
has not begun.

What a panic leaves in shared state is [ADR-327](adr-327.md)'s.

### D13 — A request's timers run only while a request comes in; a quiet connection is its protocol's.

`net::serve` gives every protocol a deadline per read and sets no idle limit of
its own: whether a silent connection is waiting or dead only the protocol
knows. A connection handed to another protocol - a WebSocket after its upgrade -
is no longer HTTP's, and its owner decides how it knows the peer is alive,
typically by a heartbeat.

## 5. Consequences

* A small service and a protocol of its own get the same accepting, limits and
  isolation.
* A busy machine is not overrun by a number someone guessed, and the guess can
  still be made, by a strategy a program chooses.
* **What it costs:** an adaptive default to tune and measure, which can
  oscillate; `Load` and `Decision` are a public interface; a strategy may run on
  another thread than the handlers and must be able to cross.

## 6. What this does not decide

* **UDP**, **a reusable read buffer** (a second function beside `read` the day a
  measurement asks), and **`net` on a target without an operating system** (it
  does not exist there, Part III 17.2).
* **Supervision** of the accepting task and of long-lived tasks: Part II 12.8,
  [#95](https://github.com/Nikaia-Foundation/Nikaia/issues/95).
* **Graceful shutdown.**
