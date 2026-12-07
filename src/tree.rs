use std::any::TypeId;
use std::collections::BTreeMap;

use crate::{buffer::{GraphBuffer, Slot64}, config::Config};

pub trait Tree {
    type Handle;
    type OutputRef<'a>;

    fn build_all<const N: usize>(
        buffer: &mut GraphBuffer<N>,
        configs: &mut BTreeMap<TypeId, Box<dyn Config>>,
    ) -> Self::Handle;

    fn handle_to_output_ref<'a>(handle: &Self::Handle, previous_slots: &'a [Slot64]) -> Self::OutputRef<'a>;
}

impl Tree for () {
    type Handle = ();
    type OutputRef<'a> = ();

    fn build_all<const N: usize>(
        _: &mut GraphBuffer<N>,
        _: &mut BTreeMap<TypeId, Box<dyn Config>>,
    ) {}

    fn handle_to_output_ref<'a>(_: &(), _: &'a [Slot64]) -> Self::OutputRef<'a> {
        ()
    }
}

impl<A: Tree, B: Tree> Tree for (A, B) {
    type Handle = (A::Handle, B::Handle);
    type OutputRef<'a> = (A::OutputRef<'a>, B::OutputRef<'a>);

    fn build_all<const N: usize>(buffer: &mut GraphBuffer<N>, configs: &mut BTreeMap<TypeId, Box<dyn Config>>) -> Self::Handle {
        (A::build_all(buffer, configs), B::build_all(buffer, configs))
    }

    fn handle_to_output_ref<'a>(
        (handle_a, handle_b): &Self::Handle,
        previous_slots: &'a [Slot64]
    ) -> Self::OutputRef<'a> {
        (A::handle_to_output_ref(handle_a, previous_slots), B::handle_to_output_ref(handle_b, previous_slots))
    }
}
