use std::any::TypeId;

use frunk::{Generic, HCons, HNil, LabelledGeneric, hlist::HList, labelled::Field};

pub trait Vertex: 'static {
    type Subscriptions: LabelledGeneric<Repr: AdjList> + Generic<Repr: VertexList>;
}

pub trait AdjList: HList {}
impl AdjList for HNil {}
impl<N, T: Vertex, R: AdjList> AdjList for HCons<Field<N, T>, R> {}

pub trait VertexList: HList {}
impl VertexList for HNil {}
impl<T: Vertex, R: VertexList> VertexList for HCons<T, R> {}

pub trait Contains<T> {
    const VALUE: bool;
}

impl<T> Contains<T> for HNil {
    const VALUE: bool = false;
}

impl<T: 'static, H: 'static, R: Contains<T>> Contains<T> for HCons<H, R> {
    const VALUE: bool = TypeId::of::<T>() == TypeId::of::<H>() || R::VALUE;
}

pub trait VertexSet: VertexList {}
impl<L: VertexList> VertexSet for L {}

#[derive(Generic, LabelledGeneric)]
pub struct Nil {}
