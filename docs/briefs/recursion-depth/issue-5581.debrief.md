Fact: Core | A library method's `mut self` is read from the ledger as `contract.mutates`, not as `self` in `signature.mutable`, so ask both (2026-12-27, 3e055216).
Fact: Core | `nikaia test` reports a program without a `.stdout` as ok, so write the `.stdout` before trusting a new test (2026-12-27, 3e055216).
