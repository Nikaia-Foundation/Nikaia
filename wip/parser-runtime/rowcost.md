Short rows (100 000 rows `station12;345\n`, 64 KB blocks, release/fat LTO, callgrind, Ir per row, reading the source taken off):

Rust 169; Nikaia 464 now (426 before the await fix); 361 with ParseError hand-boxed (#5889 brings 103).

Where the 361 go, against Rust, exclusive by file:
  runtime stream.rs   86 / 16   scan_window's bookkeeping about 55, try_item and its two awaits about 30
  runtime walks.rs    49 / 0    two forwarding lambdas: items -> items_each (drops the shelf) 34, items_on -> scan_window 15
  item itself         57 / 45   the harness's item; 12 more from its own future and commit_item
  iter position       35 / 31
  text: str/text_pos/input.rs/num  about 60 / 27   ParseInputOf.advance: not inlined, checks the character boundary (about 21 + call), rest_bytes slices the text again
  int_macros (saturating_*, i64 windows)  12 / 0
What #5889 takes away: three moves of a 224-byte Fail per row (3 x 30 in memcpy, about 13 at the calls).

Cheapest next steps after #5889, in order: (1) items not going through items_each's lambda (34), (2) ParserInput::advance inlined / without the second boundary check (about 20), (3) scan_window: state/recorded/recoveries taken only where the walk can use them.
