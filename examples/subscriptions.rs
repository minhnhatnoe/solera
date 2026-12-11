use solera::component::{Component, InputRefs, NoSubscriptions, subscriptions};

struct A {}
impl Component for A {
    type Subscriptions = NoSubscriptions;
    type Config = ();

    fn new(_: ()) -> Self {
        Self {}
    }

    fn update(&mut self, _: InputRefs<'_, Self>) {}
}

struct B {}
impl Component for B {
    type Subscriptions = NoSubscriptions;
    type Config = ();

    fn new(_: ()) -> Self {
        Self {}
    }

    fn update(&mut self, _: InputRefs<'_, Self>) {}
}

#[subscriptions]
struct Subscriptions {
    a: A,
    b: B
}

struct MyNode {}

impl Component for MyNode {
    type Subscriptions = Subscriptions;
    type Config = ();

    fn new(_: ()) -> Self {
        Self {}
    }

    fn update(&mut self, _: InputRefs<'_, Self>) {}
}

fn main() {
}
