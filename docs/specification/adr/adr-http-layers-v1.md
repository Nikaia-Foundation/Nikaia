# ADR-http-layers-v1: A Layer Has Fixed Phases Before, After and Beside the Answer, and Never Runs the Handler

**Status:** Accepted
**Date:** December 22, 2026
**History:** the records this one replaces are archived in [`docs/history/adr`](../../history/adr/README.md); read them only for how the decisions were reached
**Answers:** how logging, compression, rate limits, CORS, request ids and
timeouts wrap what a server answers, without controlling the handler
**Supersedes / Related:**
takes every decision of the record before with its number; a layer stands on the server, not on a tree of routes;
[ADR-http-v1](adr-http-v1.md): the server, its routes, extractors.
[ADR-net-serve-v1](adr-net-serve-v1.md) D12: a panic ends its task.
[ADR-327](adr-327.md): memory budgets.
[ADR-328](adr-328.md) D8: a scope cancels its tasks.
[ADR-297](adr-297.md): cleanup on the way out.

## 1. Question

**How does work that many requests share, and that hands the handler no value,
wrap them - and what may such work do to the handler and to the response?**

An extractor (`AuthUser`) runs only where a handler names it and never sees the
response. Logging needs the status and the time taken, compression the body,
a rate limit must refuse before the handler, CORS writes headers on every
answer, a timeout must act while the handler runs.

## 2. How others do it

| | Shape |
| :--- | :--- |
| Express, ASP.NET | a function with `next`: before it, after it, or never |
| Go | `func(next http.Handler) http.Handler` |
| axum / tower | `Layer` and `Service` around the handler |
| Spring | `preHandle`, `postHandle`, `afterCompletion` |
| Phoenix | `plug`s, `conn → conn`, in a pipeline |

From memory, not checked against a version. What transfers: Spring's separate
phases, and an `afterCompletion` that runs once the answer is sent.

## 3. Options, weighed

| Option | Why it lost |
| :--- | :--- |
| A wrapper with `next` (Express, tower) | `next` may run the handler twice, never, or in a loop; what follows it delays every answer; a panic after it turns a done side effect into a `500` a client retries; the wrapper's locals live while the handler waits |
| A wrapper limited to calling `next` once | still opaque to the compiler: no parallel `before`, no header conflicts, no work moved past the send |
| A timeout written as a wrapper | the runtime cancels a task already ([ADR-328](adr-328.md) D8); a declared timeout cannot forget to |
| Independent `before`s always concurrent | a rate limit counts a request an authentication refuses at the same moment; the written order is often the intent |
| Every failure of an `after` a `500` | compression that fails can send the body as it was |

## 4. Decision

### D1 — The handler runs at most once, never again, and only the runtime starts or cancels it.

No layer calls, skips or repeats it. It does not run when a `before` refuses,
and a timeout cancels it as a scope cancels a task ([ADR-328](adr-328.md) D8),
its cleanups running ([ADR-297](adr-297.md)).

### D2 — A layer is a value given to the server; its kind implements `http::Layer` with any of three phases.

```nika
http::Server(Orders { db }; caller: User)
    .layer(http::AccessLog())
    .layer(http::Compress())
    .layer(http::RateLimit(100.per_second(); key: ApiKey))
    .layer(http::Cors(origins: ["https://app.example"]))
    .layer(http::Timeout(2.seconds()))
    .listen(":8080")
```

| Phase | May | Runs |
| :--- | :--- | :--- |
| `before(…typed inputs…) -> R throws` | refuse, or answer itself; hand `R` to its `after` | before the handler |
| `after(r: R, response) -> Response` | change the response | after the handler |
| `observe(exchange: http::Exchange)` | read | after the response is sent |

A layer's inputs are typed parameters, read as a handler's are, `State[T]`
among them ([ADR-http-v1](adr-http-v1.md) D10, D14).
What `before` hands to `after` is its `R`, nothing else.

### D3 — `before`s run in written order; concurrently only where nothing can tell.

Two `before`s run at once only where neither depends on the other's result by
its declared inputs, and either both touch nothing (`sync`, no effect) or the
layer declares that its effect stands when another refuses. A refusal ends the
`before`s that have not begun.

### D4 — `after`s run one by one, innermost first; a layer declares how it fails.

A failing `after` that fails open lets the response pass as it was - a
compression; one that fails closed turns it into a `500` - a signature. Once a
response has begun to stream, an `after` is a transformation of the stream,
and a failure after the first byte is reported and ends the connection; what
was sent stays sent. A handler that fails or is cancelled has its error
response pass through the `after`s, so CORS headers reach a refusal too.

### D5 — `observe` is off the response's path and cannot change it.

It runs after the send; its failure is reported and changes nothing. What
waits to be observed is bounded by a budget ([ADR-327](adr-327.md)); past it an
observation is dropped and counted, never waited for. It sees the method, the
path, the status, the time and the sizes - not the bodies.

### D6 — The layers that act on the runtime are the `http` package's.

A timeout, a body's size limit and a panic answered with `500` act on the
runtime itself, and only `http` declares them.

### D7 — A server's layers wrap everything it answers; the one written first is outermost.

Functions of the service, routes of one's own and refusals alike. What is
written above is therefore seen by what is written below it only through the
request, and sees every answer that comes from below.

### D8 — Layers are checked and described while the program is built.

Two `after`s that write the same header, and a layer whose inputs a route under
it cannot give, are refused; each `.layer` gives a server of a new type
([ADR-http-v1](adr-http-v1.md) D8), so the build knows them all. A layer's typed inputs appear in the API
description always; the statuses it may answer with appear where the layer
declares them.

## 5. Consequences

* Work around routes cannot run a handler twice, and a failure in what only
  watches cannot change an answer.
* Shared `before`s with I/O wait together where that is safe; logging and
  metrics leave the response's path.
* **What it costs:** no logic of one's own while the handler runs - a partial
  answer from a cache after two seconds is not expressible; no retry inside
  the server; three phases to learn instead of one wrapper.

## 6. What this does not decide

* **The layers `http` offers** beyond those named, and their options.
* **A layer on only some of the routes.**
* **How a layer declares its failure mode and its statuses** in syntax.
