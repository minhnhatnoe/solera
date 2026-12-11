use frunk::{HCons, HNil, hlist::HList};

pub trait Vertex: 'static {
    /// Direct subscriptions, in field order: highest priority on the left.
    type Adjacent: VertexList;
}

pub trait VertexList: HList {}
impl VertexList for HNil {}
impl<T: Vertex, R: VertexList> VertexList for HCons<T, R> {}
