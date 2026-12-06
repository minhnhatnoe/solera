use std::{any::TypeId, mem::{self, MaybeUninit}, ptr};

pub(crate) struct Storage64(MaybeUninit<[u8; 64]>);
impl Storage64 {
    pub(crate) fn as_uninit<T>(&mut self) -> &mut MaybeUninit<T> {
        const {
            assert!(mem::size_of::<T>() <= 64, "type is too large for a 64-byte slot");
            assert!(mem::align_of::<T>() <= 64, "type is over-aligned for a 64-byte slot");
        }

        let slot: *mut MaybeUninit<T> = ptr::from_mut(self).cast();

        // SAFETY: the slot is 64 bytes and 64-aligned, and the asserts above prove `T` fits.
        // `MaybeUninit<T>` accepts any bytes, and the borrow is tied to `&mut self`.
        unsafe { &mut *slot }
    }
}

#[repr(align(64))]
pub(crate) struct Slot64 {
    pub(crate) state_slot: Storage64,
    pub(crate) result_slot: Storage64,
    pub(crate) type_id: MaybeUninit<TypeId>,
}

pub(crate) struct GraphBuffer<const N: usize> {
    pub(crate) buffer: [Slot64; N],
    pub(crate) buffer_size: usize,
    // TODO: Drop
}

impl<const N: usize> GraphBuffer<N> {
    pub fn new() -> Self {
        Self {
            buffer: [ const { Slot64 {
                state_slot: Storage64(MaybeUninit::uninit()),
                result_slot: Storage64(MaybeUninit::uninit()),
                type_id: MaybeUninit::uninit(),
            }}; N],
            buffer_size: 0,
        }
    }
}
