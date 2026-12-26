-- Adapted from https://github.com/leanprover/lean4/blob/IFL19/tests/bench/rbmap-checkpoint.lean
inductive Color where | red | black

inductive Tree where
  | leaf : Tree
  | node : Color → Tree → Nat → Bool → Tree → Tree

def fold (f : Nat → Bool → α → α) : Tree → α → α
  | .leaf, b => b
  | .node _ l k v r, b => fold f r (f k v (fold f l b))

def balance1 (kv : Nat) (vv : Bool) (t : Tree) : Tree → Tree
  | .leaf => .leaf
  | .node _ (.node .red l kx vx r1) ky vy r2 => .node .red (.node .black l kx vx r1) ky vy (.node .black r2 kv vv t)
  | .node _ l1 ky vy (.node .red l2 kx vx r) => .node .red (.node .black l1 ky vy l2) kx vx (.node .black r kv vv t)
  | .node _ l ky vy r => .node .black (.node .red l ky vy r) kv vv t

def balance2 (t : Tree) (kv : Nat) (vv : Bool) : Tree → Tree
  | .leaf => .leaf
  | .node _ (.node .red l kx1 vx1 r1) ky vy r2 => .node .red (.node .black t kv vv l) kx1 vx1 (.node .black r1 ky vy r2)
  | .node _ l1 ky vy (.node .red l2 kx2 vx2 r2) => .node .red (.node .black t kv vv l1) ky vy (.node .black l2 kx2 vx2 r2)
  | .node _ l ky vy r => .node .black t kv vv (.node .red l ky vy r)

def isRed : Tree → Bool
  | .node .red .. => true
  | _ => false

def ins : Tree → Nat → Bool → Tree
  | .leaf, kx, vx => .node .red .leaf kx vx .leaf
  | .node .red l ky vy r, kx, vx =>
    if kx < ky then .node .red (ins l kx vx) ky vy r
    else if kx = ky then .node .red l kx vx r
    else .node .red l ky vy (ins r kx vx)
  | .node .black l ky vy r, kx, vx =>
    if kx < ky then (if isRed l then balance1 ky vy r (ins l kx vx) else .node .black (ins l kx vx) ky vy r)
    else if kx = ky then .node .black l kx vx r
    else if isRed r then balance2 l ky vy (ins r kx vx)
    else .node .black l ky vy (ins r kx vx)

def setBlack : Tree → Tree
  | .node _ l k v r => .node .black l k v r
  | t => t

def insert (t : Tree) (k : Nat) (v : Bool) : Tree :=
  if isRed t then setBlack (ins t k v) else ins t k v

def mkTreeAux (freq : Nat) : Nat → Tree → List Tree → List Tree
  | 0, t, acc => t :: acc
  | n+1, t, acc =>
    let t' := insert t (n+1) ((n+1) % 10 = 0)
    mkTreeAux freq n t' (if (n+1) % freq = 0 then t' :: acc else acc)

def main (args : List String) : IO Unit := do
  let n := (args.head? >>= String.toNat?).getD 4200000
  let trees := mkTreeAux 5 n .leaf []
  let v := fold (fun _ v r => if v then r + 1 else r) (trees.headD .leaf) (0 : Nat)
  IO.println s!"{v}"
