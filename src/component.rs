use frunk::{Generic, HCons, HNil};

use crate::graph::{
    traverse::Traverse,
    vertex::{Vertex, VertexList},
};

pub use solera_derive::{Subscriptions, subscriptions};

pub trait Subscriptions: Generic<Repr: VertexList> {
    type InputRefs<'a>: Generic;
}

/// The borrowed subscriptions of component `C`.
pub type InputRefs<'a, C> = <<C as Component>::Subscriptions as Subscriptions>::InputRefs<'a>;

#[subscriptions]
pub struct NoSubscriptions {}

pub trait Component: Traverse<Reachable: ComponentList> + 'static {
    type Subscriptions: Subscriptions;
    type Config;

    fn new(config: Self::Config) -> Self;
    // TODO: Returns something to indicate subset to wake
    fn update(&mut self, inputs: InputRefs<'_, Self>);
}

impl<T: Component> Vertex for T {
    type Adjacent = <T::Subscriptions as Generic>::Repr;
}

pub trait ComponentList {
    type Configs;

    fn new(configs: Self::Configs) -> Self;
}
impl ComponentList for HNil {
    type Configs = HNil;

    fn new(HNil: HNil) -> Self {
        HNil
    }
}
impl<T: Component, R: ComponentList> ComponentList for HCons<T, R> {
    type Configs = HCons<T::Config, R::Configs>;

    fn new(HCons { head, tail }: Self::Configs) -> Self {
        HCons { head: T::new(head), tail: R::new(tail) }
    }
}
