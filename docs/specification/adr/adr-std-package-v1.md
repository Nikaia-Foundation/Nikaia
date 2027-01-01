# ADR-std-package-v1: `std` Has a Version of Its Own, Follows Semantic Versioning of What a Program Sees, and Is a Package of the Registry; Compiler and `std` Each State What They Fit, and the Step Between Two Versions Is Computed From Their Ledgers

**Status:** Accepted
**Date:** December 31, 2026 (owner)
**Answers:** whether `std` becomes a package of the registry, which
[ADR-registry-v3](adr-registry-v3.md) left open until this record; and how
semantic versioning can be used for `std` now, while both `std` and the
compiler still change every day
**Supersedes / Related:**
changes [ADR-002](adr-002.md) D4 in part: `std` no longer travels with the
compiler only, and it is published (D5, D7); the sysroot as the form a build
reads `std` in, its lowered half and the keyed rlib cache stand;
[ADR-005](adr-005.md) D8 — a ledger is a function of source tree and
toolchain; it stands unchanged, and D5 keeps a ledger for each;
[ADR-338](adr-338.md) D3 — `std` carries the list of the official packages
and their versions; it stands unchanged, and the list reaches a build with the
`std` package (D5);
[ADR-registry-v3](adr-registry-v3.md) D3, D4, D6-D8, D10, D19, D20 — the
registry builds from the pinned commit, a package is a hashed archive, the
newest compatible version is taken, the lockfile pins, the foundation's
packages come from `main`, and a version's step is checked against its
ledgers;
[ADR-100](adr-100.md) D3-D4 — a consumer believes a ledger while the source
hashes match;
[ADR-270](adr-270.md) D19 — `nikaia.proofs`;
[ADR-336](adr-336.md) — how the compiler is offered, and that a release
carries its sysroot

## 1. Question

**Does `std` have a version of its own that a program can rely on, and does it
reach a build as a package of the registry or only inside the compiler?**

`std` travels with the compiler ([ADR-002](adr-002.md) D4): one compiler
holds one `std`, the ledger of that `std` is part of the compiler's binary,
and neither has a version a program can name. Three things follow from that.

* A fix in `std` reaches a program only with a new compiler, and a new
  compiler brings a new `std` whether the program wants it or not.
* A program cannot say which `std` it was written against, so nothing can
  tell it that a name it uses is gone before the build fails on that name.
* The registry checks the step between two versions of every package from
  its ledger ([ADR-registry-v3](adr-registry-v3.md) D8). `std` is the one
  library every package uses, and it is the one the check does not reach.

Semantic versioning is wanted now and not at `1.0`, because `std` changes
most while it is young. The difficulty is that compiler and `std` are not
independent: the lowering calls entries of the runtime by name, the compiler
knows `std`'s built-in types, and each reads the ledger and the proofs the
other wrote. A version of `std` that follows only what a program sees would
say nothing about whether a given compiler can build with it.

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Rust | `std` is built with the compiler, carries the compiler's version and is not on crates.io; a crate states the least compiler it needs (`rust-version`) | a fix in `std` waits for the next compiler; building `std` oneself (`-Z build-std`) is not stable | from memory, not checked |
| Go | the standard library is part of the toolchain; `go.mod` states the least Go version, and the `go` command fetches a newer toolchain where the module asks for one | one version for language, compiler and library; the compatibility promise forbids breaking at all | from memory, not checked |
| Haskell (GHC) | `base` is a package with a version of its own, and each GHC works with exactly one `base`; a package states bounds on `base` | a new compiler makes every package raise its upper bound, whether it is affected or not | from memory, not checked |
| Elm | the registry computes the step between two versions from the public API (`elm diff`, `elm bump`) and refuses a version number that is too small | the check reads types only: a change of behaviour with the same types is a patch | from memory, not checked |
| Swift, .NET | the core library is tied to the toolchain or the runtime; further libraries are packages with versions of their own | two classes of library with different rules | from memory, not checked |
| Dart | a package states the range of SDK versions it works with | the core libraries have the SDK's version, none of their own | from memory, not checked |

