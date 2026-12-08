use frunk::{Generic, HCons, HNil};

use crate::graph::vertex::{Vertex, VertexList, Contains, VertexSet};

pub trait Traverse {
    /// Direct subscriptions, in field order: highest priority on the left.
    type Adjacent: VertexList;
    /// `Self` and everything it transitively subscribes to, dependents first:
    /// execute from the right.
    type Reachable: VertexSet;
}

type SubscriptionsOf<V> = <<V as Vertex>::Subscriptions as Generic>::Repr;

/// Visits `Self` given the vertices visited `Before`; `VISITED` says whether
/// `Self` is among them.
pub trait Visit<Before, const VISITED: bool> {
    type After;
}

impl<V, Before> Visit<Before, true> for V {
    type After = Before;
}

impl<V: Vertex, Before> Visit<Before, false> for V
where
    SubscriptionsOf<V>: VisitEach<Before>,
{
    type After = HCons<V, <SubscriptionsOf<V> as VisitEach<Before>>::After>;
}

pub trait VisitEach<Before>: VertexList {
    type After;
}

impl<Before> VisitEach<Before> for HNil {
    type After = Before;
}

impl<Before: Contains<H>, H: Vertex, R> VisitEach<Before> for HCons<H, R>
where
    H: Visit<Before, { Before::VALUE }>,
    R: VisitEach<<H as Visit<Before, { Before::VALUE }>>::After>,
{
    type After = R::After;
}

impl<V: Vertex> Traverse for V
where
    V: Visit<HNil, false>,
    <V as Visit<HNil, false>>::After: VertexSet,
{
    type Adjacent = SubscriptionsOf<V>;
    type Reachable = <V as Visit<HNil, false>>::After;
}
