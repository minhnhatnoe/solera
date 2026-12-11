use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Error, Result};

use crate::refs;

pub fn subscriptions(
    DeriveInput {
        ident,
        vis,
        generics,
        data,
        ..
    }: DeriveInput,
) -> Result<TokenStream> {
    let Data::Struct(data) = data else {
        return Err(Error::new_spanned(
            ident,
            "`Subscriptions` can only be derived for structs",
        ));
    };

    let lt = refs::lifetime();
    let (refs_ty, refs) = refs::input_refs(ident.clone(), vis, generics.clone(), data, lt.clone());
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    Ok(quote! {
        const _: () = {
            #refs

            impl #impl_generics ::solera::component::Subscriptions for #ident #ty_generics #where_clause {
                type InputRefs<#lt> = #refs_ty;
            }
        };
    })
}
