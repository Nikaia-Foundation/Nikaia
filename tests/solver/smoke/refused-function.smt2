; An uninterpreted function: read by the e-graph (ADR-solver-euf-v1), refused by the fm engine.
(set-logic QF_UFLIA)
(set-info :status sat)
(declare-fun f (Int) Int)
(assert (= (f 1) 2))
(check-sat)
