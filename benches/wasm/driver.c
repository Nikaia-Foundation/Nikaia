/* The native host of a benches/wasm library (#4750): standard input in
   chunks of 64 KiB into `feed`, then what `report` says to standard output.
   `driver.wat` does the same under a WebAssembly engine. */
#include <stddef.h>
#include <stdint.h>
#include <unistd.h>

#define CHUNK 65536

int bench_init(void);
uint8_t *bench_alloc(size_t size, size_t align);
int bench_Bench_new(void **out);
int bench_Bench_feed(void *b, const uint8_t *chunk, size_t len);
int bench_Bench_report(void *b, uint8_t *out, size_t cap, size_t *written);

static uint8_t room[CHUNK];

int main(void) {
    void *b;
    size_t written = 0;
    ssize_t n;
    if (bench_init() != 0 || bench_Bench_new(&b) != 0) return 1;
    while ((n = read(0, room, CHUNK)) > 0)
        if (bench_Bench_feed(b, room, (size_t)n) != 0) return 1;
    if (n < 0 || bench_Bench_report(b, room, CHUNK, &written) != 0) return 1;
    return write(1, room, written) == (ssize_t)written ? 0 : 1;
}
