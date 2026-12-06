use crate::{buffer::GraphBuffer, component::Component, config::Config, subscription::Subscribable};
use std::{any::TypeId, marker::PhantomData, mem::{self, MaybeUninit}, ptr, collections::BTreeMap};



pub struct Graph<R: Component, const N: usize> {
    buffer: GraphBuffer<N>,
    configs: BTreeMap<TypeId, Box<dyn Config>>,
    _endpoint: PhantomData<R>,
}

impl<R: Component, const N: usize> Graph<R, N> {
    // TODO: Config
    pub fn new() -> Self {
        let graph = Self {
            buffer: GraphBuffer::<N>::new(),
            configs: BTreeMap::new(),
            _endpoint: PhantomData,
        };

        // Self::build_inplace(&mut graph.buffer);
        // buffer
        graph
    }
}
