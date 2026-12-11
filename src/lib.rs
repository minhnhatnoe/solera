#![feature(
    gca_min_const_items,
    gca_const_items,
    gca_macroless_args,
    const_trait_impl,
    const_cmp
)]
#![allow(incomplete_features)]

// lets `::solera::` paths work inside this crate for macros
extern crate self as solera;

pub mod component;
pub mod graph;
pub mod hlist;
pub mod runtime;
