//! Xorshift PRNG in [-1, 1].

use solera::{Component, Config};

use crate::Nothing;

pub struct Noise {
    state: u64,
}

pub struct NoiseConfig {
    pub seed: u64,
}
impl Config for NoiseConfig {}

impl Component for Noise {
    type Config = NoiseConfig;
    type Subscriptions = Nothing;
    type Output = f64;

    fn new(config: NoiseConfig) -> (Self, f64) {
        // xorshift never leaves zero, so nudge a zero seed.
        (Noise { state: config.seed.max(1) }, 0.0)
    }

    fn update(&mut self, (): (), output: &mut f64) {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        *output = (self.state >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0;
    }
}
