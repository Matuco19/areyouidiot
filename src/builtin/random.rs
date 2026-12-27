/// extremely wip

/// xoshiro256++ state
struct Rng {
    s: [u64; 4],
}

struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        SplitMix64 { state: seed }
    }
}