use std::{any::TypeId, marker::PhantomData, mem::{self, MaybeUninit}, ptr};

use crate::{subscription::Subscribable, tree::Tree};

/// The upstream handles a `T` stores in its slot.
type Handles<T> = <<T as Subscribable>::Subscriptions as Tree>::Handle;

// TODO: Make Storage64 automatically uses Box for overflow
/// 64 bytes of 64-aligned, possibly uninitialized storage.
#[repr(align(64))]
pub struct Storage64(MaybeUninit<[u8; 64]>);

impl Storage64 {
    const UNINIT: Self = Self(MaybeUninit::uninit());

    const fn assert_fits<T>() {
        assert!(mem::size_of::<T>() <= 64, "type is too large for a 64-byte slot");
        assert!(mem::align_of::<T>() <= 64, "type is over-aligned for a 64-byte slot");
    }

    pub(crate) fn as_uninit_mut<T>(&mut self) -> &mut MaybeUninit<T> {
        const { Self::assert_fits::<T>() };
        let slot: *mut MaybeUninit<T> = ptr::from_mut(&mut self.0).cast();

        // SAFETY: the slot is 64 bytes and 64-aligned, and the const asserts above prove `T` fits.
        // `MaybeUninit<T>` accepts any bytes, and the borrow is tied to `&mut self`.
        unsafe { &mut *slot }
    }

    pub(crate) fn as_uninit_ref<T>(&self) -> &MaybeUninit<T> {
        const { Self::assert_fits::<T>() };
        let slot: *const MaybeUninit<T> = ptr::from_ref(&self.0).cast();

        // SAFETY: as in `as_uninit_mut`; the borrow is tied to `&self`.
        unsafe { &*slot }
    }
}

pub struct Slot64 {
    state: Storage64,
    output: Storage64,
    handles: Storage64,
    type_id: TypeId,
    update: unsafe fn(&mut Slot64, &[Slot64]),
    drop: unsafe fn(&mut Slot64),
}

impl Slot64 {
    fn new<T: Subscribable>(state: T, output: T::Output, handles: Handles<T>) -> Self {
        let mut slot = Self {
            state: Storage64::UNINIT,
            output: Storage64::UNINIT,
            handles: Storage64::UNINIT,
            type_id: TypeId::of::<T>(),
            update: update_slot::<T>,
            drop: drop_slot::<T>,
        };
        slot.state.as_uninit_mut().write(state);
        slot.output.as_uninit_mut().write(output);
        slot.handles.as_uninit_mut().write(handles);
        slot
    }
}

/// SAFETY: `slot` must have been created by `Slot64::new::<T>`, and `previous_slots`
/// must be every slot before it in the same buffer.
unsafe fn update_slot<T: Subscribable>(slot: &mut Slot64, previous_slots: &[Slot64]) {
    let Slot64 { state, output, handles, .. } = slot;

    // SAFETY: `Slot64::new::<T>` initialized all three cells with exactly these types.
    let state = unsafe { state.as_uninit_mut::<T>().assume_init_mut() };
    let output = unsafe { output.as_uninit_mut::<T::Output>().assume_init_mut() };
    let handles = unsafe { handles.as_uninit_ref::<Handles<T>>().assume_init_ref() };

    // SAFETY: the handles were made while building this buffer, before this slot was
    // pushed, so they all point into `previous_slots`.
    let input = unsafe { T::Subscriptions::handle_to_output_ref(handles, previous_slots) };

    state.update(input, output);
}

/// SAFETY: `slot` must have been created by `Slot64::new::<T>` and not dropped yet.
unsafe fn drop_slot<T: Subscribable>(slot: &mut Slot64) {
    // SAFETY: `Slot64::new::<T>` initialized all three cells with exactly these types.
    unsafe {
        slot.state.as_uninit_mut::<T>().assume_init_drop();
        slot.output.as_uninit_mut::<T::Output>().assume_init_drop();
        slot.handles.as_uninit_mut::<Handles<T>>().assume_init_drop();
    }
}

/// Invariant: every slot was created by `Slot64::new`, and every handle stored in a
/// slot points to an earlier slot holding the handle's type.
pub struct GraphBuffer {
    slots: Vec<Slot64>,
}

impl GraphBuffer {
    pub(crate) fn new() -> Self {
        Self { slots: Vec::new() }
    }

    pub(crate) fn len(&self) -> usize {
        self.slots.len()
    }

    pub(crate) fn find(&self, type_id: TypeId) -> Option<usize> {
        self.slots.iter().position(|slot| slot.type_id == type_id)
    }

    pub(crate) fn push<T: Subscribable>(&mut self, state: T, output: T::Output, handles: Handles<T>) -> usize {
        self.slots.push(Slot64::new(state, output, handles));
        self.slots.len() - 1
    }

    pub(crate) fn update(&mut self, index: usize) {
        let (previous_slots, remaining_slots) = self.slots.split_at_mut(index);
        let slot = &mut remaining_slots[0];

        // SAFETY: by the buffer's invariant, `slot` was made by `Slot64::new` for the type
        // its `update` expects, and its handles point into `previous_slots`.
        unsafe { (slot.update)(slot, previous_slots) }
    }
}

impl Drop for GraphBuffer {
    fn drop(&mut self) {
        for slot in self.slots.iter_mut().rev() {
            // SAFETY: every slot was made by `Slot64::new` and is dropped exactly once here.
            unsafe { (slot.drop)(slot) }
        }
    }
}

pub struct Handle<T> {
    index: u16,
    _type: PhantomData<fn() -> T>,
}

impl<T> Clone for Handle<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Handle<T> {}

impl<T: Subscribable> Handle<T> {
    pub(crate) fn new(index: usize) -> Self {
        Self {
            index: u16::try_from(index).expect("too many components for a u16 handle"),
            _type: PhantomData,
        }
    }

    /// SAFETY: `slots` must be a prefix of the buffer this handle was created for, and
    /// must contain slot `index`, which holds a `T`.
    pub(crate) unsafe fn get_output<'a>(&self, slots: &'a [Slot64]) -> &'a T::Output {
        let slot = unsafe { slots.get_unchecked(usize::from(self.index)) };
        unsafe { slot.output.as_uninit_ref::<T::Output>().assume_init_ref() }
    }
}
