-- nqueens, after the Koka/Perceus benchmark (koka-lang/koka test/bench/koka/nqueens.kk)
def safe (queen diag : Int) : List Int → Bool
  | q :: qs => queen != q && queen != q + diag && queen != q - diag && safe queen (diag + 1) qs
  | [] => true

partial def appendSafe (queen : Int) (xs : List Int) (xss : List (List Int)) : List (List Int) :=
  if queen ≤ 0 then xss
  else if safe queen 1 xs then appendSafe (queen - 1) xs ((queen :: xs) :: xss)
  else appendSafe (queen - 1) xs xss

def extend (queen : Int) : List (List Int) → List (List Int) → List (List Int)
  | acc, xs :: rest => extend queen (appendSafe queen xs acc) rest
  | acc, [] => acc

def findSolutions (n : Int) : Nat → List (List Int)
  | 0 => [[]]
  | q+1 => extend n [] (findSolutions n q)

def main (args : List String) : IO Unit := do
  let n := (args.head? >>= String.toNat?).getD 13
  IO.println s!"{(findSolutions n n).length}"