What does not transfer: one version for compiler and library together (Rust,
Go, Dart). It gives a program nothing to state but the compiler, and it makes
a break in the library a break of the compiler's version. Haskell shows the
other side: a library version bound to exactly one compiler turns every
compiler release into work for every package. Elm's computed step transfers,
and reaches further here, because a Nikaia ledger states contracts and
effects and not only types.

## 3. Options, weighed

### Option A — `std` stays part of the compiler

A program names neither; the compiler it is built with decides both.

### Option B — `std` gets a version, and still ships only inside the compiler

```toml
[dependencies]
std = "0.31.2"   # refused where the installed compiler holds an older std
```

A program can state what it needs, but each compiler still holds exactly one
`std`, so the statement can only be answered with "install another compiler".

### Option C — `std` is a package of the registry, and both sides state what they fit

```toml
[dependencies]
std = "0.31.2"   # the newest std this compiler fits and that is at least 0.31.2
```

The compiler states a range of `std` versions and a number for what lies
beneath the surface; a `std` version states the numbers it runs with.

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | every program pays a new compiler for a fix in `std` | the developer finds a removed name by a failed build | nothing to fetch | `std` is the one library without a version and outside the registry's check | nothing to undo; the question comes back with every break in `std` |
| **B** | as A: a fix still waits for a compiler | the compiler can name the `std` that is too old, and nothing more | nothing to fetch | `std` has a version and no way to take another one | the version becomes a second name for the compiler's |
| **C** | a program that states nothing gets the newest `std` its compiler fits; only a compiler change beneath the surface costs a new interface number | the compiler picks the `std`, records it, and says which side is too old; the step between versions is computed | a first build reads the `std` the toolchain carries; a later one fetches an archive once and caches it | `std` is published, hashed, pinned and checked as every package | the registry keeps serving the versions it has; a compiler that carries its `std` builds without the registry |

**C wins on D1 and D4.** A loses because it leaves `std` outside every rule
the registry has for a library. B loses because a version that cannot be
chosen apart from the compiler buys the statement in `nikaia.toml` and none
of its use. What C costs is the interface number and the artifacts kept for
each (D3, D5), and that cost falls on the toolchain's own workflow, not on a
program.

## 4. Decision

Option C. Every decision below is *decided, not built yet*.

### D1 — `std` has a version, and the version follows semantic versioning of what a program sees of `std`.

What a program sees of `std` is its names, their signatures and their
contracts, as `std`'s ledger states them. The version `x.y.z` speaks about
that and about nothing else. While the version is `0.y.z`, a change of `y`
may break a program and a change of `z` may not.

**Why.** A version is useful to a program only where it speaks about what
the program can depend on, and the ledger is the complete statement of that.
Semantic versioning is usable before `1.0` because its rule for `0.y.z` is
already a rule: `y` takes the place of the major number. **Rejected:** giving
`std` the compiler's version (it would say when `std` was built, not what
changed in it); waiting for `1.0` (the time before it is when `std` breaks
most and a program most needs to be told).

### D2 — The step between two versions is computed from their ledgers, not promised.

The ledgers of the two versions are compared, and the largest step found
counts:

| What changed between the two ledgers | Step |
| :--- | :--- |
| a `pub` signature changed or removed; a precondition made stronger; a promise made weaker (`ensures`, `throws`, `touches`, `sync`, `panics`) | breaking |
| a name added | minor |
| bodies or proofs alone: the ledgers state the same names, signatures and contracts | patch |

A breaking step raises the number that may break: for `std` that is `y`
while its version is `0.y.z` (D1), and the major after that. The registry
refuses a version whose number takes a smaller step than the one computed
([ADR-registry-v3](adr-registry-v3.md) D20).

**Why.** Every entry of the table is something a caller believed and built
on: a caller proved the old precondition and not the stronger one, and it
relied on the old promise. The ledger states each of them, so a tool can
compare where an author would have to remember. **Rejected:** a step the
author declares (it is the promise that a break calling itself compatible
breaks); comparing signatures only, as Elm does (a `sync` lost or a `throws`
grown breaks a caller with the types unchanged).

