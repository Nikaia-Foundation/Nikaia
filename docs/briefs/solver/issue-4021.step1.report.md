Result: partial
Files: packages/logic/src/sv_strategy.nika packages/logic/src/sv_strategy_table.nika packages/logic/src/sv_rod_line.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs
Commit: logic: the strategy runs a pipeline of stages as a value, and the pick reads a table by query class
Body: SvPipeline/SvStage (`walk@250>lineality>search[theory=simplex]>walk`, stages cube, hermite, gomory, turns, encode, lattice, set, walk, lineality, search, each with settings and a share per mille) are read and shown as text and set by the setting `stages`; sv_strategy_run runs any pipeline in order, the first answer kept, and the hand pick's pipeline as a value answers as before (rod on target/smtlib/qflia, 581 files: identical output). sv_features_class names a query's class, the rod's engine `class` prints it, and sv_strategy_pick takes the pipeline of the class's row in sv_strategy_table() (empty until the search writes it).
Part: #4021
Tests: package tests pipeline (3) and "a query's class keys the table's row" pass; rod run target/smtlib/qflia before/after identical (solved 526, PAR-2 1748.8)
Gate: green
Reviewed: 70a722483b16b8a5f9dc74c51a36b126f54ef07093bc626dfccf221d0a6f07de
Pushed: local 9e96193c5feb3f518406a6ae19aab06df3f4986c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
