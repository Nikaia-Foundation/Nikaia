// binary-trees, sequential, written for this comparison: the same output as
// benches/memory/binarytrees/main.nika.
module koka

import std/os/env

type tree
  Node( left : tree, right : tree )
  Leaf

fun bottom-up( depth : int ) : div tree
  if depth == 0 then Leaf else Node(bottom-up(depth - 1), bottom-up(depth - 1))

fun check( t : tree ) : div int
  match t
    Node(l, r) -> 1 + check(l) + check(r)
    Leaf -> 1

fun sum-trees( i : int, depth : int, acc : int ) : div int
  if i == 0 then acc else sum-trees(i - 1, depth, acc + check(bottom-up(depth)))

fun depths( depth : int, max-depth : int ) : <div,console> ()
  if depth <= max-depth then
    val iterations = 2^(max-depth - depth + 4)
    println(iterations.show ++ "\t trees of depth " ++ depth.show ++ "\t check: " ++ sum-trees(iterations, depth, 0).show)
    depths(depth + 2, max-depth)

pub fun main()
  val n = get-args().head("").parse-int.default(10)
  val max-depth = max(n, 6)
  val stretch = max-depth + 1
  println("stretch tree of depth " ++ stretch.show ++ "\t check: " ++ check(bottom-up(stretch)).show)
  val long-lived = bottom-up(max-depth)
  depths(4, max-depth)
  println("long lived tree of depth " ++ max-depth.show ++ "\t check: " ++ check(long-lived).show)
