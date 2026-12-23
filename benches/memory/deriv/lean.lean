-- Adapted from https://github.com/leanprover/lean4/blob/IFL19/tests/bench/deriv.lean
inductive Expr where
  | val : Int → Expr
  | var : String → Expr
  | add : Expr → Expr → Expr
  | mul : Expr → Expr → Expr
  | pow : Expr → Expr → Expr
  | ln  : Expr → Expr

open Expr

def pown : Int → Int → Int
  | a, b => if b ≤ 0 then 1 else a ^ b.toNat

partial def mkAdd : Expr → Expr → Expr
  | val n, val m => val (n + m)
  | val 0, f => f
  | f, val 0 => f
  | f, val n => mkAdd (val n) f
  | val n, .add (val m) f => mkAdd (val (n + m)) f
  | f, .add (val n) g => mkAdd (val n) (mkAdd f g)
  | .add f g, h => mkAdd f (mkAdd g h)
  | f, g => .add f g

partial def mkMul : Expr → Expr → Expr
  | val n, val m => val (n * m)
  | val 0, _ => val 0
  | _, val 0 => val 0
  | val 1, f => f
  | f, val 1 => f
  | f, val n => mkMul (val n) f
  | val n, .mul (val m) f => mkMul (val (n * m)) f
  | f, .mul (val n) g => mkMul (val n) (mkMul f g)
  | .mul f g, h => mkMul f (mkMul g h)
  | f, g => .mul f g

def powr : Expr → Expr → Expr
  | val m, val n => val (pown m n)
  | _, val 0 => val 1
  | f, val 1 => f
  | val 0, _ => val 0
  | f, g => .pow f g

def mkLn : Expr → Expr
  | val 1 => val 0
  | f => .ln f

partial def d (x : String) : Expr → Expr
  | val _ => val 0
  | var y => if x == y then val 1 else val 0
  | .add f g => mkAdd (d x f) (d x g)
  | .mul f g => mkAdd (mkMul f (d x g)) (mkMul g (d x f))
  | .pow f g => mkMul (powr f g) (mkAdd (mkMul (mkMul g (d x f)) (powr f (val (-1)))) (mkMul (mkLn f) (d x g)))
  | .ln f => mkMul (d x f) (powr f (val (-1)))

def count : Expr → Nat
  | val _ => 1
  | var _ => 1
  | .add f g => count f + count g
  | .mul f g => count f + count g
  | .pow f g => count f + count g
  | .ln f => count f

def nestAux (s : Nat) (f : Nat → Expr → IO Expr) : Nat → Expr → IO Expr
  | 0, x => pure x
  | m@(n+1), x => do
    let y ← f (s - m) x
    nestAux s f n y

def deriv (i : Nat) (f : Expr) : IO Expr := do
  let r := d "x" f
  IO.println s!"{i+1} count: {count r}"
  pure r

def main (args : List String) : IO Unit := do
  let n := (args.head? >>= String.toNat?).getD 10
  let x := var "x"
  let f := powr x x
  discard <| nestAux n deriv n f
  IO.println "done"
