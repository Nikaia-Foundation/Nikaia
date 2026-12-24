;; The WebAssembly host of a benches/wasm library (#4750), a WASI command:
;; standard input in chunks of 64 KiB into `feed`, then what `report` says to
;; standard output, as `driver.c` does natively. It works in the library's
;; own memory, in room it takes from `bench_alloc`: one block of the chunk
;; and 16 bytes behind it, a WASI buffer (address, length), the count WASI
;; or `report` writes, and the handle.
(module
  (import "wasi_snapshot_preview1" "fd_read"
    (func $fd_read (param i32 i32 i32 i32) (result i32)))
  (import "wasi_snapshot_preview1" "fd_write"
    (func $fd_write (param i32 i32 i32 i32) (result i32)))
  (import "bench" "memory" (memory 0))
  (import "bench" "bench_init" (func $init (result i32)))
  (import "bench" "bench_alloc" (func $alloc (param i32 i32) (result i32)))
  (import "bench" "bench_Bench_new" (func $new (param i32) (result i32)))
  (import "bench" "bench_Bench_feed" (func $feed (param i32 i32 i32) (result i32)))
  (import "bench" "bench_Bench_report" (func $report (param i32 i32 i32 i32) (result i32)))
  (export "memory" (memory 0))

  (func $ok (param $status i32)
    (if (local.get $status) (then (unreachable))))

  (func (export "_start")
    (local $room i32) (local $io i32) (local $n i32)
    (call $ok (call $init))
    (local.set $room (call $alloc (i32.const 65552) (i32.const 8)))
    (call $ok (i32.eqz (local.get $room)))
    (local.set $io (i32.add (local.get $room) (i32.const 65536)))
    (call $ok (call $new (i32.add (local.get $io) (i32.const 12))))
    (i32.store (local.get $io) (local.get $room))
    (block $end
      (loop $more
        (i32.store offset=4 (local.get $io) (i32.const 65536))
        (call $ok (call $fd_read (i32.const 0) (local.get $io) (i32.const 1)
          (i32.add (local.get $io) (i32.const 8))))
        (local.set $n (i32.load offset=8 (local.get $io)))
        (br_if $end (i32.eqz (local.get $n)))
        (call $ok (call $feed (i32.load offset=12 (local.get $io))
          (local.get $room) (local.get $n)))
        (br $more)))
    (call $ok (call $report (i32.load offset=12 (local.get $io))
      (local.get $room) (i32.const 65536) (i32.add (local.get $io) (i32.const 8))))
    (i32.store offset=4 (local.get $io) (i32.load offset=8 (local.get $io)))
    (if (i32.load offset=4 (local.get $io))
      (then (call $ok (call $fd_write (i32.const 1) (local.get $io) (i32.const 1)
        (i32.add (local.get $io) (i32.const 8))))))))
