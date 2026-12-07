use std::any::{Any, TypeId};
use std::collections::BTreeMap;

pub trait Config: Any {}

pub trait Configurable {
    type Config: Config;
}

#[derive(Default)]
pub struct ConfigMap(BTreeMap<TypeId, Box<dyn Config>>);

impl ConfigMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert<T: Configurable + 'static>(&mut self, config: T::Config) {
        self.0.insert(TypeId::of::<T>(), Box::new(config));
    }

    pub(crate) fn take<T: Configurable + 'static>(&mut self) -> Option<T::Config> {
        let config: Box<dyn Any> = self.0.remove(&TypeId::of::<T>())?;
        let config = config
            .downcast::<T::Config>()
            .expect("`insert` stores each config under its component's type");
        Some(*config)
    }
}
