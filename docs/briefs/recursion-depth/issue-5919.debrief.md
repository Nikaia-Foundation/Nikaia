Fact: Core | `list.get(i)` with a negative `i` stops the program ("a count cannot be negative") instead of giving `null`, so never write `xs.get(index.get(k) ?? -1)`, write `let at = index.get(k) ?? continue` first (2026-12-28, 0c8f29c1)
Fact: self-hosting rules, lowering | an intermediate commit of compiler `.nika` files can be lowered with the final binary by `lower-std` alone, about 2.5 minutes and no cargo build (2026-12-28, 7a3d1ea6)
Fact: self-hosting rules, lowering | whether a method changes its receiver stands in `contract.mutates`, not in `signature.mutable` (2026-12-28, 4565d6c4)
