use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::{
    Data, DataStruct, DeriveInput, Field, GenericParam, Generics, Ident, Lifetime, LifetimeParam,
    Visibility, parse_quote,
};

/// The borrow lifetime: an unusual name so it can't clash with the struct's own.
pub fn lifetime() -> Lifetime {
    Lifetime::new("'__solera", Span::call_site())
}

/// `{name}SoleraRefs`, the struct `name` with every field borrowed for `lt`:
/// Returns the type's name and its definition.
/// Used to generate the actual input struct (of references) for Components.
pub fn input_refs(
    name: Ident,
    vis: Visibility,
    mut generics: Generics,
    DataStruct {
        struct_token,
        mut fields,
        semi_token,
    }: DataStruct,
    lt: Lifetime,
) -> (TokenStream, DeriveInput) {
    let ident = format_ident!("{name}SoleraRefs");
    for Field { attrs, ty, .. } in fields.iter_mut() {
        attrs.clear();
        *ty = parse_quote!(&#lt #ty);
    }
    // An unused lifetime parameter is an error.
    if !fields.is_empty() {
        generics
            .params
            .insert(0, GenericParam::Lifetime(LifetimeParam::new(lt)));
    }

    let ty = {
        let (_, args, _) = generics.split_for_impl();
        quote! { #ident #args }
    };
    let refs = DeriveInput {
        attrs: vec![parse_quote!(#[derive(::frunk::Generic)])],
        vis,
        ident,
        generics,
        data: Data::Struct(DataStruct {
            struct_token,
            fields,
            semi_token,
        }),
    };

    (ty, refs)
}
