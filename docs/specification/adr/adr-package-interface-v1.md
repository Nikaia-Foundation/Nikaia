# ADR-package-interface-v1: A Package May Depend on an Interface Package, and the Program Chooses Which Package Implements It

**Status:** Accepted
**Date:** December 7, 2026
**Answers:** how a program chooses an implementation that its dependencies
use without naming it (the first case: which cryptography serves TLS), so
that the choice is swappable, a dependency deep in the graph cannot break the
build, and no second dependency system grows beside the package one (the
owner's decisions of December 7, 2026, on "Decision: TLS provider after rustls
deprecates ring", #3150)
**Supersedes / Related:**
[ADR-net-serve-v1](adr-net-serve-v1.md) D1: the socket is `std`'s and the protocol is the package's; D34 (TLS) is changed by D7 here.
[ADR-trust-v1](adr-trust-v1.md): a property of the whole program is written in its own manifest; a dependency's trust is ignored.
[ADR-registry-v2](adr-registry-v2.md): the resolver, semver checked from the API and the ledger, two majors side by side where no public edge joins them.
[ADR-rust-boundary-1](adr-rust-boundary-1.md): a package reaches its own Rust through a description; how `tls-aws-lc` reaches `aws-lc-rs`.
[ADR-324](adr-324.md): a package links a C library by name, with no build script.

## 1. Question

Some things a program needs exactly one of, chosen by the program and used by
code that does not name it. The first is the cryptography behind TLS: `rustls`
lets the program pick a provider (`aws-lc-rs`, `ring`, libcrux, others), and
an implementation in Nikaia is wanted as one more choice. A web framework, a
database driver or an HTTP client deep in the graph needs TLS, but must not
decide which cryptography the whole program runs.

**How does a program choose such an implementation, and how do its
dependencies reach it, so that the choice can be swapped, a dependency cannot
break the build by bringing its own, and versions of the interface are
resolved like any other version?**

Without an answer, the provider is fixed in `std` (`ring` today, which `rustls`
0.23.48 deprecates for lacking post-quantum key exchange), and every further
choice of this kind (an allocator, a logger, a driver) gets a mechanism of its
own.

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Go, Python, Node.js, Deno, .NET, Zig | TLS is built in, one implementation (Go: `crypto/tls` with a FIPS mode; Python and Node.js: OpenSSL; Deno: rustls; .NET: the system's) | no choice; a new algorithm waits for the runtime's release | from memory, not checked per version |
| Java (JCA/JSSE) | providers registered by configuration, a priority list, a default (SunJSSE) when none is named | which provider runs is decided at run time by configuration and class path order | from memory |
| Java modules | `uses Service` in the consumer, `provides Service with Impl` in the provider, found by `ServiceLoader` | discovery at run time; several providers are all returned, the program picks | from memory |
| Rust (`rustls`) | the provider chosen by Cargo features (`aws-lc-rs` by default); from 0.24 every config names its provider | two providers enabled by two dependencies end in a panic at the first TLS connection; hence the move to explicit | [rustls docs](https://docs.rs/rustls/latest/rustls/), [rustls::crypto](https://docs.rs/rustls/latest/rustls/crypto/index.html) |
| Rust (`#[global_allocator]`, `log`) | the allocator: exactly one in the graph, two are a compile error; `log`: a facade crate, the program installs the implementation | the allocator rule lets any dependency break the build; `log` 0.3 forwarded to 0.4 so both majors share one implementation (the "semver trick") | from memory |
| SLF4J | an API jar and one binding on the class path | the 1.x to 2.x change of the binding mechanism made old bindings silently not found | from memory |
| Debian | `Provides:` names a virtual package; several packages may provide it, the administrator chooses | a second relation beside `Depends:`, with its own versioning rules | from memory |
| Gradle | modules declare capabilities; two modules with one capability are a conflict the build resolves by naming one | the conflict stops the build until it is resolved | from memory |
| Haskell Backpack | a package depends on a signature; the program instantiates it with a module | the most precise answer, and the least used | from memory |

What does not transfer: Java's run-time discovery (a Nikaia program is
compiled whole, so the choice can be checked before it runs), and Debian's
administrator (the program's author makes the choice, in the manifest).

## 3. Options, weighed

### Option A — One implementation, fixed in `std`

Today's state: `std::net` runs `rustls` on one provider. Nothing to write, and
nothing to choose; every program pays for TLS whether it uses it or not, and a
change of provider is a change of `std` for everyone.

### Option B — A build key

```toml
[build]
tls = "aws-lc"
```

`std` holds every provider and the key picks one. It is one line, but `std`
grows with every provider, nobody else can add one, and it is a mechanism for
TLS alone.

### Option C — `provides` and a table of choices

```toml
# in the provider's manifest
provides = ["tls"]
# in the program's manifest
[provider]
tls = "tls-aws-lc"
```

Providers are packages and the program chooses. It answers the swap, but
`provides` is a second relation beside `[dependencies]`: the slot `tls` is a
name with no version, so when the interface behind it changes, nothing says
which providers still fit, and two dependencies that need two incompatible
forms of the slot meet in a conflict the package resolver cannot see. This is
the dependency system beside the dependency system.

### Option D — The slot is an interface package; the choice sits on the dependency entry

```toml
# a library that needs TLS
[dependencies]
tls = { version = "1" }

# the program
[dependencies]
tls = { version = "1", implementation = "tls-aws-lc" }
tls-aws-lc = { version = "1" }
```

```nika
use tls
let listener = net::listen("0.0.0.0:8443"; tls: tls::files("cert.pem", "key.pem"))
```

The interface is an ordinary package (`tls`) that declares the trait an
implementation fulfils. Consumers and implementations depend on it like on any
package; the program says on its own entry which package implements it.
Versions of the interface are resolved by the one resolver.

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | every program carries TLS | nothing to check | the C or Rust crypto is built into every program with `async-io` | `std` holds a protocol, against ADR-net-serve-v1 D1 | a provider change is a `std` release for everyone |
| **B** | every program carries every provider | a key to check | as A, times the providers | a TLS-only mechanism; `std` holds a protocol | each new provider is a `std` change |
| **C** | only TLS users pay | a second resolver for slots | none without TLS | two relations with two versioning rules | an interface change breaks providers with no version to say so |
| **D** | only TLS users pay | the compiler checks the implementation against the resolved interface | none without TLS | one relation, one resolver; `implementation` is the only addition | an interface major is a new package version, resolved as any other |

## 4. Decision

Option D. It is the only option in which the swap, the safety against a
dependency's choice and the versioning of the interface come from one
mechanism the language already has, the package and its version. A, B and C
each lose on D4: A and B put a protocol into `std` (ADR-net-serve-v1 D1 says the socket
is `std`'s and the protocol the package's), and C answers the swap with a
second dependency system whose slot has no version.

### D1 — An interface package declares what an implementation fulfils, and is versioned like any package.

An interface package is an ordinary package whose public trait is the
contract; it may also hold the types and functions a consumer calls. Its
version follows semver, checked from its API like every package's
(ADR-registry-v2). An interface stays small: the less it says, the more rarely
its major moves.

### D2 — A consumer depends on the interface, never on an implementation, to use the interface.

Code that needs TLS depends on `tls` and calls it. Depending on an
implementation package is allowed, for code that calls that package's own
functions, and is no choice of implementation.

### D3 — An implementation is a package that depends on the interface and implements its trait.

There is no `provides` declaration: the compiler sees which packages implement
the interface's trait. A package may implement several interfaces, and several
majors of one interface.

### D4 — The program chooses, on its dependency entry for the interface: `implementation = "<package>"`.

The key sits on the entry of the interface package, so the choice is part of
the one dependency system. A dependency's manifest may write it too: it holds
for the whole program unless a manifest nearer the root writes another; the
root has the last word. One choice per interface major serves the whole
program, so one TLS stack is in the binary.

The key is `implementation`, not `use`: `use` is the word a source file writes
to name a package, and a manifest key of the same name would read as that.

### D5 — Any number of implementations may be in the graph; only a missing or an undecided choice is refused.

A dependency that brings an implementation of its own does not break the
build: the chosen one serves the interface, the others are built only where
code calls them directly (D2). The build is refused in two cases, each with a
help that names the line to write in the root manifest:

* the interface is used and no manifest in the graph names an implementation;
  the help lists the implementations found in the graph, or a recommended one
  when there is none (for `tls`, `tls-aws-lc`);
* two manifests at the same distance from the root name different
  implementations and no manifest nearer the root decides; the help names
  both. Nothing is picked by order.

### D6 — The compiler checks the chosen implementation against the resolved interface.

The interface version the resolver settled on and the version the
implementation was written against must agree; a mismatch is a build error
naming both, never a failure at run time. Two incompatible majors of one
interface are two interfaces: each is chosen for on its own entry, or the
older major forwards to the newer so that one implementation serves both.

### D7 — TLS is the first interface: the package `tls`, implemented by `tls-aws-lc` (recommended) and `tls-libcrux`, later by an implementation in Nikaia.

`std::net` lends the socket and its readiness waits; the `tls` package's value
given to `tls:` wraps the lent socket into a connection that reads and writes
plaintext. Past the handshake a connection is a `net::Connection` as before
(ADR-net-serve-v1 D7). `aws-lc-rs` is the recommended implementation: `rustls`
recommends it, it carries the post-quantum key exchange (X25519MLKEM768), and
the one tool it needs beyond Rust is the C compiler Rust already uses as its
linker on the host. `tls-libcrux` builds where no C compiler is wanted or
available (cross targets, `wasm32-unknown`), on formally verified primitives.
An implementation in Nikaia waits for constant time over secret values
("Decision: constant time for secret values in Nikaia code", #3447).

## 5. Consequences

* A program without TLS builds no cryptography; today every program with
  `async-io` builds `rustls` and `ring`.
* `std` holds no protocol for TLS; a new provider (a FIPS module, a hardware
  key, the Nikaia one) is a package anyone can publish, and switching is one
  line of the program's manifest.
* A program that uses TLS writes two lines it did not write before: the
  interface's entry with its `implementation`, and the implementation's entry.
  The refusal of D5 names both.
* The resolver gains one key and the compiler one check (D6); the manifest
  reference in Part III gains `implementation`.
* The same rule serves later choices of the kind: the allocator (#1493), a
  logger, a database driver.
* Built by "A TLS implementation in Nikaia" (#3448) for the Nikaia
  implementation; the interface, the key and `tls-aws-lc` are filed as the
  build of #3150.

## 6. What this does not decide

* The exact trait of the `tls` package (what a configuration holds, ALPN,
  client certificates, reloading): decided with its build (#3150).
* Whether an interface package may hold a default implementation used when no
  manifest chooses: not taken; D5 refuses instead, so the choice of
  cryptography is always written somewhere in the graph.
* Constant time for secret values, which an implementation in Nikaia needs:
  #3447.