### D3 — One whole number, the interface number, names what compiler and `std` expect of each other beneath the surface.

Beneath what a program sees, compiler and `std` depend on each other in
three ways: the entries of the runtime that the lowering calls, the built-in
types the compiler knows, and the format of the ledger and of the proofs.
The interface number stands for all of them together. Whoever changes one of
them raises the number. It is not a version of anything a program sees: a
program never writes it, and a change of it is by itself no step of D2.

**Why.** D1's version cannot carry this. A renamed runtime entry changes no
`pub` name, so by D2 it is a patch, and yet an older compiler cannot build
with that `std`. A separate number keeps the version honest about the
surface and still says which compiler and which `std` go together. One
number is enough because a finer answer would not be acted on differently:
the pair fits or it does not. **Rejected:** folding it into the version
(every internal change would be a breaking step for programs it does not
touch); one number for each of the three (three statements to keep right,
for the same yes or no).

### D4 — Compiler, `std` and project each state what they fit, and the compiler takes the newest `std` all three allow.

* **The compiler** states a range of `std` versions it was tested with and
  its interface number. No user writes this; it is part of the compiler, as
  its own version is. In words: this compiler builds with `std` `^0.31` and
  has interface number 7.
* **A `std` version** states the interface numbers it runs with, in its own
  manifest:

  ```toml
  [package]
  name = "std"
  version = "0.31.4"
  interfaces = [6, 7]
  ```

* **A project** may state the least `std` it needs, where it states what it
  depends on:

  ```toml
  [dependencies]
  std = "0.31.2"
  ```

  A project that states nothing asks for no particular `std`.

The compiler takes the newest `std` version that lies in its range, runs
with its interface number and is at least what the project states. It
records the version and the hash of the archive in `nikaia.lock`:

```toml
[std]
version = "0.31.4"
hash = "sha256:nkpkg1:60303ae22b998861bce3b28f33eec1be758a213c86c93c076dbe9f558c11c752"
```

A later build takes what `nikaia.lock` records, as it does for every package
([ADR-registry-v3](adr-registry-v3.md) D7). Where no version fits, the
refusal says which side is too old and what to update: the compiler, where
the project states a `std` above the compiler's range; the `std`, where the
version `nikaia.lock` records lies below that range or does not run with the
compiler's interface number, and `nikaia update` takes a newer one.

**Why.** Each side states only what it can know. The compiler knows what it
was tested with, a `std` version knows which interfaces it was built for,
and a project knows which names it uses. Taking the newest is the registry's
rule for every package ([ADR-registry-v3](adr-registry-v3.md) D6), and it is
what brings a fix in `std` to a program without a new compiler.
**Rejected:** the compiler naming exactly one `std` (Haskell's `base`: every
compiler release is then a change for every project); the project naming the
compiler it needs in place of a `std` (it would tie a program to the tool
and not to the library it calls).

### D5 — `std` is published in the registry from `main`, with its lowered half, ledger and proofs kept for each interface number.

`std` is published as the official packages are
([ADR-registry-v3](adr-registry-v3.md) D19): the registry's daily workflow
reads `main` of the Nikaia repository and, where `std` has a version the
index does not hold, builds, checks and enters it, with no pull request.

The package is `std`'s sources. Three things made from the sources are kept
beside it for each interface number the version runs with: the half lowered
to Rust, the ledger and the proofs. Each set is made in the registry's
workflow by a compiler of that number. The compiler fetches the archive and
the set for its number, checks each against the hash the index states
([ADR-registry-v3](adr-registry-v3.md) D4, D10) and keeps them in the user's
cache; a build reads them from there as it reads a sysroot
([ADR-002](adr-002.md) D4).

The compiler's binary holds no ledger of `std`. [ADR-005](adr-005.md) D8
stands unchanged: a ledger is a function of source tree and toolchain, and
that is why one is kept for each interface number and a compiler reads only
the one a compiler of its own number wrote.

