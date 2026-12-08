//! Reachability over a small signal graph with a diamond:
//!
//! ```text
//! Mixer ── Wave ──┐
//!   └──── Noise ──┴── Clock
//! ```
//!
//! The `let _: Option<A> = None::<B>` lines compile only if `A` and `B`
//! are exactly the same type, so a wrong result is a compile error.

use frunk::hlist::HList as _;
use frunk::{Generic, HList, LabelledGeneric};
use solera::graph::traverse::Traverse;
use solera::graph::vertex::Vertex;

#[derive(Generic, LabelledGeneric)]
struct NoSubs {}

struct Clock;
struct Wave;
struct Noise;
struct Mixer;

#[derive(Generic, LabelledGeneric)]
struct OnClock {
    clock: Clock,
}

#[derive(Generic, LabelledGeneric)]
struct WaveAndNoise {
    wave: Wave,
    noise: Noise,
}

impl Vertex for Clock {
    type Subscriptions = NoSubs;
}
impl Vertex for Wave {
    type Subscriptions = OnClock;
}
impl Vertex for Noise {
    type Subscriptions = OnClock;
}
impl Vertex for Mixer {
    type Subscriptions = WaveAndNoise;
}

type Reachable<V> = <V as Traverse>::Reachable;
type Adjacent<V> = <V as Traverse>::Adjacent;

fn main() {
    // Clock is reached through both Wave and Noise but appears once,
    // and every vertex comes before the vertices it subscribes to.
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
}

/// Strips module paths from a type name for printing.
fn short(name: &str) -> String {
    name.replace("frunk_core::hlist::", "")
        .replace("traverse::", "")
}
