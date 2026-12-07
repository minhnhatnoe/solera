use crate::{config::{Config, Configurable}, tree::Tree, subscription::Subscribable};

pub trait Subscriptions {
    type Tree: Tree;
    type InputRef<'a>: From<<Self::Tree as Tree>::OutputRef<'a>>;
}

pub trait Component: Sized + 'static {
    type Config: Config;

    type Subscriptions: Subscriptions;
    type Output;

    fn new(config: Self::Config) -> (Self, Self::Output);

    // TODO: Output is an enum with infallible variants
    fn update<'a>(&mut self, input: <Self::Subscriptions as Subscriptions>::InputRef<'a>, output: &mut Self::Output);
}

impl<T: Component> Configurable for T {
    type Config = T::Config;
}

impl<T: Component> Subscribable for T {
    type Subscriptions = <T::Subscriptions as Subscriptions>::Tree;
    type Output = T::Output;

    fn new(config: Self::Config) -> (T, T::Output) {
        Component::new(config)
    }

    fn update<'a>(&mut self, input: <Self::Subscriptions as Tree>::OutputRef<'a>, output: &mut Self::Output) {
        Component::update(self, input.into(), output);
    }
}
