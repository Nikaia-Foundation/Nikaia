# Getting Started

From nothing to a running Nikaia program, and what to try after that.

Nikaia is **experimental and built in the open**: it is not for production use, parts are
missing and rules still change. Expect small programs to work and larger ones to hit a
missing piece. The [roadmap](../docs/project_status_and_roadmap.md#where-the-project-actually-stands)
lists which.

## What you need

Linux on x86_64 or on 64-bit ARM (aarch64). CI runs the whole suite on both. macOS and
Windows are untested.

Nikaia compiles to Rust and lets the Rust compiler build the binary, so the one thing to
install is a stable Rust toolchain, 1.96 or newer. That floor is measured by hand
while its CI job is switched off, so the current stable release is the safe choice. No
nightly toolchain and no extra system libraries are needed.

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

`rustup` reads the channel from `rust-toolchain.toml` and installs it on first use. To build
with one particular Rust version instead, see [Building with a chosen Rust version](rust-version.md).

## 1. Build the compiler

```sh
git clone https://github.com/Nikaia-Foundation/Nikaia.git
cd Nikaia
cargo build --release -p nikaia        # about a minute; the binary is target/release/nikaia
export PATH="$PWD/target/release:$PATH"
```

The compiler finds its standard library in the checkout it was built from, so leave
the checkout where it is. If you move it, point `NIKAIA_SYSROOT` at its `crates/`
directory.

## 2. Create a project

A project is a `nikaia.toml` and a `src/main.nika`. There is no `nikaia new` yet, so
create the two files by hand:

```text
hello/
├── nikaia.toml
└── src/
    └── main.nika
```

```toml
# nikaia.toml
[package]
name = "hello"
version = "0.1.0"
```

```nika
// src/main.nika
fn main() throws {
    println("Hello, Nikaia!")
}
```

## 3. Run it

```sh
cd hello
nikaia run              # or: nikaia build
```

The first build compiles the standard library and its dependencies (about 15 s) and
caches them in `~/.cache/nikaia`. Later builds reuse that. Arguments for your program go
after `--`: `nikaia run -- a b c`. How `main` takes them, as typed parameters that are
checked before it runs, is in [The command line](command-line.md).

The build writes two files beside the manifest:

* `nikaia.contracts` records what the compiler inferred about your functions: what they
  borrow, whether they can fail, whether they can pause. Commit it: a change in it is a
  change in your program's behaviour that you can review. What the compiler proves about
  an `assert` is shown in [Contracts](contracts.md).
* `nikaia.lock` pins your dependencies.

## 4. When the compiler says no

Most mistakes are reported in Nikaia's own words, with a code and a line that says what
to write instead. For example:

```text
error[NK1139]: You're changing `x`, but it wasn't declared as mutable.
  --> src/main.nika:3:5
   |
 2 |     let x = 5
   |         - declared here without `mut`
 3 |     x = 6
   |     ^ changed here
   |
   = help: Add `mut` where it's declared: `let mut x`.
```

Some errors and warnings still come through from the Rust compiler in Rust's vocabulary.
They point at your `.nika` line, but the wording is Rust's. Reporting one of those is
useful: it is a message Nikaia should have written itself.

---

## Machine and threads

One line in `nikaia.toml` decides which machine a program is built for, and one line in
the runtime configuration decides how many threads run it. Neither changes what the
program means, and you do not rewrite code to move between them.

### `target`: which machine

`x86_64-linux` by default, `aarch64-linux` too. The machine decides what the standard
library can offer and what a crash does: an unwind where the machine unwinds, a trap
where it traps. `wasm32-unknown` builds a library: with `artifact = "c-library"` beside
it, `nikaia build` writes `<package>.wasm` and a `<package>.js` with its `<package>.d.ts`,
so a web page or a Node program calls `vcfcheck.greet("Ren")` after
`await vcfcheck.load(fetch("vcfcheck.wasm"))`. A program (`fn main`) for it is refused
for now, and the compiler says what is missing. [A library for a web
page](web-library.md) builds one that checks a dropped file.

### `user-pool`: how much of *your* code runs at once

There is one build. How many threads run your code is set when the program starts, by
`user-pool` in `nikaia-runtime.toml`. Under `nikaia run` that file lies beside your
`nikaia.toml`, or beside the `.nika` file you run; for a built program it lies beside the
executable. `NIKAIA_RUNTIME_CONFIG` names another file:

```toml
# nikaia-runtime.toml
user-pool = 1
```

* **`1`**: every task runs on the program's own thread, in one deterministic order, and
  no worker thread starts. Two pieces of your code are never running at the same moment.
* **`0`** (the default): a pool of as many threads as the process may run on, its
  affinity and quota counted, spreads the tasks over the cores. Any other number sets the
  pool's size. The pool starts at the first task that needs it, so a program that never
  starts one runs no worker.

At `1`, only your own code is limited to one thread. Waiting for I/O happens on the
runtime's own threads, and the standard library may still use every core: a file's text,
for example, is checked in chunks across all of them
([ADR-016](../docs/specification/adr/adr-016.md)).

The compiler's thread-safety checks do not read the number, so a program they accept at
`1` is checked for more threads too, and raising `user-pool` changes no byte it prints. `task::cores()` tells
the program how large its pool is.

**Design decision:** [ADR-threads-v3, one build and `user-pool`](../docs/specification/adr/adr-threads-v3.md)

---

## Programs to try

Real programs live in [`examples/`](../examples/). Copy one into `src/main.nika` and run it:

* [`calc.nika`](../examples/calc/src/main.nika): a four-function calculator built from a grammar.
  `nikaia run -- "2 + 3 * 4"`
* [`tally.nika`](../examples/tally/src/main.nika): counts the lines piped into it, in constant
  memory.
* [`access-log.nika`](../examples/access-log/src/main.nika): a web access log summarised.
* [`json.nika`](../examples/json/src/main.nika), [`config.nika`](../examples/config/src/main.nika): a JSON
  document and an INI file with comments, parsed.
* [`1brc.nika`](../examples/1brc.nika): the One Billion Row Challenge.
* [`hello-http/`](../examples/hello-http/): a project with a dependency, serving HTTP.

There are also two Computer Language Benchmarks Game programs, an HTML table that cannot
be made to leak markup, a program split across three files, and a C library called
through `extern "C"`. All of them except `fortunes` compile, run, and are checked by
`cargo test`. The single-file ones are run at `user-pool = 1` and at the default and must
print the same output. `fortunes` (the TechEmpower benchmark) is still written ahead of
the compiler, because it needs a database.

[`examples/README.md`](../examples/README.md) lists which gaps in the language each
example exposed, and which are still open.

### Serving over TLS

`http::listen` takes the option `tls:`, and the server then speaks HTTPS. The
certificate and its private key are read from PEM files:

```nika
let tls = net::Tls::files("cert.pem", "key.pem")
http::listen("0.0.0.0:8443"; tls: tls) fn(request) {
    return http::Response::text("hello over TLS")
}
```

A client opens an encrypted connection with `net::connect(at; tls:
net::Tls::trusting("cert.pem"))`. It trusts the system's roots, plus the certificate
in the file, which lets a test talk to a server that signed its own. TLS comes from
the Rust library `rustls` ([ADR-net-serve-v1](../docs/specification/adr/adr-net-serve-v1.md) D7). Each
connection runs its handshake in its own task: a client whose handshake fails loses
its connection, the server names the failure on stderr, and every other connection
is answered as before.

## Where next

* [A tour of the syntax](syntax.md): the language on one page, for readers coming from
  other languages.
* [Ownership](ownership.md): who owns a value, and who may read, change or keep it.
* [Contracts](contracts.md): what the compiler proves about an `assert`.
* [The prover](prover.md): what the compiler proves today, where it stops, and what is planned.
* [The command line](command-line.md): `main`'s parameters, options, `--help`.
* [Grammars and parsers](grammars.md): describing a text format and parsing it.
* [A library for a web page](web-library.md): a WebAssembly checker fed a dropped file in chunks.
* [Building with a chosen Rust version](rust-version.md): `rust-toolchain.toml`, `cargo +V`, the oldest supported Rust.
* [Specification, Part I](../docs/specification/10-nikaia-light.md): the full rules.
* [Specification, Part II](../docs/specification/20-nikaia-advance.md): concurrency,
  parallelism and grammars.
* Working on the compiler itself: [toolchain architecture](../docs/toolchain_architecture.md),
  and `cargo test -p nikaia` (not the whole workspace).
