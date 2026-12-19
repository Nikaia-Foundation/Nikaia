# ADR-toolchain-package-reach-v1: A package names a lowered package it depends on through its ledger, without lowering it again

**Status:** Accepted
**Date:** 2026-12-19
**Answers:** How does the Nikaia in `crates/nikaia/src` (ADR-294 D23) name
the Nikaia of the compiler package (`ast::Program`, `contracts_core::...`)
without lowering all of it into its own `lowered/` a second time? Met in Block
move B0 (#4182).
**Supersedes / Related:**
* [ADR-294](adr-294.md) D23: the moved slice lives in `crates/nikaia` and
  calls what is left plainly; Nikaia behind a host moves next to its
  implementer, which assumes this reach.
* [ADR-rust-boundary-1](adr-rust-boundary-1.md) D24-D26: a package's own
  Rust is reached by a plain call, described in `crate.contracts`. This
  record adds the other neighbour: a package whose Nikaia is already lowered
  into a Rust crate.

## 1. Question

Today a `[dependencies]` entry lowers the dependency's sources into the
dependent's output (286 compiler files into `crates/nikaia/src/lowered/`),
and a `crate.contracts` entry would describe Nikaia as opaque Rust and lose
its ledger contract. Both are wrong: the compiler's Nikaia is already lowered
into the `nikaia_compiler` crate, and its ledger already says what each name
promises.

## 2. Decision

### D1 — A dependency may be marked as lowered elsewhere

In a manifest, `[dependencies] compiler = { path = "../nikaia-compiler/src",
crate = "nikaia_compiler" }` names a package whose lowered Rust is the Cargo
crate `nikaia_compiler`, which the dependent's Cargo build already links.

### D2 — Its names are read from its ledger

The checker reads that package's ledger (as for any dependency) and resolves
`compiler.ast.Program`, or `ast.Program` where `use compiler.ast` brings it
in, with the ledger's contracts.

### D3 — Lowered as a path into that crate

A use lowers to `nikaia_compiler::ast::Program`; the dependency's sources are
not lowered again. `lower-std` lowers the dependency first (it does already,
toolchain order), so its ledger is current.

### D4 — Without `crate`, a dependency is lowered into the dependent as today

## 3. Consequences

Block moves B0-B7 (#4182-#4189) call the compiler package's Nikaia directly,
and the Nikaia that sits in `nikaia-compiler` behind a host can move to
`crates/nikaia` and be called from both sides through this reach.

Built by #4199.

## 4. What this does not decide

Publishing lowered packages outside the toolchain (crates.io); a version
check between ledger and crate beyond the toolchain's own digest.
