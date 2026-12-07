//! Moving average over the last few mixer outputs.

use solera::{Component, Config, Subscriptions};

use crate::mixer::Mixer;

const WINDOW: usize = 4;

pub struct Smoother {
    history: [f64; WINDOW],
    next: usize,
    filled: usize,
}

pub struct SmootherConfig;
impl Config for SmootherConfig {}

pub struct OnMixer;

impl Subscriptions for OnMixer {
    type Tree = Mixer;
    type InputRef<'a> = &'a f64;
}

impl Component for Smoother {
    type Config = SmootherConfig;
    type Subscriptions = OnMixer;
    type Output = f64;

    fn new(_: SmootherConfig) -> (Self, f64) {
        (Smoother { history: [0.0; WINDOW], next: 0, filled: 0 }, 0.0)
    }

    fn update(&mut self, sample: &f64, output: &mut f64) {
        self.history[self.next] = *sample;
        self.next = (self.next + 1) % WINDOW;
        self.filled = (self.filled + 1).min(WINDOW);
        *output = self.history[..self.filled].iter().sum::<f64>() / self.filled as f64;
    }
}
