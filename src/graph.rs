use crate::{buffer::GraphBuffer, component::Component, config::Config, tree::Tree};
use std::{any::TypeId, marker::PhantomData, collections::BTreeMap};

pub struct Graph<R: Component, const N: usize> {
    buffer: GraphBuffer<N>,
    _endpoint: PhantomData<R>,
}

impl<R: Component + 'static, const N: usize> Graph<R, N> {
    // TODO: Config
    pub fn new(mut configs: BTreeMap<TypeId, Box<dyn Config>>) -> Self {
        let mut buffer = GraphBuffer::<N>::new();
        <R as Tree>::build_all(&mut buffer, &mut configs);
        Self {
            buffer,
            _endpoint: PhantomData,
        }
    }

    pub fn tick(&mut self) {
        let Self {
            buffer: GraphBuffer {
                buffer,
                buffer_size,
            },
            _endpoint
        } = self;
        // Assume only first
        let mut mask = [false; N];
        mask[0] = true;

        for i in 0..*buffer_size {
            if !mask[i] {
                continue;
            }
            let (previous_slots, remaining_slots) = unsafe {
                buffer.split_at_mut_unchecked(i)
            };
            unsafe { remaining_slots[0].update(previous_slots) };
        }
    }
}