`std` still carries the list of the official packages and the version of
each ([ADR-338](adr-338.md) D3). The list now reaches a build with the `std`
package, so the `std` version a build takes decides which version a bare
`use` of an official package takes in.

**Why.** Published from `main`, `std` gets what every package of the
registry has: a hash, a pinned version, mirrors, and the step check of D2.
The lowered half and the ledger cannot be part of the sources' archive,
because they depend on the compiler that made them. They are made once, in
the registry's workflow, so every build with a compiler of that number reads
the same bytes under a hash the index states, and no project's build lowers
`std` or works out its ledger. Keeping the ledger outside the binary is
what lets one compiler build with more than one `std`; keeping one for each
interface number is what stops a ledger from describing a compiler that is
not there. **Rejected:** one ledger for all interface numbers (a compiler
would believe what another compiler inferred, see §6); the ledger kept in
the compiler's binary for every `std` in its range (the binary would have
to be released for every `std` version, which is Option B).

### D6 — A range the compiler claims is tested, and it holds at most the two newest minor steps.

CI builds and tests, with the compiler of the day, every `std` version the
compiler's range names. A `std` version that fails is taken out: the range
is narrowed, or the interface number is raised where the failure lies
beneath the surface. The range reaches over at most the two newest minor
steps of `std`.

**Why.** A range nobody tested is a promise, and D2 exists to replace
promises with checks. Two minor steps bound what the daily test costs, and
they cover the case the range is for: a compiler that is newer than the
`std` a project has pinned. **Rejected:** an open range (`>= 0.31`: it
claims versions that do not exist yet); a range as wide as the registry's
history (the cost of D6's test grows with every version).

### D7 — An installed toolchain carries the one `std` version it was released with, so a first build needs no network.

The toolchain's release holds the archive of that `std` version and the set
for the compiler's interface number, in the form the registry serves them
(D5). A build that finds what it needs there fetches nothing. Inside the
Nikaia repository the checkout's `std` is used, named by `NIKAIA_SYSROOT` or
found as the checkout the compiler was built from
([ADR-002](adr-002.md) D4).

**Why.** A first build without a network is what a toolchain that carried
its `std` gave, and D5 must not take it away. Carrying the archive in the
registry's form means the build has one way to read a `std`, whether it came
with the toolchain or from a mirror. **Rejected:** fetching `std` at
installation (an installation behind a closed network would have no `std`);
a second form for the carried `std` (two readers that can disagree).

## 5. Consequences

* A program can state the `std` it needs and is told, before anything is
  lowered, when its compiler or its `std` is too old. A fix in `std`
  reaches a program with `nikaia update`, without a new compiler, as long as
  the interface number stands.
* `std`'s version number is checked, not chosen: a release of `std` that
  removes a name cannot call itself a patch
  ([ADR-registry-v3](adr-registry-v3.md) D20).
* The cost falls on the toolchain. Whoever changes a runtime entry the
  lowering calls, a built-in type or the format of ledger or proofs raises
  the interface number, and the registry's workflow then makes a new set for
  every `std` version in the range. CI tests every `std` version of the
  range daily (D6).
* A build needs the network once for a `std` version the toolchain does not
  carry; after that the cache serves it.
* [ADR-002](adr-002.md) D4's statement that `std` is not published and
  travels with the compiler only no longer holds. What a build reads is
  still a sysroot: sources, the lowered half beside them, compiled into the
  keyed rlib cache.
* `nikaia.lock` gains the `std` version and the hash of its archive, and
  Part III gains the `std` line of `nikaia.toml` and the refusal of D4.

## 6. What this does not decide

* Whether a compiler can cheaply check a ledger that another compiler wrote.
  If it can, one ledger could serve several interface numbers, and D5 would
  keep fewer sets.
* Which step a precondition made weaker or a promise made stronger is. D2's
  table names neither; a caller that comes to rely on one cannot go back to
  the version before.
* When `std` reaches `1.0`.
* Whether a project may pin an exact `std` version in `nikaia.toml`, and
  whether the least version it states also ends at the next step that may
  break, as a dependency's range does.
