// The entry points `nikaia build` writes for `benches/wasm/nikaia/*/main.nika`
// (package `bench`, a handle `Bench` with `new`, `feed` and `report`), over a
// Rust type with the same three functions: `driver.c` and `driver.wat` run
// either library. Included by each member, which names its `Bench`.
use std::alloc::Layout;
use std::ptr::null_mut;
use std::slice::{from_raw_parts, from_raw_parts_mut};

#[no_mangle]
pub extern "C" fn bench_init() -> i32 {
    0
}

#[no_mangle]
pub unsafe extern "C" fn bench_alloc(size: usize, align: usize) -> *mut u8 {
    match Layout::from_size_align(size, align) {
        Ok(layout) if size > 0 => std::alloc::alloc(layout),
        _ => null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn bench_Bench_new(out: *mut *mut Bench) -> i32 {
    *out = Box::into_raw(Box::new(Bench::new()));
    0
}

#[no_mangle]
pub unsafe extern "C" fn bench_Bench_feed(b: *mut Bench, chunk: *const u8, len: usize) -> i32 {
    (*b).feed(from_raw_parts(chunk, len));
    0
}

#[no_mangle]
pub unsafe extern "C" fn bench_Bench_report(
    b: *mut Bench,
    out: *mut u8,
    cap: usize,
    written: *mut usize,
) -> i32 {
    let text = (*b).report();
    *written = text.len();
    if text.len() > cap {
        return -2;
    }
    from_raw_parts_mut(out, text.len()).copy_from_slice(text.as_bytes());
    0
}
