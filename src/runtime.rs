use crate::component::{Component, ComponentList};

pub struct ComponentGraph<R: Component> {
    state: R::Reachable,
}

impl<R: Component> ComponentGraph<R> {
    pub fn new(configs: <R::Reachable as ComponentList>::Configs) -> Self {
        ComponentGraph {
            state: R::Reachable::new(configs),
        }
    }

    /// Updates `C` with its inputs. Call as `graph.update::<C, _>()`.
    pub fn update<'a, C: Component, I>(&'a mut self)
    where
        R::Reachable: SplitInputs<'a, C, I>,
    {
        let (me, inputs) = self.state.split_inputs();
        me.update(inputs);
    }
}

mod split {
    use frunk::Generic;
    use frunk::hlist::Sculptor;
    use frunk::traits::ToRef;

    use crate::component::{Component, InputRefs};
    use crate::hlist::SplitRef;

    /// `&mut C` and `C`'s inputs, borrowed from the components after it.
    pub trait SplitInputs<'a, C: Component, I> {
        fn split_inputs(&'a mut self) -> (&'a mut C, InputRefs<'a, C>);
    }

    // (I, K) so callers infer both positions with one `_`.
    impl<'a, C: Component, L, I, K> SplitInputs<'a, C, (I, K)> for L
    where
        L: SplitRef<
                C,
                I,
                After: 'a + ToRef<'a, Output: Sculptor<<InputRefs<'a, C> as Generic>::Repr, K>>,
            >,
    {
        fn split_inputs(&'a mut self) -> (&'a mut C, InputRefs<'a, C>) {
            let (me, after) = self.split_ref();
            let (inputs, _) = after.to_ref().sculpt();
            (me, frunk::from_generic(inputs))
        }
    }
}

use split::SplitInputs;
