//! Reachability over a small signal graph with a diamond:
//!
//! ```text
//! Mixer ── Wave ──┐
//!   └──── Noise ──┴── Clock
//! ```
//!
//! `let _: Option<A> = None::<B>` compiles only if `A` and `B` are the same type.
//! `main` then runs the graph for a few ticks.

use frunk::hlist::HList as _;
use frunk::{HList, hlist};
use solera::component::{Component, InputRefs, NoSubscriptions, subscriptions};
use solera::graph::traverse::Traverse;
use solera::graph::vertex::Vertex;
use solera::runtime::ComponentGraph;

struct Clock {
    tick: u32,
}

impl Component for Clock {
    type Subscriptions = NoSubscriptions;
    type Config = ();

    fn new(_: ()) -> Self {
        Self { tick: 0 }
    }

    fn update(&mut self, InputRefs::<Self> {}: InputRefs<Self>) {
        self.tick += 1;
    }
}

struct Wave {
    period: u32,
    value: i32,
}

#[subscriptions]
struct OnClock {
    clock: Clock,
}

impl Component for Wave {
    type Subscriptions = OnClock;
    type Config = u32;

    fn new(period: u32) -> Self {
        Self { period, value: 0 }
    }

    /// Square wave: +1 for the first half of each period, -1 for the second.
    fn update(&mut self, InputRefs::<Self> { clock }: InputRefs<Self>) {
        self.value = if clock.tick % self.period < self.period / 2 {
            1
        } else {
            -1
        };
    }
}

struct Noise {
    seed: u32,
    value: i32,
}

impl Component for Noise {
    type Subscriptions = OnClock;
    type Config = u32;

    fn new(seed: u32) -> Self {
        Self { seed, value: 0 }
    }

    /// -1, 0 or +1, pseudo-random per tick.
    fn update(&mut self, InputRefs::<Self> { clock }: InputRefs<Self>) {
        let x = (self.seed ^ clock.tick).wrapping_mul(2_654_435_761);
        self.value = (x >> 30) as i32 % 3 - 1;
    }
}

struct Mixer;

#[subscriptions]
struct WaveAndNoise {
    wave: Wave,
    noise: Noise,
}

impl Component for Mixer {
    type Subscriptions = WaveAndNoise;
    type Config = ();

    fn new(_: ()) -> Self {
        Self {}
    }

    fn update(&mut self, InputRefs::<Self> { wave, noise }: InputRefs<Self>) {
        let (wave, noise) = (wave.value, noise.value);
        println!(
            "wave {wave:+}  noise {noise:+}  mix {:+}",
            10 * wave + noise
        );
    }
}

type Reachable<V> = <V as Traverse>::Reachable;
type Adjacent<V> = <V as Vertex>::Adjacent;

fn main() {
    // Clock appears once; every vertex precedes its subscriptions.
    let _: Option<Reachable<Mixer>> = None::<HList![Mixer, Noise, Wave, Clock]>;
    let _: Option<Reachable<Wave>> = None::<HList![Wave, Clock]>;
    let _: Option<Reachable<Clock>> = None::<HList![Clock]>;

    // Direct subscriptions, in field order.
    let _: Option<Adjacent<Mixer>> = None::<HList![Wave, Noise]>;
    let _: Option<Adjacent<Clock>> = None::<HList![]>;

    assert_eq!(<Reachable<Mixer>>::LEN, 4);

    println!(
        "Reachable<Mixer> = {}",
        short(std::any::type_name::<Reachable<Mixer>>())
    );
    println!(
        "Adjacent<Mixer>  = {}",
        short(std::any::type_name::<Adjacent<Mixer>>())
    );

    // Configs follow Reachable<Mixer>: [Mixer, Noise (seed), Wave (period), Clock].
    let mut graph = ComponentGraph::<Mixer>::new(hlist![(), 7, 4, ()]);
    for _ in 0..8 {
        // Execution order: Reachable from the right.
        graph.update::<Clock, _>();
        graph.update::<Wave, _>();
        graph.update::<Noise, _>();
        graph.update::<Mixer, _>();
    }
}

fn short(name: &str) -> String {
    name.replace("frunk_core::hlist::", "")
        .replace("traverse::", "")
}
