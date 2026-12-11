use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, Result};

pub fn subscriptions(args: TokenStream, item: TokenStream) -> Result<TokenStream> {
    if !args.is_empty() {
        return Err(Error::new_spanned(
            args,
            "`#[subscriptions]` takes no arguments",
        ));
    }
    Ok(quote! {
        #[derive(::frunk::Generic, ::frunk::LabelledGeneric, ::solera::component::Subscriptions)]
        #item
    })
}
