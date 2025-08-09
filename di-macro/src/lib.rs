#![feature(let_chains)]

extern crate proc_macro;
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Type};
#[proc_macro_derive(Component, attributes(autowired))]
pub fn derive_component(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as DeriveInput);
    let ident = input.ident;
    let mut fields = vec![];
    let mut tys = vec![];
    let mut additional_fields = vec![];
    let mut additional_tys = vec![];
    if let Data::Struct(st) = input.data {
        'outer: for field in st.fields.iter() {
            for attr in field.attrs.iter() {
                if let Some(id) = &field.ident
                    && attr.path().is_ident("autowired")
                {
                    let ty = &field.ty;
                    let ty_name = match ty {
                        Type::Path(p) => p,
                        _ => unimplemented!(),
                    };
                    fields.push(id.clone());
                    tys.push(ty_name.clone());
                    continue 'outer;
                }
            }
            let id = &field.ident;
            let ty = &field.ty;
            additional_fields.push(id.clone());
            additional_tys.push(ty.clone());
        }
    }
    let tokens = quote! {
        impl rust_di::Bean for #ident {}
        impl #ident {
            fn new(context: &mut rust_di::Context, #(#additional_fields: #additional_tys)*) -> #ident {
                #(let #fields = context.get::<#tys>().unwrap();)*
                #ident {
                    #(#fields),*
                    #(#additional_fields),*
                }
            }
        }
    };
    TokenStream::from(tokens)
}
