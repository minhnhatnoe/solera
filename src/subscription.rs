use std::any::{Any, TypeId};
use std::collections::BTreeMap;

use crate::buffer::Handle;
use crate::tree::Tree;
use crate::{
    buffer::{GraphBuffer, Slot64},
    config::{Config, Configurable},
};

/// Single subscribable target (Components, etc.)
pub trait Subscribable: Configurable + Sized {
    type Subscriptions: Tree;
    type Output;

    fn new(config: Self::Config) -> (Self, Self::Output);
    fn update<'a>(&mut self, input: <Self::Subscriptions as Tree>::OutputRef<'a>, output: &mut Self::Output);
}

// SAFETY: T must match slot
unsafe fn update<'a, T: Subscribable>(
    Slot64 {
        state_slot,
        output_slot,
        handles_slot,
        ..
    }: &'a mut Slot64,
    previous_slots: &'a [Slot64]
) {
    let state: &mut T = unsafe { state_slot.as_uninit_mut().assume_init_mut() };
    let output: &mut T::Output = unsafe { output_slot.as_uninit_mut().assume_init_mut() };
    let handles: &<T::Subscriptions as Tree>::Handle = unsafe { handles_slot.as_uninit_ref().assume_init() };

    let input_refs = <T::Subscriptions as Tree>::handle_to_output_ref(handles, previous_slots);

    state.update(input_refs, output);
}

impl<T: Subscribable + 'static> Tree for T {
    type Handle = Handle<T>;
    type OutputRef<'a> = &'a T::Output;

    fn build_all<const N: usize>(
        buffer: &mut GraphBuffer<N>,
        configs: &mut BTreeMap<TypeId, Box<dyn Config>>,
    ) -> Self::Handle {
        let upstream_handles = T::Subscriptions::build_all(buffer, configs);

        let GraphBuffer {
            buffer,
            buffer_size,
        } = buffer;

        if let Some(slot) = buffer[..*buffer_size].iter().position(
            |Slot64 { type_id, ..}|
                // SAFETY: Everything in the range we iterated through is already initialized
                unsafe { type_id.assume_init_read() } == TypeId::of::<T>(),
        ) {
            return Handle::from(slot);
        }

        let config: T::Config = {
            if let Some(config) = configs.remove(&TypeId::of::<T>()) {
                // TODO
                *(config as Box<dyn Any>)
                    .downcast::<T::Config>()
                    .expect("config's type doesn't match")
            } else {
                todo!()
            }
        };

        let (state, result) = Self::new(config);

        let slot = *buffer_size;
        let Slot64 {
            state_slot,
            output_slot,
            handles_slot,
            type_id,
            inner_update,
        } = buffer.get_mut(slot).expect("Cannot allocate buffer");

        state_slot.as_uninit_mut().write(state);
        output_slot.as_uninit_mut().write(result);
        handles_slot.as_uninit_mut().write(upstream_handles);
        type_id.write(TypeId::of::<T>());
        inner_update.write(update::<T>);

        *buffer_size += 1;

        Handle::from(slot)
    }

    fn handle_to_output_ref<'a>(handle: &Self::Handle, previous_slots: &'a [Slot64]) -> Self::OutputRef<'a> {
        unsafe { handle.get_output(previous_slots) }
    }
}
