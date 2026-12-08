use frunk::{Generic, LabelledGeneric};
use solera::graph::vertex::{Nil, Vertex};

struct A {}
impl Vertex for A {
    type Subscriptions = Nil;
}

struct B {}
impl Vertex for B {
    type Subscriptions = Nil;
}

#[derive(Generic, LabelledGeneric)]
struct Subscriptions {
    a: A,
    b: B
}

struct MyNode {}

impl Vertex for MyNode {
    type Subscriptions = Subscriptions;
}

fn main() {
}
