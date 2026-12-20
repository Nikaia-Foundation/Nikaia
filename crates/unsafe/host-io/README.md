# host-io

On `wasm32-unknown`, a whole file read or written by the host, through one
import: `env.nikaia_io(id, kind, path_at, path_len, data_at, data_len,
flags)` (#4338, ADR-platform-layer-v1). On every other target the crate is
empty. `no_std`.

`kind` is 0 for a read and 1 for a write; `flags` holds a write's append
(bit 0) and create (bit 1), and from bit 8 up how many leading names of the
path are the root. The host copies the path and the bytes before the call
returns, does the work asynchronously and answers through the export
`<prefix>_io_done(id, status, at, len)`: status 0, or a WASI errno (44 not
found, 2 permission, 20 exists, any other a failure of its own). A read's
bytes come at `at`, in memory the host took with `<prefix>_alloc`; the
module owns them from then on.

The generated `.js` loader supplies the import over the origin private file
system (`navigator.storage.getDirectory()`, or the `storage` option of
`load`). `nikaia-std`'s `rt::hosted` keeps the table of the reads and
writes in flight; `fs.rs` checks the name against its root, by component,
before anything is asked. The import is plain, with no `#[no_mangle]`
export behind it, so the linker keeps it only in a module whose code reads
or writes a file.

Standard output and standard error go to the host through a second
import, `env.nikaia_write(stream, at, len)` (#4380): `stream` 1 for
standard output, 2 for standard error. It is synchronous, as
`console.log` is: the host decodes the bytes before it returns, and keeps
one pending line per stream. What is written when stays `nikaia-std`'s
buffer's (ADR-output-buffering-v1); the runtime reaches the import only
from its prints, so a module that never prints does not import it.

## Every `unsafe`, and why it is sound

| where | what | why it holds |
| :--- | :--- | :--- |
| `submit` | a call of the import `nikaia_io(...)` with two slices of the module's memory | both slices are live for the call; the host copies them out before it returns and writes nothing into the module's memory there |
| `write` | a call of the import `nikaia_write(stream, at, len)` with one slice of the module's memory | the slice is live for the call; the host reads it before it returns and writes nothing into the module's memory |

## Checks

The crate holds code only on `wasm32-unknown`, where neither the tests nor
Miri run; `scripts/check-unsafe-crates.sh` checks that it builds and lints
clean on the host. The import is exercised by
`tests/compiler/tests/wasm_library_reads_and_writes_a_file.nika`, which
builds a library for the target and runs it under node over an in-memory
storage.
