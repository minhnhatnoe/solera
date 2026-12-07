use std::{any::TypeId, marker::PhantomData, mem::{self, MaybeUninit}, ptr};

use crate::subscription::Subscribable;

// TODO: Make Storage64 automatically uses Box for overflow
#[repr(align(64))]
pub struct Storage64(MaybeUninit<[u8; 64]>);
impl Storage64 {
    const fn assert_alignment<T>() {
        assert!(mem::size_of::<T>() <= 64, "type is too large for a 64-byte slot");
        assert!(mem::align_of::<T>() <= 64, "type is over-aligned for a 64-byte slot");
    }

    pub fn as_uninit_mut<T>(&mut self) -> &mut MaybeUninit<T> {
        let () = Self::assert_alignment::<T>();
        let slot: *mut MaybeUninit<T> = ptr::from_mut(&mut self.0).cast();

        // SAFETY: the slot is 64 bytes and 64-aligned, and the asserts above prove `T` fits.
        // `MaybeUninit<T>` accepts any bytes, and the borrow is tied to `&mut self`.
        unsafe { &mut *slot }
    }

    pub fn as_uninit_ref<T>(&self) -> &MaybeUninit<T> {
        let () = Self::assert_alignment::<T>();
        let slot: *const MaybeUninit<T> = ptr::from_ref(&self.0).cast();

        // SAFETY: the slot is 64 bytes and 64-aligned, and the asserts above prove `T` fits.
        // `MaybeUninit<T>` accepts any bytes, and the borrow is tied to `&mut self`.
        unsafe { &*slot }
    }
}

pub struct Slot64 {
    pub state_slot: Storage64,
    pub output_slot: Storage64,
    pub handles_slot: Storage64,
    pub type_id: MaybeUninit<TypeId>,
    pub inner_update: MaybeUninit<unsafe fn(&mut Slot64, &[Slot64])>,
}

impl Slot64 {
    // SAFETY: self must have been initialized
    pub unsafe fn update(&mut self, previous_slots: &[Slot64]) {
        unsafe { self.inner_update.assume_init_read()(self, previous_slots) }
    }
}

pub struct GraphBuffer<const N: usize> {
    pub buffer: [Slot64; N],
    pub buffer_size: usize,
    // TODO: Drop
}

impl<const N: usize> GraphBuffer<N> {
    pub fn new() -> Self {
        Self {
            buffer: [ const { Slot64 {
                state_slot: Storage64(MaybeUninit::uninit()),
                output_slot: Storage64(MaybeUninit::uninit()),
                handles_slot: Storage64(MaybeUninit::uninit()),
                type_id: MaybeUninit::uninit(),
                inner_update: MaybeUninit::uninit(),
            }}; N],
            buffer_size: 0,
        }
    }
}

/// Index of a slot whose output cell holds a `T`.
pub struct Handle<T> {
    index: u16,
    _type: PhantomData<fn() -> T>,
}

impl<T: Subscribable> Handle<T> {
    pub fn from(index: usize) -> Handle<T> {
        Self {
            index: u16::try_from(index).expect("index out of range"),
            _type: PhantomData,
        }
    }

    /// SAFETY: `slots` must be the buffer this handle was created for, and slot
    /// `index` must hold an initialized `T` in its output cell.
    pub unsafe fn get_output<'a>(&self, slots: &'a [Slot64]) -> &'a T::Output {
        unsafe { slots.get_unchecked(self.index as usize).output_slot.as_uninit_ref::<T::Output>().assume_init_ref() }
    }
}
