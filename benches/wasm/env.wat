;; The host's imports of a Nikaia `wasm32-unknown` module that uses no random
;; bytes, clock or file (#4750): `env.nikaia_random` is in every module
;; (ADR-284 D22), and one that calls it here stops.
(module
  (func (export "nikaia_random") (param i32 i32) (unreachable)))
