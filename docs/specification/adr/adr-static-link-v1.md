# ADR-static-link-v1: A Program Links Its C Runtime Statically, and a C Library Statically Where Its Archive Is There — Otherwise Dynamically, With a Warning

**Status:** Accepted
**Date:** December 21, 2026
**Answers:** whether a built program loads the system's shared C library at
start, and what happens when one of its packages names a C library
**Related:**
[ADR-324](adr-324.md) D2-D4 (a package names its C library, found through `pkg-config`, with listed linker flags);
[ADR-platform-layer-v1](adr-platform-layer-v1.md) (what Nikaia cannot do itself is one platform call)

## 1. Question

**Does a program built by `nikaia build` link the C runtime statically, and
how does a C library a package names ([ADR-324](adr-324.md)) link then?**

A program built with the system's shared C library starts through the
dynamic loader: it maps `libc.so`, relocates, resolves symbols, before
`main` runs. For a short program that is most of its work. Linking statically
removes it, but a C library a package names was built against the shared C
library and has to link in a way that still agrees with it.

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Go | pure-Go programs are static; with cgo, dynamic against the system libc unless `-ldflags '-extldflags "-static"'` | a cgo program loses the static start; NSS lookups need care | from memory, not checked |
| Rust (Cargo) | dynamic glibc by default; `-C target-feature=+crt-static` makes a static(-pie) program; `*-sys` crates choose static or dynamic in their `build.rs`, often by an environment variable (`*_STATIC`) | every crate decides on its own | from memory, not checked |
| Zig | links its own libc (musl) statically by default for Linux targets; a system library is linked as found | a library built against glibc has to be rebuilt or linked dynamically | from memory, not checked |
| C (`pkg-config --static`) | the build author chooses `-static` and asks `pkg-config` for the static dependency list; it fails when an archive is missing | the author finds out at link time | from memory, not checked |

What transfers: Go's default (static when no C is involved) and
`pkg-config --static`, which names what a static link of a library needs.
What does not: a per-package `build.rs` deciding it, which
[ADR-324](adr-324.md) D1 rules out.

## 3. Options, weighed

### Option A — dynamic, as before

Every program loads `libc.so` through the dynamic loader.

### Option B — static C runtime; a program with a C library is dynamic

```toml
[library.sqlite3]
pkg-config = "sqlite3"     # the whole program links dynamically
```

### Option C — static C runtime; a C library static where its archive is there, otherwise dynamic with a warning, and dynamic on request

```toml
[library.sqlite3]
pkg-config = "sqlite3"     # static if libsqlite3.a and its dependencies' archives are found
```

```toml
[build]
link = "dynamic"           # the whole program links dynamically
```

### Weighed

| | D1 the special case pays | D2 the compiler works | D3 no cost for the common case | D4 consistent | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | every program pays the loader | — | about 210,000 instructions per start | — | — |
| **B** | a program naming a C library pays the loader even where it need not | the compiler decides | free for a program without C | a library's presence changes how the whole program links, silently | a user wonders why one dependency made the program slower |
| **C** | only a library without its archive pays, and is told | the compiler looks for the archives | free for a program without C, and for one whose libraries have archives | the same rule for every library; the exception is named in a warning | the option restores A for one build |

The deciding number: a short program (`benches/game/json`) runs in 320,885
instructions linked statically against 530,196 dynamically, its output
unchanged ([measuring](../../measuring.md)).

## 4. Decision

### D1 — A program links the C runtime statically.

On a `linux-gnu` target a program is a static position-independent
executable (`crt-static`): no dynamic loader, no `libc.so`. Only the program
crate gets the flag; the libraries it is built from keep their build.

### D2 — A C library links statically when its archive is there; otherwise the program links dynamically, with a warning.

For each library a package names ([ADR-324](adr-324.md) D2), the compiler asks
`pkg-config --static --libs` and looks for the archive (`lib<name>.a`) of
every `-l` it returns, in the `-L` paths it returns and the linker's default
ones. When every archive is found, the library is linked statically into the
static program of D1. When one is missing, the whole program links
dynamically against the system's C library, as the library was built, and the
build prints a warning naming the package, the library and the archive it did
not find. The build does not fail.

**The same holds where every archive is there and one of them needs more than
its `.pc` file names** (owner, 2026-12-22): the static link fails on a symbol
that archive uses and nothing on the link line has. The program is then linked
once more, dynamically against the system's C library, and the build prints the
same warning, naming the package, the library, the first such symbol and the
`.pc` file that omits its library. Only this failure is retried. A link that
fails on anything else, a failure of the dynamic link, and a program that names
no C library stay errors. While nothing changes, a later build reuses the
program and warns again; after a change the static link is tried first, and D3
skips it.

**Rejected:** failing the build when an archive is missing - a library that is
installed and works should not stop a program; mixing a static C runtime with
a shared C library in one process - two C runtimes, two heaps, two `errno`.

### D3 — `[build] link = "dynamic"` links a program dynamically.

`link = "dynamic"` in the application's `[build]` table links the program
dynamically against the system's C library, archives or not, and prints no
warning of D2; `link = "static"` is the default, and any other word is
refused. It is for a program that must load what only the shared C library
provides (D5). It is a word of the manifest, read like the program's other
build settings, so a program that needs it says so once and every build of it
links the same way; a command-line override of the word is a later addition,
not part of this decision.

### D4 — `nikaia run` keeps its dynamic link.

A program `nikaia run` builds and starts at once links against the compiler's
shared runtime library, which is what makes its build fast; it is dynamic, and
D1-D3 do not apply to it. Its start is a separate question (§6).

### D5 — What a static program cannot do is the static C library's limit, and is stated.

With glibc linked statically, name lookups through NSS (`getaddrinfo` of a
host name configured beyond `/etc/hosts`, `getpwnam` against LDAP) load shared
modules at run time and need the shared C library of the same version. A
program depending on such a lookup is built with D3.

## 5. Consequences

* A program without C libraries starts without the dynamic loader: about
  210,000 fewer instructions per start, and it runs on a machine with another
  glibc version.
* A program with a C library whose archives are installed (most distributions
  ship `lib*.a` in their `-dev` / `-devel` packages) is static as well.
* A program whose library has no archive, or an archive whose `.pc` file omits
  a library it needs, is dynamic, and its build says so.
* The program file is larger by the part of the C library it uses.
* **What it costs:** a `pkg-config --static` call and a file lookup per
  library per build; the NSS limit of D5; the program's crate compiled a second
  time where a `.pc` file is incomplete.
* The build: D1 to D4 are built.

## 6. What this does not decide

* **A smaller C library** (musl or another) for the static link, or no C
  library at all, with Nikaia's own allocator and `memcpy` / `memchr`.
* **The start of `nikaia run`** (D4): a smaller runtime or a cached build per
  script.
* **A per-library choice** (one library dynamic, the rest static): with one C
  runtime per process it is all or nothing, so it waits for a case.
* **Targets other than `linux-gnu`**: macOS has no static C runtime; Windows
  and musl targets are asked when they are built.
