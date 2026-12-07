//! Counts ticks.

use solera::{Component, Config};

use crate::Nothing;

pub struct Clock;

pub struct ClockConfig;
impl Config for ClockConfig {}

impl Component for Clock {
    type Config = ClockConfig;
    type Subscriptions = Nothing;
    type Output = u64;

    fn new(_: ClockConfig) -> (Self, u64) {
        (Clock, 0)
    }

    fn update(&mut self, (): (), output: &mut u64) {
        *output += 1;
    }
}
