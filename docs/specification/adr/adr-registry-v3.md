# ADR-registry-v3: Nikaia Packages Have a Registry of Their Own — a Git Index Whose Versions Arrive by Pull Request, a Canonical Archive Hashed With SHA-256, and Mirrors Anyone Can Run; crates.io Carries No Nikaia Package

**Status:** Accepted
**Date:** November 8, 2026; November 29, 2026 (D10's `git` arm, owner, #2958); December 22, 2026 (D5, D13, owner, [#1429](https://github.com/Nikaia-Foundation/Nikaia/issues/1429)); December 25, 2026 (D1's file format, #4609; D5's waiting period, owner); December 26, 2026 (D5's review, #5525); December 31, 2026 (D5's signatures of the registry, D18, D19, owner, #5431; `std` in D19, D20, owner)
**History:** the record this one replaces is archived in [`docs/history/adr`](../../history/adr/README.md); read it only for how the decisions were reached. D1-D19 keep their numbers, D20 is added
**Answers:** whether a Nikaia package keeps being published to crates.io under
the `nikaia_` prefix with its `.nika` sources ([ADR-286](adr-286.md) D23-D27),
after part of the Rust community asked that crates.io carry Rust only; and, if
not, how a package is found, fetched, checked and mirrored without crates.io,
without paid infrastructure the ecosystem depends on, and so that one hijacked
account cannot poison the ecosystem
**Supersedes / Related:**
changes [ADR-286](adr-286.md) D23-D27 (a published package is the crate
`nikaia_<name>` on crates.io, resolved and fetched by Cargo, with a stub
manifest): this record replaces them, and §6 of ADR-286 left
the question open ("Reversible: the compiler reads a directory");
[ADR-286](adr-286.md) D15, D19-D21 — a package is depended on by path, is its
own crate, a type's identity is the package's directory, a transitive package
cannot be named; this record keeps them;
[ADR-336](adr-336.md) D2 — the compiler is published on crates.io from 0.1;
this record keeps that for the compiler and takes packages out of it;
[ADR-002](adr-002.md) — Cargo stays the build backend and the source of Rust
crates (`type = "rust"`);
[ADR-100](adr-100.md) D3-D4 — a consumer believes a dependency's ledger while
its source hashes match, and `--locked` regenerates and compares it; this needs
the sources at the consumer;
[ADR-270](adr-270.md) D4, D5, D24 — the solver's search need not be
deterministic, an answer carries a certificate, the logic layer is a package
any package may depend on;
[ADR-testing-v1](adr-testing-v1.md) D1, D18 — a test is a `test` block, and one with
parameters is proved for all values, refuted or sampled; D18 here reads the
outcome recorded for each;
[ADR-324](adr-324.md) — a package has no build script;
[ADR-338](adr-338.md) — the official packages and their names;
[ADR-std-package-v1](adr-std-package-v1.md) D1, D2, D5 — `std` has a version
and is a package of this registry, published from `main` (D19), and the step
between two versions is computed from their ledgers (D20);
[ADR-393](adr-393.md) — a package published as a Rust library

## 1. Question

Does a Nikaia package keep living on crates.io, or does Nikaia get a registry
of its own — and if so, which one?

[ADR-286](adr-286.md) put a published package on crates.io as the crate
`nikaia_<name>`, holding `nikaia.toml`, `src/*.nika`, `nikaia.contracts` and a
stub `Cargo.toml` that exists for Cargo's resolver only. There were no
libraries then, and a registry of Nikaia's own would have been decided when
there were three packages. Three costs of that answer are now visible:

* **The Rust community asks for it to change.** A crate that is not Rust,
  published so that another tool can fetch it, is taken by many as a misuse of
  crates.io. Generated Rust on crates.io is accepted; Nikaia sources are not.
* **Nikaia has no name space.** A squatter can take `nikaia_foo`; D26 makes it
  useless as a package, not free.
* **Resolution belongs to a tool that cannot read the ledger.** Cargo picks
  versions by semver alone; whether a minor release kept its `sync`, its error
  set or its locks is invisible to it.

Without an answer, `nikaia publish`, a dependency by version (#551) and every
library written outside this repository wait, and every library published in
the meantime is published under a scheme that may change.

## 2. How others do it

| Language / tool | Its answer | What it costs there | Source |
| :--- | :--- | :--- | :--- |
| Julia (General registry) | A Git repository; each new version is a pull request carrying metadata only (repository URL, Git tree hash); a bot opens it, CI checks rules and merges automatically; package servers mirror the content | A bot to run; the tree hash is Git's SHA-1 | from memory, not checked |
| winget (Microsoft), Homebrew | Manifests accepted by pull request into one repository, checked by CI | Review load on the maintainers; the repository grows with every version | from memory, not checked |
| Go | The fetch location is the identity; a proxy mirrors, a checksum database is an append-only log; Minimal Version Selection | Years without a registry; MVS does not bring fixes on its own | from memory, not checked |
| Cargo, npm, pip | A registry server with upload; the newest compatible version at resolution, frozen in a lockfile; Cargo's index is one file per package, read file by file over HTTP | A server and an account system to run; account takeovers poisoned npm and PyPI packages repeatedly | from memory, not checked |
| Dart, uv (PubGrub) | A conflict-driven solver built to explain an unsolvable set in sentences | — | from memory, not checked |
| npm | Several versions of one package side by side, nested per dependent | Duplicated code and state; "two copies of React" | from memory, not checked |
| Rust (RFC 1977) | Public and private dependencies, so a private one may be duplicated | Declared by hand; not stable | from memory, not checked |
| Debian, CPAN, CTAN | Volunteer mirrors, trusted through checksums or signatures from another source | A mirror list to keep healthy | from memory, not checked |
| Nix | A file tree hashed over a canonical archive format (NAR), not over a tarball | — | from memory, not checked |

What does not transfer: a registry server with upload and accounts (crates.io,
npm) — it is paid infrastructure the whole ecosystem would depend on, and the
account system is the part that was attacked. A bot that must run somewhere
(Julia's Registrator) — the same objection on a smaller scale.

## 3. Options, weighed

### Option A — crates.io as decided ([ADR-286](adr-286.md) D23-D27)

```toml
http = "1.2"   # the crate nikaia_http on crates.io, resolved by Cargo
```

### Option B — crates.io for the generated Rust, Git for the sources

crates.io carries the lowered Rust with the ledger and the proofs, no `.nika`;
the registry points at the author's Git for the sources, and crates.io serves
as the mirror.

### Option C — a registry server of Nikaia's own, with upload

### Option D — a Git index fed by pull requests, sources from Git, a canonical archive, mirrors anyone runs

```toml
http = "1.2"   # resolved against the Nikaia index, fetched from a mirror or from Git
```

For resolution under D, two sub-options: **D-min**, Minimal Version Selection;
**D-new**, the newest compatible version.

### Weighed

| | D1 the special case pays, not the common one | D2 the compiler works, not the developer | D3 no cost for the common case | D4 consistent with itself | If it is wrong |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A** | Every package pays the prefix and the stub | Cargo resolves without the ledger | Nothing to run | A Nikaia package is a crate that is not Rust | Packages published until then move; the community's objection stands meanwhile |
| **B** | A consumer without the sources cannot check the ledger (ADR-100 D3-D4); build options are frozen at publication; generated Rust ties a package to one `std` version; the cross-package analysis stops | The author builds for every consumer | A second artifact per version | Two ways to consume one package | A forged ledger is a data race at the consumer with no message |
| **C** | — | — | A server and an account system to pay for and run | — | The ecosystem stops when the server stops |
| **D** | A package's first registration pays a waiting period, and a review where it reaches much (D18); a mirror pays a sync | Ownership, semver and duplication are derived, not declared | No server; GitHub and Codeberg free tiers | One way: the sources, always | Index and mirrors are files and move with a `mirror sync`; the checks are a tool any caller runs |

Between **D-min** and **D-new**: MVS is simple and tests the lower bounds, but
does not bring fixes on its own and is not what a developer expects. Its
argument "no SAT solver needed" does not hold here: Nikaia has one
([ADR-270](adr-270.md) D24). The risks of D-new — a break that calls itself
compatible, a poisoned release flowing in at once, untested lower bounds — are
each answered below (D7-D9). D2 decides for D-new.

## 4. Decision

Option D with D-new.

A lost because it keeps Nikaia sources on crates.io, gives no name space and
leaves resolution to a tool that cannot read the ledger. B lost because a
consumer without the sources cannot check the ledger, which turns a lying
ledger into an unreported data race (ADR-010 D1's polarity); it also freezes
the consumer's build options and couples a package to one `std`. C lost
because it is paid infrastructure and a single point the ecosystem would stop
at.

### D1 — The registry is a Git repository with one file per package.

The index repository holds one file per package, under directories named by
the first letters of its name. For each version the file records: the
version; the Git URL of the source repository; the commit; the content hash
(D4); the direct dependencies with their ranges; the lowest Nikaia version the
package builds with; the licence and a one-line description; whether the
version is yanked or removed (D15); and, per dependency, whether it is public
(D17), and the fingerprint of the key that signed it. The head of the file
names the owners, as GitHub accounts (D5). A client reads only the files it
needs, one by one over HTTP from the registry's subdomain (D13); it never
clones the whole index.

**The format of the file** is TOML, as `nikaia.toml` is, so that an
entry can be written by hand (D2) and read in a review. It is one table
`[package]`, the head, and one `[[version]]` table for each version:

```toml
[package]
name = "base85n"
owners = ["ada", "grace"]

[[version]]
version = "0.1.0"
repository = "https://github.com/ada/base85n"
commit = "3f0c9a5be1d27448a6c0f1e2d3b4a5968778695a"
hash = "sha256:nkpkg1:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"
nikaia = "0.0.1800"
licence = "MIT"
description = "Base85 text for bytes"
dependencies = []
key = "SHA256:uNiVztksCsDhcc0u9e8BgrJXVGDg4LwJXRkhbzWq3kE"
state = { yanked = "reads past a short last group" }

[[version]]
version = "0.2.0"
repository = "https://github.com/ada/base85n"
subdir = "packages/base85n"
commit = "a94a8fe5ccb19ba61c4c0873d391e987982fbbd3"
hash = "sha256:nkpkg1:60303ae22b998861bce3b28f33eec1be758a213c86c93c076dbe9f558c11c752"
nikaia = "0.0.1823"
licence = "MIT"
description = "Base85 text for bytes"
dependencies = [{ name = "bytes_view", range = "^1.2", public = true }]
key = "SHA256:uNiVztksCsDhcc0u9e8BgrJXVGDg4LwJXRkhbzWq3kE"
```

| Table | Field | What it holds |
| :--- | :--- | :--- |
| `[package]` | `name` | the package's name, a lowercase identifier (D14) |
| | `owners` | the owners' GitHub accounts (D5), at least one |
| `[[version]]` | `version` | the version, in semver's spelling |
| | `repository` | the Git URL of the source repository |
| | `subdir` | the package's directory in it; left out where that is the root |
| | `commit` | the whole commit, 40 lowercase hexadecimal digits |
| | `hash` | the content hash (D4), `sha256:nkpkg1:` and 64 lowercase hexadecimal digits |
| | `nikaia` | the lowest Nikaia version the package builds with |
| | `licence` | the licence |
| | `description` | one line |
| | `dependencies` | the direct dependencies, each with its `name`, its `range` and whether it is `public` (D17); `[]` where there are none |
| | `key` | the fingerprint of the SSH key that signed the version (D5), as `ssh-keygen -l` prints it |
| | `state` | `{ yanked = "<reason>" }` or `{ removed = "<reason>" }` (D15); left out for a version that is neither |

Every field but `subdir` and `state` must be given, and a field this table does
not name is refused. The versions stand in strictly ascending semver order, so
none stands twice; a file has at least one, since a package is registered with
its first version. The tools write a file in one spelling, that of the example:
the fields in the table's order.

The file's path in the index repository is the first two characters of the
name as a directory, then `<name>.toml`: `ba/base85n.toml`. A name of one
character is its own directory: `x/x.toml`.

### D2 — A new version arrives by pull request, and the pull request carries metadata only.

Sources never enter the index. `nikaia publish` checks locally that the tree
is clean, the commit pushed, the tag signed, the build and the tests green and
the ledger unchanged under `--locked`, and opens the pull request through a
fork. An entry may be written by hand. No bot or service opens pull requests.

### D3 — The registry's CI builds from the pinned commit, checks, and keeps nothing but the metadata.

The CI checks out the named commit, builds it, runs its tests, computes the
content hash and compares it with the entry; when all holds it merges. A run in
the author's repository is not trusted: neither the runner nor the workflow
that ran can be known from outside.

Every check is a Nikaia tool, `nikaia registry check`, a `tools/*.nika`. The CI
is one caller of it; when GitHub Actions goes away, another CI or a maintainer
by hand runs the same tool.

Foreign code runs only in a workflow without secrets and without write
permission, triggered by `pull_request`, never `pull_request_target`; a
separate workflow, from the default branch, computes every check that runs no
foreign code again itself, takes from the untrusted run only that build and
tests passed, and merges exactly the commit it checked. A package has no build
script ([ADR-324](adr-324.md)), which narrows what building it can do; its
tests still run foreign code.

### D4 — A package is hashed as a canonical archive, and the archive is the byte stream the hash is taken over.

The format is `nkpkg`, version 1. Paths are relative, UTF-8 in NFC, and sorted
strictly ascending by bytes, so no path appears twice. Two paths that differ
only in case are refused, because a case-insensitive file system makes them
one file. Every field — path, mode, content — is preceded by its length as an
unsigned 64-bit big-endian number: a fixed width has one spelling per length.
The archive begins with the number of its entries, in the same encoding, and
ends after the last one; a byte after it is refused. The mode says only
whether a file is executable. Symlinks, absolute paths, `..`, empty
directories and anything outside the package are refused. The package is
`nikaia.toml`, `src/`, `nikaia.contracts`, `nikaia.proofs`, the tests and the
licence.

The hash is SHA-256 over the uncompressed archive, written with its algorithm
and format: `sha256:nkpkg1:<hex>`. The length prefixes make it impossible for
two different trees to give one byte stream; length extension does not apply,
since no secret is hashed; the prefix lets the algorithm change later.

The bytes that are hashed are the bytes that are unpacked. A client hashes
what it fetched, compares, and unpacks exactly those bytes from memory with the
one strict reader of the format; it never reads the file again, and no second,
more lenient reader exists. The reader enforces limits on the total size, the
size of one file, the number of files and the length of a path, and stops a
`.zst` decompression as soon as one is passed. The hash is never shortened: the
index, the lockfile and a mirror's file names carry all 64 hexadecimal digits.

The Git commit is recorded as where to fetch from, not as what is checked:
what is checked is the content hash, not Git's SHA-1.

### D5 — Ownership is a list of GitHub accounts; a version is signed with an SSH key GitHub lists for its owner, and the index is signed by the registry.

Nikaia keeps **no accounts and no key management of its own**. An account of its own would have to be trusted more than GitHub
and could not be kept safer than GitHub; and a key the registry keeps for an
author leaves the author locked out the day the key is lost.

**Owners** are GitHub accounts. At a package's first registration
`nikaia.toml` in the registered commit names them; only someone with write
access to the repository can put them there. From then on the list in the
index counts, not the one in the repository. The pull request for a version
must come from one of the owners.

**A version is signed with an SSH key.** `nikaia publish` signs the version's
tag with the author's SSH key (Git's SSH signing). The CI fetches the public
keys GitHub lists for the pull request's author, the signing keys and the
authentication keys, and checks the tag against them. A key that is lost or
replaced is replaced at GitHub, as the author would anyway; the registry
learns of it at the next check.

**A new key waits.** The index records the fingerprint of the key that signed
each version. A version signed with a key already recorded for one of its
owners is merged when every check is green. A version signed with a key not
yet recorded is held for a waiting period of 72 hours during which the owners
are told, unless the change is signed once with a key already recorded; then
the new key counts at once. 72 hours span a weekend.
Whoever takes over a GitHub account and adds a key of their own there does
not get a version through before the owners have heard of it.

**The registry signs the index.** The workflow that merges (D3) signs each
commit of the index with the registry's own key, held only by that workflow.
A client accepts an index commit only with that signature; it checks one key,
not one per author. The authors' signatures stay in the index, for whoever
wants to check them too. The registry's public key, as one line of an
`allowed_signers` file:

```
registry@packages.nikaia-lang.org ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIGZHz6Ttoki6ugx2QoxjWjJV1emMFkRXP1IqA1F7mMcl
```

**The index may carry more than one signature of the registry.** It starts
with one: Git's SSH signature of each merge, made with
an Ed25519 key of its own that is used for nothing else, so Git and GitHub can
check it. Ed25519 does not hold against a quantum computer. So two more may be
added later, ML-DSA (FIPS 204) and SLH-DSA (FIPS 205), which rest on different
assumptions, a lattice problem and a hash function. Each signature names its
scheme and has a key of its own, never one derived from another's, so that
each key can be held by a different party. A signature added later is made
over a SHA-256 hash of the index's files, not over Git's commit id, which is
SHA-1. Which signatures a client asks for is the client's rule, and it asks
for every one of them: a scheme that is added makes a forgery harder and none
easier. Where the added signatures are kept, and who holds which key, is
decided when the first of them is added.

A **new package and a change of owner** wait out the same period, with the
current owners told, and D18 says which of them a person reviews. A new
version of a known package is merged automatically when every check is green,
but for the versions D18 names.

**A review is an approving review on GitHub.** The index repository's `reviewers.toml` names the reviewers' GitHub accounts, and the
list on `main` counts, never the one a pull request brings. A pull request
that needs a review is accepted when a listed account has approved exactly the
commit that would be merged. A later commit needs a new approval; a reviewer's
newest approval or request for changes counts, a dismissed one does not, and
nobody approves a pull request of their own. `nikaia registry check` reads the
reviews and decides; the workflow that merges then signs as for any other
version, so no one merges by hand and the key stays where it is. An approval
stands in for the human and for nothing else: every check must still be green,
and a new package or a change of owner still waits out its 72 hours.

### D6 — Resolution takes the newest compatible version, and the result is defined, not the search.

Resolution is a SAT problem: a package at a version is a variable, a dependency
and an exclusion are clauses. It is solved with the logic package of
[ADR-270](adr-270.md) D24.

Since the solver's search need not be deterministic (ADR-270 D4), the
**result** is fixed: the lexicographic optimum, which for the packages in a
fixed order — direct dependencies first, then by name — takes for each the
highest version that still admits a solution. Two machines write the same
lockfile.

When the set is unsolvable, an explanation layer turns the solver's
certificate (ADR-270 D5) into sentences in the manner of PubGrub: "`a 2.x`
needs `http >= 2`; `b 1.x` needs `http < 2`."

### D7 — The lockfile pins, and a new version must first have waited.

`nikaia.lock` records for every package its version, commit and content hash.
Only `nikaia add` and `nikaia update` resolve; a build never does.

At resolution a version counts only once it has stood in the index for a
cooling period; a switch skips the period for a security fix. `nikaia update`
shows, for every dependency it changes, the difference in its ledger: what
newly throws, what newly may pause, which locks it newly takes.

### D8 — The registry's CI checks semver from the public API and the ledger.

A patch or minor version is refused when it breaks the one before: a public
item removed, a signature changed incompatibly, a `sync` lost, a member added
to `throws`, a `touches` or `locks` entry changed so that a caller that
believed the old one is wrong. A major version may do anything.

The largest risk of taking the newest version — a break that calls itself
compatible — is thereby checked by a machine, not promised.

### D9 — The lower bounds are tested.

`nikaia test --minimal-versions` resolves to the lowest allowed versions and
tests with them. The registry's CI runs it once for every new version.

### D10 — The client fetches from mirrors and else from Git, always checks the hash, and Cargo resolves no Nikaia package.

The client tries the configured mirrors in order (D11), then the author's
repository, from which it fetches only the pinned commit by partial clone and
shallow fetch. What it fetched counts only when the content hash matches; it
then sits in the local cache.

The generated `Cargo.toml` names every Nikaia package by `path` only. Cargo
builds; it never sees where a Nikaia package came from.

The `path` and `git` arms of `nikaia.toml` stay; `git` is fetched by Nikaia,
not by Cargo. A Rust crate (`type = "rust"`) still comes through Cargo from
crates.io: that is Rust's ecosystem, not Nikaia's.

**The `git` arm.** `git` names the repository, `rev` the whole commit (40 hexadecimal
digits; `tag` and `branch` are refused, since either can be moved after the
fact), and `subdir` the package's directory inside the repository (relative,
no `..`; absent, the root). Nikaia fetches that one commit, shallow, with
`git` as a process and no hook run, into the user cache, and reads the
package from there as one by `path`; a commit already in the cache is not
fetched again. `nikaia.lock` pins the URL, the commit and the content hash of
D4, taken over the files Git tracks at that commit under `subdir`; a later
build whose files give another hash for the same URL and commit stops with
both hashes. The hash is written as D4 says, `sha256:nkpkg1:` with 64
lowercase hexadecimal digits; D4's mode field is one byte, 1 for an executable
file and 0 otherwise, until its final form is decided (§6).

### D11 — A mirror is a format, not a server.

A mirror is a directory of fixed layout, `v1/sha256/<hash>.nkpkg`, optionally
compressed as `.nkpkg.zst`. A file's name is its hash: whoever downloads it
hashes it and compares. A mirror is therefore not trusted — it can serve or
fail to serve, never substitute. Any static file host will do: release assets
on GitHub or Codeberg, a bucket, a university's or a company's web server, a
local directory.

The tools, each a `tools/*.nika`:

* `nikaia mirror sync <target>` builds or updates a mirror, for the whole index
  or, with `--project`, for one project's dependencies. A file never changes,
  so a sync only adds and may be repeated at will.
* `nikaia mirror serve` is a small HTTP server for a local network or a
  company.
* `nikaia vendor` puts the archives of every dependency into the project.

A client reads its mirrors from the user's configuration or from
`NIKAIA_MIRRORS`. A private registry is a second index repository with its own
mirror, served by the same tools.

### D12 — The foundation runs one mirror, the community others, and none is the only one.

After every merge the registry's CI feeds the foundation's mirror with
`nikaia mirror sync`, in two places: the release assets of a mirror repository
on GitHub and on Codeberg. A service with a free tier may be a further mirror,
never the only one.

The index keeps a list of public mirrors; a mirror is added by pull request,
and the registry's CI checks regularly that each is complete and reachable.

For the long term, the registry's CI asks Software Heritage to archive the
source repository at every registration.

### D13 — The registry has its own subdomain, `packages.nikaia-lang.org`, static, with Pagefind for search.

The registry is published on a subdomain of its own, not under the website: `packages.nikaia-lang.org`. It is built by the index
repository's workflow on every merge, so a new version is visible within
minutes, without waiting for the website's deploy, and the registry can move
host without the website.

The subdomain serves two things, both static files:

* **The index**, the files of D1, under `/index/`. A client reads the index
  from there; when the index repository moves off GitHub, the address does
  not change and no client needs a new configuration.
* **The pages**: a `tools/*.nika` writes one page per package under
  `/<name>/` from the index: description, versions, licence, repository, the
  owners, the public surface from the ledger, the mirrors. Pagefind indexes
  the pages, and search runs in the browser as WebAssembly, with filters such
  as licence.

There is no search server, and the subdomain runs on any static host.
A static host lists no directory, so `/index/packages.toml` names every
package with its description and the newest version offered, and `nikaia
search` on the command line reads that one file, or the index files where it
is given a checkout. The website links to the subdomain.

### D14 — Names.

A package's name is a lowercase identifier, because it is the name a `use`
writes. `std` and the names of the official packages
([ADR-338](adr-338.md)) are reserved. A new name very close to an existing
one — one typo away, or with confusable characters — is not refused but put
to a human review.

### D15 — Yanking and removing.

A **yanked** version is marked in the index: existing lockfiles keep building,
a new resolution skips it. A version is **removed** only for malicious code or
a legal reason: it is deleted from the foundation's mirrors and listed as
removed, and a lockfile that pins it fails loudly with the reason, not quietly.

### D16 — Who wants to reach Rust users publishes the generated Rust to crates.io themselves.

An author who offers a library to Rust users publishes the lowered code as a
Rust library ([ADR-393](adr-393.md)). That is the author's choice for a Rust
audience; the registry neither requires nor reads it.

### D17 — Two versions of one package may stand side by side where they cannot meet.

1. **One version is preferred.** The resolver first looks for a solution with
   exactly one version of each package; a duplicate is the way out of a
   conflict, not the normal case.
2. **A dependency is public** where its types or traits appear in the
   package's public surface: a `pub` signature, a `pub` field, an `impl` of a
   foreign trait. The compiler derives it and records it in the ledger; no
   author declares it.
3. **The condition:** two versions of one package may be in one graph when no
   point of the graph reaches both through public edges. In the SAT problem a
   public edge is a clause "the same version"; a private one is not. Two
   versions are two directories, hence two crates with distinct types
   ([ADR-286](adr-286.md) D19), and a transitive package cannot be named
   (ADR-286 D21), so where the condition holds nothing can confuse them.
4. **A package with global state** declares `single = true` in `nikaia.toml`
   and is never duplicated.
5. **A duplicate is visible:** `nikaia build` notes it with both paths through
   the graph, and the lockfile lists both versions. Two copies cost binary
   size and build time; nobody is to miss them.
6. **A conflict that stays unsolvable**, because two versions would meet
   through public edges, is reported at the point where they would meet: "`a`
   hands out `http::Request` of 1.2; `b` takes `http::Request` of 1.5."

Two major versions side by side are a case of this rule, not a separate one.

### D18 — A review is the exception: the registry derives what a package reaches and how much of it is proved, and a person looks only where that is much or grows.

Not every new package and not every change of owner gets a human review: with
thousands of authors no group of reviewers reads every new package.

**The registry's CI works out a value for each version**, from the sources it
builds (D3), never from what the entry says:

* what the package's `pub` functions reach, as the ledger's `touches` says:
  nothing, the clock and the environment, files, sockets, processes;
* whether it opens a boundary to C or takes in foreign code;
* which keys its `[allow]` table holds, each a check the package asks to be
  let off ([ADR-raw-sinks-1](adr-raw-sinks-1.md) D4);
* how many of its checks are not proved, and whether a `pub` function can
  panic.

**Examples lower it.** A package describes a function by examples, and an
example is a `test` block ([ADR-testing-v1](adr-testing-v1.md) D1). For each one the
build records its outcome and the `pub` functions it calls
([ADR-testing-v1](adr-testing-v1.md) D18). An example with
parameters that the prover proved holds for every value of them; it lowers
the value most. One that was sampled, or that has no parameters and ran its
one case, lowers it less. The value falls with the share of `pub` functions
such examples call. A missing example does not raise the value: an example
that is missing claims nothing false.

**What a person still decides:**

* a **new package** whose value is above the limit, or whose name is close to
  an existing one (D14). Every other new package is merged when its checks are
  green and its 72 hours have passed;
* a **new version** that reaches a kind of thing no earlier version of the
  package reached, needs a new `[allow]` key, or is the first to open a
  boundary to C. Every other version is merged as before;
* a **change of owner** that no current owner asked for. One that comes in a
  pull request of a current owner waits its 72 hours and is merged;
* a version that is **removed** (D15). An owner yanks a version of their own
  without a review.

**The index records the value and what it was worked out from**, for each
version. The package's page (D13) shows both, and shows the examples as the
package's description, each with its outcome: proved for all values, sampled,
or run for one case.

**A model may read what the compiler cannot** (decided, not built): whether a
name imitates another, whether the description fits the examples, whether the
code hides what it does. It can only raise a version's value, never lower it,
because the author of the package writes the text it reads.

### D19 — The foundation's own packages come from `main` of the Nikaia repository, with no pull request.

The names of the official packages are reserved (D14) and
come from `Nikaia-Foundation/Nikaia` alone. The registry's daily workflow
reads that repository's `main`; where an official package there, or `std`
([ADR-std-package-v1](adr-std-package-v1.md) D5), has a version
the index does not hold, it builds and checks it as any other (D3), writes the
entry and signs the merge (D5). That the commit is on `main` stands in place
of the author's signature and of the owners; there is no pull request, no
review and no waiting period.

### D20 — A version's step is checked against its ledgers.

For every package, `nikaia registry check` compares the ledger of the new
version with the ledger of the version before it, both built from their
sources (D3), and computes the step between them as
[ADR-std-package-v1](adr-std-package-v1.md) D2 says: breaking, minor or patch.
A version whose number takes a smaller step than the one computed is refused,
and the refusal names the entries of the ledger that make the step what it is.
A step larger than needed is allowed: an author may call a version minor that
only changed bodies.

D8 says what a patch or a minor version may not do to a caller. D20 adds the
other half, that a name added is at least a minor step, and puts both on one
computation over the two ledgers. Which number a breaking step raises is the
major for a package (D8), and for `std` the one
[ADR-std-package-v1](adr-std-package-v1.md) D1 names.

**Why.** Taking the newest compatible version (D6) trusts the version number.
A number the registry held against two ledgers says at least how large the
step is; one an author chose alone is a promise. The check adds no build: the
registry has both versions' ledgers for D8. **Rejected:** refusing a step that is
larger than needed (an author who announces a break that the ledger does not
show harms nobody, and a behaviour the ledger does not state may have
changed).

## 5. Consequences

* Nikaia has a name space of its own, and crates.io carries no Nikaia sources;
  the squatting of `nikaia_<name>` stops mattering.
* A package is always built from its sources, with the consumer's options, the
  full analysis and `--locked`: [ADR-100](adr-100.md) holds without
  exception.
* Resolution through Cargo ([ADR-286](adr-286.md) D24) is gone: the generated
  `Cargo.toml` names Nikaia packages by path only. Part III 13.3 is rewritten,
  and `nikaia.lock` gains the commit and the content hash per package.
* To be built, all in Nikaia: the archive format and its hash; the resolver on
  the logic package with its explanation layer and the public-edge rule; the
  fetch from mirrors and Git; the semver check over API and ledger; the
  derivation of public dependencies; `nikaia publish`, `registry check`,
  `mirror sync`, `mirror serve`, `vendor`, `search`; the generator of the
  package pages.
* The running cost is nothing. What it rests on is GitHub for the index and the
  CI and GitHub or Codeberg for the mirrors, each replaceable without changing
  the logic, because every check is a tool and every mirror is files.
* Nikaia keeps no accounts and no keys of authors: a lost key is replaced at
  GitHub. A hijacked GitHub account cannot change a version already
  registered; a version signed with a key it added waits, and the owners are
  told; if it gets through anyway, the cooling period and the ledger
  difference slow it down. The registry's own key is the one key the
  foundation keeps.
* The compiler itself is still published to crates.io ([ADR-336](adr-336.md)
  D2); its packages are not. #551 changes accordingly.
* A version number says at least how large the step from the version before
  it is, for every package and for `std`, because the registry refuses a
  smaller one (D20).

## 6. What this does not decide

* The length of the cooling period, and who may use the switch that skips it.
* A transparency log or TUF metadata for the index itself; until then the
  client accepts only fast-forwards of the index.
* How a private registry authenticates access.
* How the owners are told of a new key (D5), and how the registry's own key
  is replaced and announced to clients.
* Where a signature of the registry beside Git's is kept, and who holds its
  key (D5).
* How much each fact counts in D18's value and where its limit lies: they are
  set once the value has been worked out for the packages of the Nikaia
  repository.
* Which compression a mirror may offer besides zstd, the values of D4's
  limits on archive size, file size, file count and path length, and the final
  form of D4's mode field (D10 says what it is until then).
* Who keeps the registry: its maintainers, its reviewers, who decides a
  removal.
* Whether the index later moves off GitHub, and where.
* Which static host serves `packages.nikaia-lang.org`.
* Whether the compiler can recognise global state itself, so that D17's
  `single = true` is derived instead of declared.
* Whether a package other than `std` whose version is `0.y.z` may break with
  a change of `y`; D8 and D20 ask the major of every package but `std`.
* How versions enter the names of the generated crates (`nikaia_http_1_2`):
  the emitter's business, never a name an author writes.
