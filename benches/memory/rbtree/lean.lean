-- Adapted from https://github.com/leanprover/lean4/blob/IFL19/tests/bench/rbmap.lean
inductive Color where | red | black

inductive Tree where
  | leaf : Tree
  | node : Color → Tree → UInt32 → Bool → Tree → Tree

def isRed : Tree → Bool
  | .node .red .. => true
  | _ => false

def balanceLeft (l : Tree) (k : UInt32) (v : Bool) (r : Tree) : Tree :=
  match l with
  | .node _ (.node .red lx kx vx rx) ky vy ry => .node .red (.node .black lx kx vx rx) ky vy (.node .black ry k v r)
  | .node _ ly ky vy (.node .red lx kx vx rx) => .node .red (.node .black ly ky vy lx) kx vx (.node .black rx k v r)
  | .node _ lx kx vx rx => .node .black (.node .red lx kx vx rx) k v r
  | .leaf => .leaf

def balanceRight (l : Tree) (k : UInt32) (v : Bool) (r : Tree) : Tree :=
  match r with
  | .node _ (.node .red lx kx vx rx) ky vy ry => .node .red (.node .black l k v lx) kx vx (.node .black rx ky vy ry)
  | .node _ lx kx vx (.node .red ly ky vy ry) => .node .red (.node .black l k v lx) kx vx (.node .black ly ky vy ry)
  | .node _ lx kx vx rx => .node .black l k v (.node .red lx kx vx rx)
  | .leaf => .leaf

def ins : Tree → UInt32 → Bool → Tree
  | .leaf, k, v => .node .red .leaf k v .leaf
  | .node .red l kx vx r, k, v =>
    if k < kx then .node .red (ins l k v) kx vx r
    else if k > kx then .node .red l kx vx (ins r k v)
    else .node .red l k v r
  | .node .black l kx vx r, k, v =>
    if k < kx then (if isRed l then balanceLeft (ins l k v) kx vx r else .node .black (ins l k v) kx vx r)
    else if k > kx then (if isRed r then balanceRight l kx vx (ins r k v) else .node .black l kx vx (ins r k v))
    else .node .black l k v r

def setBlack : Tree → Tree
  | .node _ l k v r => .node .black l k v r
  | t => t

def insert (t : Tree) (k : UInt32) (v : Bool) : Tree := setBlack (ins t k v)

def fold (f : UInt32 → Bool → α → α) : Tree → α → α
  | .leaf, b => b
  | .node _ l k v r, b => fold f r (f k v (fold f l b))

def mkTreeAux : Nat → Tree → Tree
  | 0, t => t
  | n+1, t => mkTreeAux n (insert t n.toUInt32 (n % 10 = 0))

def main (args : List String) : IO Unit := do
  let n := (args.head? >>= String.toNat?).getD 4200000
  let t := mkTreeAux n .leaf
  let v := fold (fun _ v r => if v then r + 1 else r) t (0 : Nat)
  IO.println s!"{v}"
