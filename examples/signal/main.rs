//! A small signal chain built from a handful of unrelated components.
//!
//! ```text
//! Clock ──► Wave ──┐
//!   │              ├──► Mixer ──► Smoother ──┐
//!   │     Noise ───┘      │                  │
//!   │                     └──────────────────┼──► Printer
//!   └────────────────────────────────────────┘
//! ```
//!
//! `Clock` and `Mixer` each have two subscribers but are built and updated only once.
//!
//! Run with `cargo run --example signal`.

mod clock;
mod mixer;
mod noise;
mod printer;
mod smoother;
mod wave;

use solera::{ConfigMap, Graph, Subscriptions};

use clock::{Clock, ClockConfig};
use mixer::{Mixer, MixerConfig};
use noise::{Noise, NoiseConfig};
use printer::{Printer, PrinterConfig};
use smoother::{Smoother, SmootherConfig};
use wave::{Wave, WaveConfig};

/// No upstream components, shared by every source component.
pub struct Nothing;

impl Subscriptions for Nothing {
    type Tree = ();
    type InputRef<'a> = ();
}

fn main() {
    let mut configs = ConfigMap::new();
    configs.insert::<Clock>(ClockConfig);
    configs.insert::<Noise>(NoiseConfig { seed: 0x5eed });
    configs.insert::<Wave>(WaveConfig { period: 24.0 });
    configs.insert::<Mixer>(MixerConfig { noise_gain: 0.4 });
    configs.insert::<Smoother>(SmootherConfig);
    configs.insert::<Printer>(PrinterConfig { width: 41 });

    let mut graph = Graph::<Printer>::new(configs);

    println!("tick   raw  smooth  ('.' raw, '#' smoothed)");
    for _ in 0..48 {
        graph.tick();
    }
}
