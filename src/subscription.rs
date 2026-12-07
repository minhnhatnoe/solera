use std::any::{TypeId, type_name};

use crate::{
    buffer::{GraphBuffer, Handle, Slot64},
    config::{ConfigMap, Configurable},
    tree::Tree,
};

/// Single subscribable target (Components, etc.)
pub trait Subscribable: Configurable + Sized + 'static {
    type Subscriptions: Tree;
    type Output;

    fn new(config: Self::Config) -> (Self, Self::Output);
    fn update<'a>(&mut self, input: <Self::Subscriptions as Tree>::OutputRef<'a>, output: &mut Self::Output);
}

impl<T: Subscribable> Tree for T {
    type Handle = Handle<T>;
    type OutputRef<'a> = &'a T::Output;

    fn build_all(buffer: &mut GraphBuffer, configs: &mut ConfigMap) -> Self::Handle {
        if let Some(index) = buffer.find(TypeId::of::<T>()) {
            return Handle::new(index);
        }

        let upstream_handles = T::Subscriptions::build_all(buffer, configs);

        // TODO: decide what a missing config means (default, error, ...)
        let config = configs
            .take::<T>()
            .unwrap_or_else(|| todo!("no config for {}", type_name::<T>()));
        let (state, output) = T::new(config);

        Handle::new(buffer.push::<T>(state, output, upstream_handles))
    }

    unsafe fn handle_to_output_ref<'a>(handle: &Self::Handle, previous_slots: &'a [Slot64]) -> Self::OutputRef<'a> {
        // SAFETY: forwarded from the caller.
        unsafe { handle.get_output(previous_slots) }
    }
}
