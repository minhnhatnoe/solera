//! Wave plus scaled noise, with a named input struct.

use solera::{Component, Config, Subscriptions};

use crate::{noise::Noise, wave::Wave};

pub struct Mixer {
    noise_gain: f64,
}

pub struct MixerConfig {
    pub noise_gain: f64,
}
impl Config for MixerConfig {}

pub struct WaveAndNoise;

/// TODO: This part will be macro generated. It will look like
/// 
/// ```rust
/// #[derive(Subscriptions)]
/// struct WaveAndNoise {
///     wave: Wave,
///     noise: Noise,
/// }
/// ```
/// =================================
pub struct MixerInput<'a> {
    wave: &'a f64,
    noise: &'a f64,
}

impl<'a> From<(&'a f64, &'a f64)> for MixerInput<'a> {
    fn from((wave, noise): (&'a f64, &'a f64)) -> Self {
        Self { wave, noise }
    }
}

impl Subscriptions for WaveAndNoise {
    type Tree = (Wave, Noise);
    type InputRef<'a> = MixerInput<'a>;
}
/// ================================

impl Component for Mixer {
    type Config = MixerConfig;
    type Subscriptions = WaveAndNoise;
    type Output = f64;

    fn new(config: MixerConfig) -> (Self, f64) {
        (Mixer { noise_gain: config.noise_gain }, 0.0)
    }

    fn update(&mut self, input: MixerInput<'_>, output: &mut f64) {
        *output = input.wave + input.noise * self.noise_gain;
    }
}
