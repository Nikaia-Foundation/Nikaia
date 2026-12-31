### D7 - A large nullable field of a thrown type is held in a box.

(#5889, December 31, 2026, approved by the supervisor as a lowering; the
language is unchanged.)

1. **Which field.** A field written `T?` of a type that implements `Error`,
   where a `T` is known to take 64 bytes or more. It is lowered to
   `Boxed<Option<T>, true>`: one pointer, read, matched and built by D2 to D5
   as a field of a recursive type is.
2. **`null` costs no allocation.** The absent value is one constant of the
   program, as a variant without values is (D6).
3. **Everything else stays as written.** The error itself is a value, a field
   that is not nullable stays inline, and so does a `T` whose size is not known
   where the type is declared, or whose alignment is one byte (the constant's
   mark needs the lowest bit of the pointer).
4. **Why.** Every function a failure passes through moves the whole error, and
   every success is written into a result as large as the error. Counted with
   callgrind over a chain of eight calls, instructions a round:

   | size of `T` | fails, `null`: inline / box | fails, set: inline / box | succeeds: inline / box |
   | --- | --- | --- | --- |
   | 64 | 241 / 194 | 249 / 348 | 166 / 159 |
   | 128 | 319 / 194 | 335 / 356 | 166 / 159 |
   | 256 | 496 / 194 | 528 / 372 | 194 / 159 |

   A failure that carries the value pays its allocation, about 100 instructions
   at 64 bytes and nothing from about 150 on; a parser's failures on the way to
   the right alternative carry none.
