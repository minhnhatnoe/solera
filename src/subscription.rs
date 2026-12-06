use std::any::{Any, TypeId};
use std::collections::BTreeMap;

use crate::{
    config::{Config, Configurable}, buffer::{GraphBuffer, Slot64},
};

/// Single subscribable target (Components, etc.)
pub trait Subscribable: Configurable + Sized {
    type Subscriptions: SubscriptionSet;
    type Output;

    fn new(config: Self::Config) -> (Self, Self::Output);
}

pub trait SubscriptionSet {
    type Output;

    fn build_all<const N: usize>(buffer: &mut GraphBuffer<N>, configs: &mut BTreeMap<TypeId, Box<dyn Config>>) -> Self::Output;
}

impl SubscriptionSet for () {
    type Output = ();

    fn build_all<const N: usize>(_: &mut GraphBuffer<N>, _: &mut  BTreeMap<TypeId, Box<dyn Config>>) {}
}

impl<T: Subscribable + 'static> SubscriptionSet for T {
    type Output = *const <T as Subscribable>::Output;

    fn build_all<const N: usize>(buffer: &mut GraphBuffer<N>, configs: &mut BTreeMap<TypeId, Box<dyn Config>>) -> Self::Output {
        T::Subscriptions::build_all(buffer, configs);

        let GraphBuffer {
            buffer,
            buffer_size,
        } = buffer;

        if let Some(slot) = buffer[..*buffer_size].iter()
            .find(|Slot64 { type_id, ..}|
                // SAFETY: Everything in the range we iterated through is already initialized
                unsafe { type_id.assume_init_read() } == TypeId::of::<T>()) {
            return slot.result_slot.as_uninit().as_ptr()
        }

        let config: T::Config = {
            if let Some(config) = configs.remove(&TypeId::of::<T>()) {
                // TODO
                *(config as Box<dyn Any>).downcast::<T::Config>().expect("config's type doesn't match")
            } else {
                todo!()
            }
        };

        let (state, result) = Self::new(config);

        let slot = *buffer_size;
        let Slot64 {
            state_slot,
            result_slot,
            type_id,
        } = buffer.get_mut(slot).expect("Cannot allocate buffer");

        state_slot.as_uninit().write(state);
        result_slot.as_uninit().write(result);
        type_id.write(TypeId::of::<T>());
        *buffer_size += 1;

        slot
    }
}

impl<A: SubscriptionSet, B: SubscriptionSet> SubscriptionSet for (A, B) {
    type Output = (A::Output, B::Output);

    fn build_all<const N: usize>(buffer: &mut GraphBuffer<N>) {
        A::build_all(buffer);
        B::build_all(buffer);
    }
}
