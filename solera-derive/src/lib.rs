// AI-generated placeholder

mod attribute;
mod derive;
mod refs;

use proc_macro::TokenStream;
use syn::parse_macro_input;

/// Adds `#[derive(frunk::Generic, frunk::LabelledGeneric, solera::component::Subscriptions)]`.
///
/// The using crate must depend on `frunk_core` as well as `frunk`.
#[proc_macro_attribute]
pub fn subscriptions(args: TokenStream, item: TokenStream) -> TokenStream {
    attribute::subscriptions(args.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `solera::component::Subscriptions`, whose `InputRefs<'a>` is a
/// hidden copy of the struct with every field borrowed.
///
/// Assumes the struct also implements `frunk::Generic`.
#[proc_macro_derive(Subscriptions)]
pub fn derive_subscriptions(input: TokenStream) -> TokenStream {
    derive::subscriptions(parse_macro_input!(input))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
