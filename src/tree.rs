use crate::{buffer::{GraphBuffer, Slot64}, config::ConfigMap};

pub trait Tree {
    type Handle;
    type OutputRef<'a>;

    fn build_all(buffer: &mut GraphBuffer, configs: &mut ConfigMap) -> Self::Handle;

    /// SAFETY: `handle` must come from `build_all` on the buffer `previous_slots` is a
    /// prefix of, and every slot it points to must be in `previous_slots`.
    unsafe fn handle_to_output_ref<'a>(handle: &Self::Handle, previous_slots: &'a [Slot64]) -> Self::OutputRef<'a>;
}

impl Tree for () {
    type Handle = ();
    type OutputRef<'a> = ();

    fn build_all(_: &mut GraphBuffer, _: &mut ConfigMap) {}

    unsafe fn handle_to_output_ref<'a>(_: &(), _: &'a [Slot64]) -> Self::OutputRef<'a> {}
}

impl<A: Tree, B: Tree> Tree for (A, B) {
    type Handle = (A::Handle, B::Handle);
    type OutputRef<'a> = (A::OutputRef<'a>, B::OutputRef<'a>);

    fn build_all(buffer: &mut GraphBuffer, configs: &mut ConfigMap) -> Self::Handle {
        (A::build_all(buffer, configs), B::build_all(buffer, configs))
    }

    unsafe fn handle_to_output_ref<'a>(
        (handle_a, handle_b): &Self::Handle,
        previous_slots: &'a [Slot64],
    ) -> Self::OutputRef<'a> {
        // SAFETY: the caller's guarantee covers both halves of the handle.
        unsafe {
            (
                A::handle_to_output_ref(handle_a, previous_slots),
                B::handle_to_output_ref(handle_b, previous_slots),
            )
        }
    }
}
