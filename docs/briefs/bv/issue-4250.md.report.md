Result: done
Pushed: local bc257a812, local dd724c800
Body: bc257a812 re-records the four existing bv expectations: they were red on HEAD because "logic: the strategy table holds only under a step budget" switched the walk suffix off at steps=0 after queue/bv recorded them. The answers are unchanged, only the suffix differs. dd724c800 adds the bitwise operations and bvcomp (one folded gate per bit) and concat, extract, zero_extend, sign_extend, repeat and the rotations (wiring) to sv_bv.nika, their word semantics on BigInt to sv_bv_eval.nika, and the hand-over of indexed heads ((_ f i ...) t) in sv_smtlib.nika. It also commits the lowered set and the logic ledgers. A known bv op with the wrong operand count, or an index outside SMT-LIB's range, is malformed; an unknown indexed head is unsupported.
Tests: logic package whole, 132 passed (3 new package programs; 3 new in-file tests compare every circuit with sv_bv_eval on every assignment at widths 1-4, and fail when the evaluator's rotation direction is flipped); tests/compiler --filter solver_, 8 ok; lower-std fixpoint; clippy clean; pre-push green (expectations 974, area-tests solver_ prover_)
Gate: green
Deviation: steps 1-3 went into one commit (dd724c800), sv_smtlib's hunk included: commit.nika refuses lowered files without lowered.rs, whose digest names the whole set, so the steps' lowered output cannot be split; the solver lane could not be told beforehand (no GitHub)
Found: none
Needs: none
Changelog: QF_BV: the solver answers bvnot, bvand, bvor, bvxor, bvnand, bvnor, bvxnor, bvcomp, concat, extract, zero_extend, sign_extend, repeat and the rotations, blasted at the reader (one gate per bit or wiring), every sat checked on words
Issue: broke I9: "a change to a shared solver file ... announced to the solver lane before" asks a builder without GitHub for a step it cannot do; rules-gap: "commit after each step" conflicts with lowered.rs's digest, which ties every step's lowered output to one commit
Comment: #3898 #4250 is built: the bitwise, wiring and bvcomp operations; sv_smtlib now hands indexed heads ((_ f i ...) t) to sv_bv (one small hunk in indexed_application)
Friction: the four bv package tests were red on HEAD (a strategy suffix recorded before the step-budget commit); it cost a run on a git-archive copy of HEAD to show that the red was not mine
Disk freed: target/nikaia-project-tests 427M, / 47G free, no new entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhegiAdeTrG2dL94YxY
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
