//! The endpoint: draws a bar for the raw and smoothed signal.

use solera::{Component, Config, Subscriptions};

use crate::{clock::Clock, mixer::Mixer, smoother::Smoother};

pub struct Printer {
    width: usize,
}

pub struct PrinterConfig {
    pub width: usize,
}
impl Config for PrinterConfig {}

/// Trees only nest in pairs, so three subscriptions are `(A, (B, C))`.
pub struct PrinterInputs;

impl Subscriptions for PrinterInputs {
    type Tree = (Clock, (Mixer, Smoother));
    type InputRef<'a> = (&'a u64, (&'a f64, &'a f64));
}

impl Printer {
    /// Maps a value in roughly [-2, 2] to a column.
    fn column(&self, value: f64) -> usize {
        let t = ((value + 2.0) / 4.0).clamp(0.0, 1.0);
        (t * (self.width - 1) as f64).round() as usize
    }
}

impl Component for Printer {
    type Config = PrinterConfig;
    type Subscriptions = PrinterInputs;
    type Output = ();

    fn new(config: PrinterConfig) -> (Self, ()) {
        (Printer { width: config.width }, ())
    }

    fn update(&mut self, (tick, (raw, smooth)): (&u64, (&f64, &f64)), (): &mut ()) {
        let mut line = vec![b' '; self.width];
        line[self.width / 2] = b'|';
        line[self.column(*raw)] = b'.';
        line[self.column(*smooth)] = b'#';
        let line = String::from_utf8(line).expect("ASCII only");
        println!("{tick:>3} {raw:+.3} {smooth:+.3} {line}");
    }
}
