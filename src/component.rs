use crate::{config::{Config, Configurable}, subscription::{Subscribable, SubscriptionSet}};

pub trait Component: Sized {
    type Config: Config;

    type Subscriptions: SubscriptionSet;
    type Output;

    fn new(config: Self::Config) -> (Self, Self::Output);

    // TODO: Output is an enum with infallible variants
    fn update(input: impl From<<Self::Subscriptions as SubscriptionSet>::Output>, output: &mut Self::Output);
}

impl<T: Component> Configurable for T {
    type Config = T::Config;
}

impl<T: Component> Subscribable for T {
    type Subscriptions = T::Subscriptions;
    type Output = T::Output;

    fn new(config: Self::Config) -> (T, T::Output) {
        Self::new(config)
    }
}
