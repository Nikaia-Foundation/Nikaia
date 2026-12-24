-- Adapted from https://github.com/leanprover/lean4/blob/IFL19/tests/bench/const_fold.lean
inductive Expr where
  | var : Nat → Expr
  | val : Int → Expr
  | add : Expr → Expr → Expr
  | mul : Expr → Expr → Expr

open Expr

def mkExpr : Nat → Int → Expr
  | 0, v => if v == 0 then var 1 else val v
  | n+1, v => add (mkExpr n (v + 1)) (mkExpr n (max (v - 1) 0))

def appendAdd : Expr → Expr → Expr
  | add e1 e2, e3 => add e1 (appendAdd e2 e3)
  | e0, e3 => add e0 e3

def appendMul : Expr → Expr → Expr
  | mul e1 e2, e3 => mul e1 (appendMul e2 e3)
  | e0, e3 => mul e0 e3

def reassoc : Expr → Expr
  | add e1 e2 => appendAdd (reassoc e1) (reassoc e2)
  | mul e1 e2 => appendMul (reassoc e1) (reassoc e2)
  | e => e

def cfold : Expr → Expr
  | add e1 e2 =>
    let e1' := cfold e1
    let e2' := cfold e2
    match e1', e2' with
    | val a, val b => val (a + b)
    | val a, add f (val b) => add (val (a + b)) f
    | val a, add (val b) f => add (val (a + b)) f
    | _, _ => add e1' e2'
  | mul e1 e2 =>
    let e1' := cfold e1
    let e2' := cfold e2
    match e1', e2' with
    | val a, val b => val (a * b)
    | val a, mul f (val b) => mul (val (a * b)) f
    | val a, mul (val b) f => mul (val (a * b)) f
    | _, _ => mul e1' e2'
  | e => e

def eval : Expr → Int
  | var _ => 0
  | val v => v
  | add l r => eval l + eval r
  | mul l r => eval l * eval r

def main (args : List String) : IO Unit := do
  let n := (args.head? >>= String.toNat?).getD 20
  let e := mkExpr n 1
  IO.println s!"{eval e}"
  IO.println s!"{eval (cfold (reassoc e))}"
