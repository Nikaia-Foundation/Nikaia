# ADR-http-body-v1: A Response May Be a File the Program Never Read, and `std` Chooses How It Travels

**Status:** Accepted
**Date:** December 22, 2026
**History:** the records this one replaces are archived in [`docs/history/adr`](../../history/adr/README.md); read them only for how the decisions were reached
**Answers:** what a response's body may be besides text, how a file reaches the
client, and what is kept between requests
**Supersedes / Related:**
takes the decisions on a response's body from the record before;
[ADR-http-v1](adr-http-v1.md) D17: what answers a request.
[ADR-108](adr-108.md): a path from outside is held to a root.
[ADR-303](adr-303.md) D3, D5: the I/O thread, the runtime file.
[ADR-312](adr-312.md) D1: a handler is called many times.

## 1. Question

A program answers with a page of 4 KiB that never changes, and with a video of
2 GB. Does it read them into memory, and who decides how the bytes get from the
disk to the network?

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Apache httpd | `EnableSendfile` is off by default (it was on in 2.2); `EnableMMAP` warns of a bus error when a mapped file is truncated | it moved toward off for correctness, not speed | `docs/history/zero-copy-send.md` §5 |
| nginx | `sendfile` off by default, `sendfile_max_chunk` for fairness, a thread pool against a cold page cache | a blocking `sendfile` occupies a worker | the same |
| HAProxy, lighttpd | splicing in the kernel as an option with a copy as fallback; the mechanism is configuration | an operator must know the mechanisms | the same |

What transfers: the application says what answers, the server chooses how it
travels, the operator may overrule.

## 3. Options, weighed

**Option A: the program names the mechanism**, `http::sendfile(path)`.

**Option B: the program names the file**, `http::File(path, root)`, and `std`
chooses.

**Option C: the program reads the file** and answers with `Bytes`.

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| A mechanism | no | no: the author must know the kernel | yes | no other call names one | slow or blocking on another machine |
| **B file** | yes | yes | yes | as `fs` | the operator pins another mechanism |
| C read | yes | yes | no: a copy per request, 2 GB of memory | yes | the machine runs out of memory |

The measurements that decided it: a 4 KiB page costs 31.5 µs read per request
and 15.5 µs mapped once. A mapping per request is two to three times slower than
reading below a megabyte. `splice` through a pipe takes 52-58 µs of the
machine's time where every other way takes 9-45.

## 4. Decision

### D1 — A response body may be a buffer the program did not allocate.

`Bytes`, and a `Mapped` that derefs to it, are bodies ([ADR-http-v1](adr-http-v1.md) D17). A page
mapped once outside the handler costs a reference count per request. A handler
answering with a captured buffer **duplicates the handle**, since it is called
many times ([ADR-312](adr-312.md) D1).

### D2 — A response body may be a file the program never read: `http::File`.

`http::File` is a response body, not a file handle; `std::fs` gains no handle
type. Its `Content-Type` follows the extension, else `application/octet-stream`,
and a `Response` header overrides it. The escaping contract is untouched.

### D3 — Which mechanism carries the bytes is `std`'s choice, and what it may keep decides more than the mechanism.

`std` chooses at run time between `sendfile(2)`, a mapping written out and a
plain read; **`std` may not map per request**; an operator may overrule it with
a `send-file` key in [ADR-303](adr-303.md) D5's runtime file, default `auto`,
pinnable to `never` or a size. No crossover size is named.

### D4 — `splice` on the ring is not the mechanism.

A file cannot be spliced to a socket without a pipe between them, which is a
second transfer. The column that answers is the machine's busy time, not the
sending thread's.

### D5 — TLS and HTTP/2 turn D2's zero-copy path off, as a property and not a fallback.

Bytes that never enter the process cannot be encrypted, and HTTP/2 interleaves
DATA frames; the file is mapped and written through the session. On
`wasm32-unknown` it is read. kTLS is not decided (§6).

### D6 — What the client sees is settled before the status line; a failure after it is not a status.

`http::File` stats the file when the response is built, which gives
`Content-Length` and turns a missing file into a 404. A failure mid-body
closes the connection short and is logged.

### D7 — `http::File` takes its root like every path-taking `std` function, and a name that leaves it is 404.

`http::File(path, root)`, an `fs::Root` with no default ([ADR-108](adr-108.md)
D1-D3); `fs::Outside` is answered with 404 before the status line;
`fs::Root::Anywhere` is listed by `--trust`. It refuses, it does not sanitise,
and no provenance follows the name.

### D8 — What `std` keeps is bounded, invalidated, not a promise, and only under a named root.

A table from resolved path to mapping, sized by `static-cache` in the runtime
file (`0` disables it); entries dropped when the file's identity or
modification time moves, with no key to turn that off; no hit is promised or
reported; nothing is kept for an `Anywhere` root. A page that must be kept is
mapped by the program (D1).

### D9 — Two hazards bound D3 and D8.

A mapping whose file another writer truncates faults the process, so `std`
keeps no mapping of a file it does not own the directory of. A `sendfile` on a
cold page cache blocks, and where one thread runs the
handlers that stops every connection, so whatever serves D2 pauses through the executor — a file to a
socket reaches the I/O thread, not the handler's ([ADR-303](adr-303.md) D3).

## 5. Consequences

* A file of any size is answered without being held in memory.
* The runtime file has two more keys, `send-file` and `static-cache`.
* **What it costs:** which mechanism carried a response is not visible to the
  program.

## 6. What this does not decide

* kTLS, which would let an encrypted connection send a file without reading it.
* Ranges of a file, `ETag`, compressed copies kept beside a file.
