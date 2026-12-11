use std::any::TypeId;

use frunk::hlist::HList;
use frunk::indices::{Here, There};
use frunk::{HCons, HNil};

/// Whether `T` is an element type of `Self`, by `TypeId`.
pub trait Contains<T>: HList {
    const VALUE: bool;
}

impl<T> Contains<T> for HNil {
    const VALUE: bool = false;
}

impl<T: 'static, H: 'static, R: Contains<T>> Contains<T> for HCons<H, R> {
    const VALUE: bool = TypeId::of::<T>() == TypeId::of::<H>() || R::VALUE;
}

/// Borrows the element of type `T` mutably and everything after it shared.
/// Specifically, when applied to a reverse-execution-order HList,
/// it yields a component and everything before it in topological order.
pub trait SplitRef<T, I>: HList {
    type After;
    fn split_ref(&mut self) -> (&mut T, &Self::After);
}

impl<T, R: HList> SplitRef<T, Here> for HCons<T, R> {
    type After = R;
    fn split_ref(&mut self) -> (&mut T, &R) {
        (&mut self.head, &self.tail)
    }
}

impl<T, H, R: SplitRef<T, I>, I> SplitRef<T, There<I>> for HCons<H, R> {
    type After = R::After;
    fn split_ref(&mut self) -> (&mut T, &R::After) {
        self.tail.split_ref()
    }
}
