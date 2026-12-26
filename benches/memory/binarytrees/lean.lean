-- binary-trees, sequential: the same output as benches/memory/binarytrees/main.nika.
inductive Tree where
  | node : Tree → Tree → Tree
  | leaf : Tree

def bottomUp : Nat → Tree
  | 0 => .leaf
  | n+1 => .node (bottomUp n) (bottomUp n)

def check : Tree → Nat
  | .node l r => 1 + check l + check r
  | .leaf => 1

def sumTrees (depth : Nat) : Nat → Nat → Nat
  | 0, acc => acc
  | i+1, acc => sumTrees depth i (acc + check (bottomUp depth))

partial def depths (d maxDepth : Nat) : IO Unit := do
  if d ≤ maxDepth then
    let it := 2 ^ (maxDepth - d + 4)
    IO.println s!"{it}\t trees of depth {d}\t check: {sumTrees d it 0}"
    depths (d + 2) maxDepth

def main (args : List String) : IO Unit := do
  let n := (args.head? >>= String.toNat?).getD 10
  let maxDepth := max n 6
  let stretch := maxDepth + 1
  IO.println s!"stretch tree of depth {stretch}\t check: {check (bottomUp stretch)}"
  let longLived := bottomUp maxDepth
  depths 4 maxDepth
  IO.println s!"long lived tree of depth {maxDepth}\t check: {check longLived}"
