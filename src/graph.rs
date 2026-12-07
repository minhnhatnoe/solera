use std::marker::PhantomData;

use crate::{buffer::GraphBuffer, component::Component, config::ConfigMap, tree::Tree};

pub struct Graph<R: Component> {
    buffer: GraphBuffer,
    _endpoint: PhantomData<R>,
}

impl<R: Component> Graph<R> {
    pub fn new(mut configs: ConfigMap) -> Self {
        let mut buffer = GraphBuffer::new();
        <R as Tree>::build_all(&mut buffer, &mut configs);
        Self {
            buffer,
            _endpoint: PhantomData,
        }
    }

    pub fn tick(&mut self) {
        // TODO: real dirty mask; for now only the first slot runs
        let should_run = |index: usize| index == 0;

        for index in 0..self.buffer.len() {
            if should_run(index) {
                self.buffer.update(index);
            }
        }
    }
}
