//! A sine of the clock.

use solera::{Component, Config, Subscriptions};

use crate::clock::Clock;

pub struct Wave {
    step: f64,
}

pub struct WaveConfig {
    /// Ticks per full period.
    pub period: f64,
}
impl Config for WaveConfig {}

pub struct OnClock;

impl Subscriptions for OnClock {
    type Tree = Clock;
    type InputRef<'a> = &'a u64;
}

impl Component for Wave {
    type Config = WaveConfig;
    type Subscriptions = OnClock;
    type Output = f64;

    fn new(config: WaveConfig) -> (Self, f64) {
        (Wave { step: std::f64::consts::TAU / config.period }, 0.0)
    }

    fn update(&mut self, tick: &u64, output: &mut f64) {
        *output = (*tick as f64 * self.step).sin();
    }
}
