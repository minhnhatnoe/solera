use frunk::{HCons, HNil};

use crate::graph::vertex::{Vertex, VertexList};
use crate::hlist::Contains;

pub trait Traverse {
    /// `Self` and everything it transitively subscribes to.
    /// Listed in reverse execution order (ie. rightmost should be executed first).
    type Reachable: VertexList;
}

mod visit {
    use super::*;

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
        V::Adjacent: VisitEach<Before>,
    {
        type After = HCons<V, <V::Adjacent as VisitEach<Before>>::After>;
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
}

use visit::Visit;

impl<V: Vertex> Traverse for V
where
    V: Visit<HNil, false>,
    <V as Visit<HNil, false>>::After: VertexList,
{
    type Reachable = <V as Visit<HNil, false>>::After;
}
