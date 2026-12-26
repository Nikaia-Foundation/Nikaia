# A library for a web page

This page builds a library that a web page calls: a checker for VCF files, the
text format of genetic variants. A person drops a file onto the page, the page
reads it in the browser and hands it to the checker in pieces, and the checker
says what it counted. The file never leaves the person's machine, and it may
be larger than the memory a WebAssembly module can have.

The rules are in [ADR-284](../docs/specification/adr/adr-284.md), the library
boundary. The test `tests/compiler/tests/wasm_library_reads_a_file_in_chunks.nika`
builds the same checker and feeds it from Node.

## The project of a WebAssembly library

The manifest names the target and the artifact. A library has no `main`:

```toml
[package]
name = "vcfcheck"
version = "0.1.0"

[build]
target = "wasm32-unknown"
artifact = "c-library"
```

`nikaia build` then writes three files to `target/nikaia/c-library/`:
`vcfcheck.wasm`, the module; `vcfcheck.js`, an ES module that loads it and
turns each `pub extern` function into a JavaScript one; and `vcfcheck.d.ts`,
their types. The build needs Rust's `wasm32-unknown-unknown` target
(`rustup target add wasm32-unknown-unknown`).

## A checker that is fed a file in chunks

A page reads a dropped file as a stream of chunks, and a chunk ends wherever
the browser cut it, often in the middle of a line. So the checker is an object
the page keeps while it reads: it counts each line a chunk finishes and keeps
the unfinished rest until the next chunk arrives.

```nika
use std::bytes

/// What the checker counts: header lines, records, and records with fewer
/// than the five columns every VCF record has.
pub struct Counts {
    headers: i64,
    records: i64,
    short: i64,
}

impl Counts {
    /// Counts one line, given without its newline.
    fn line(ref mut self, line: Bytes) sync {
        if line.len() == 0 {
            return
        }
        if line[0] == '#' {
            self.headers += 1
            return
        }
        self.records += 1
        if line.find_all(bytes::ByteSet(['\t'])).count() < 4 {
            self.short += 1
        }
    }
}

/// The reader a page holds while it feeds a file in.
pub struct Stats {
    tail: Vec[u8],
    counts: Counts,
}

impl Stats {
    pub extern fn new() -> Stats sync {
        return Stats { tail: [], counts: Counts { headers: 0, records: 0, short: 0 } }
    }

    /// Counts each line the chunk ends and keeps the rest for the next one.
    pub extern fn feed(ref mut self, chunk: Bytes) sync {
        let mut start = 0
        for end in chunk.find_all(bytes::ByteSet(['\n']); scan: bytes::Scan::AfterHit) {
            if self.tail.is_empty() {
                self.counts.line(chunk[start..<end])
            } else {
                self.tail.extend(chunk[start..<end])
                let line = Bytes(self.tail)
                self.tail = []
                self.counts.line(line)
            }
            start = end + 1
        }
        self.tail.extend(chunk[start..<chunk.len()])
    }

    /// Counts the last line, if no newline ended it, and says what it counted.
    pub extern fn report(ref mut self) -> String sync {
        if !self.tail.is_empty() {
            let line = Bytes(self.tail)
            self.tail = []
            self.counts.line(line)
        }
        let counted = f"{self.counts.headers} header lines, {self.counts.records} records"
        return f"{counted}, {self.counts.short} short"
    }
}
```

`Stats` is a `pub struct` with `extern` methods, so it crosses to JavaScript
as a class: `new` is its constructor, and `feed` and `report` are its methods.
A struct that crosses this way has to be declared in `src/main.nika`, the
library's entry file. `Counts` has no `extern` method, so it stays inside the
module.

`feed` finds every newline of the chunk with `find_all`. A line that started
in an earlier chunk is joined to its `tail` first; a line that lies wholly
inside the chunk is counted where it is, without a copy. What follows the last
newline waits in `tail`. `report` counts that rest as the last line, since a
file need not end with a newline.

The module holds one unfinished line at a time, never the file. A file of
several gigabytes goes through it in the chunks the browser reads.

## Feeding a dropped file from the page

The page loads the module once, then makes a `Stats` for each file. `file.stream()`
gives the file's bytes as a stream, and its reader hands them over one
`Uint8Array` at a time:

```js
import * as vcfcheck from './vcfcheck.js';

await vcfcheck.load(fetch('vcfcheck.wasm'));

const drop = document.querySelector('#drop');
drop.addEventListener('dragover', (event) => event.preventDefault());
drop.addEventListener('drop', async (event) => {
  event.preventDefault();
  const file = event.dataTransfer.files[0];
  const stats = new vcfcheck.Stats();
  try {
    const reader = file.stream().getReader();
    for (;;) {
      const { done, value } = await reader.read();
      if (done) break;
      stats.feed(value);
    }
    drop.textContent = stats.report();
  } finally {
    stats.close();
  }
});
```

Each `feed` returns before the next chunk is read, so the page asks for data
only as fast as the checker counts it. `close` frees the `Stats` inside the
module; a `Stats` the page forgets is freed when JavaScript collects it, but
not at a time the page chooses.

Fed a file of two header lines and 200,000 records, a ninth of them short, it
prints:

```text
2 header lines, 200000 records, 22222 short
```

The `.js` file copies each chunk into the module's memory. Text and bytes
cross as `string` and `Uint8Array`, an `i64` as a `number` where it fits
exactly, and a failure as a thrown `Error` whose `code` names it.

## The same checker as a program

The counting does not depend on where the bytes come from. A program on the
command line reads the same file from standard input with
`io::byte_lines()`, one line at a time. A function written for the library
keeps its `extern`, though, and a program is refused for it:

```nika
use std::io

pub struct Tally {
    lines: i64,
}

impl Tally {
    pub extern fn count(ref mut self, line: Bytes) sync {
        self.lines += 1
    }
}

fn main() throws {
    let mut tally = Tally { lines: 0 }
    for line in io::byte_lines() {
        tally.count(line.bytes)
    }
    println(tally.lines)
}
```

```text
error[NK1238]: `count` is an entry point, and this build makes no library.
  --> src/main.nika:8:5
   |
 8 |     pub extern fn count(ref mut self, line: Bytes) sync {
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: Only a build with `artifact = "c-library"` in `[build]` exports its `extern` functions, as a shared and a static library and a header.
   = help: Set `artifact = "c-library"` in `[build]`, or leave out `extern`: `count` is an ordinary function without it.
1 type error
```

`extern` makes a function an entry point of a library: something a caller
outside Nikaia calls. A program has one entry point, `main`, so the compiler
asks for one of the two. Here the program is meant, and the fix is to leave out
`extern`: `count` is then an ordinary method. A project that wants both keeps
the counting in a file without `extern`, such as `Counts` above, and puts the
`extern` handle only in the library's `src/main.nika`.

In the browser the page owns the file, so the page does the reading and hands
the bytes in, and the library does the counting.

## Where next

* [Getting started](getting-started.md): the project, `nikaia build`, and the
  machines a program is built for.
* [ADR-284](../docs/specification/adr/adr-284.md): the library boundary, its
  handles, and what crosses it.
