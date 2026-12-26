// A library that does nothing (#4750): what the driver, the engine's start
// and the reading of the input count by themselves. `wasm.nika` subtracts it.
include!("../abi.rs");

pub struct Bench;

impl Bench {
    fn new() -> Bench {
        Bench
    }

    fn feed(&mut self, _chunk: &[u8]) {}

    fn report(&mut self) -> String {
        String::new()
    }
}
