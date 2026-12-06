use std::any::Any;

pub trait Config: Any {}

pub trait Configurable {
    type Config: Config;
}
