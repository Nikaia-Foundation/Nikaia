1. **Most cost:** bootstrap cycles. `lower-std` compiles `std` before it re-lowers the runtime. So each change to a Rust function that runtime Nikaia calls (new `net_*` functions, `pending_error`'s parameters) needed a round with the old `net.rs` or the old signature first. That was about four extra 10-minute cycles. Test (a) as written also cost several runs before I found the sandbox refuses `10.255.255.1` at once.
2. **Looked up:**
   - `nikaia-std` denies `unsafe`, so `libc` needs a new `crates/unsafe/` crate.
   - `net` sits behind `async-io`, and the build-time bundle builds without it.
   - Runtime functions are reached as `crate::runtime::<name>`, in one flat namespace.
   - A `Vec` in a contract is `block::List` in Rust.
   - Runtime tests run with `nikaia test --std`.
   - A `spawn` shape and a `const` item don't exist; I had to find what does.
3. **Checks:** clippy, pre-push, Miri, the `net` filters in both settings, `test --std`, and callgrind before and after were all useful. Wasted: the fails-before run through `nikaia test` with `NIKAIA_SYSROOT` (it passed on HEAD, misleading), the first clippy round, and the `http` package test run (it has no tests).
4. **One change to builder.md:** a line saying "a Rust signature change that runtime `.nika` calls needs a `lower-std` with the old signature first; plan it", and "fails-before for a std change: use `nikaia run`, not `nikaia test`".
5. **What the issue lacked:**
   - `broke I5`: probe (a) was never run; `10.255.255.1:9` is refused at once here.
   - `broke I5`: test (c) assumes IPv6 loopback, which the driver's host lacks.
   - `rules-gap`: step 5 assumes Windows readiness exists in `rt`; `rt::io::waiting` is AsFd-only.
   - `knowledge: Lowering | runtime/*.nika is lowered unconditionally, so anything it names must exist without the async-io feature (the build-time bundle).`
6. **Traps the next builder will meet:**
   - `Fact: Core | lower-std compiles std (lowering packages/logic) before re-lowering the runtime, so a changed Rust signature called from runtime .nika needs one lower-std with the old signature first.`
   - `Fact: Core | nikaia test ignores NIKAIA_SYSROOT for a fails-before run on std changes; use nikaia run on the file instead.`
   - `Fact: Core | this sandbox has no IPv6 and refuses connects to unroutable addresses at once (ECONNREFUSED, 0 ms); a waiting connect needs a full-backlog loopback listener.`
7. **For the next builder in this area:**
   - `Fact: Network (new) | std::net is crates/nikaia-std/src/net.rs over src/net_raw.rs over crates/unsafe/sockets; the Nikaia half is src/runtime/net.nika (b4831e6a8, 2026-12-19).`
   - `Fact: Network (new) | 2,000 loopback connect/accept/peer_addr, opt-level 3, user-pool 1, callgrind: 2,550,052 Ir at 12390caa5 -> 10,979,873 at b4831e6a8; peer_addr 85 -> 97 Ir/call (2026-12-19).`
