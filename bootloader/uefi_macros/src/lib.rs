use core::array::IntoIter;
use std::env::var;

use proc_macro::TokenStream;
use quote::{ToTokens, quote}; // Used to constract a expression into tokenstream
use syn::{
    Data, DeriveInput, Fields, GenericParam, Generics, Index, Variant, parse_macro_input,
    parse_quote,
    token::{Comma, Else, Token, Type},
};

#[proc_macro_derive(Iterator)]
pub fn derive_iter(input: TokenStream) -> TokenStream {
    // Let syn do some heavy lifting
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;
    let variants = get_enum_variants(&input.data);

    let tokens = quote! {
        impl Iterator for #name{

        }
    };
    tokens
}

#[inline]
fn get_enum_variants<'a>(data: &'a Data) -> Result<Vec<&'a Variant>, ()> {
    let variants = match &data {
        Data::Enum(v) => &v.variants,
        _ => return Err(()),
    };
    Ok(variants.iter().collect())
}

#[inline]
fn remove_bad_variants<'a, 'b>(
    origin: Vec<&'a Variant>,
    bad_variant: Vec<&'b Variant>,
) -> Vec<Variant> {
    origin
        .into_iter()
        .filter(|x| !bad_variant.iter().any(|n| n.ident == x.ident))
        .cloned()
        .collect()
}

// pub struct Variant {
//     pub attrs: Vec<Attribute>,                // #[...] and doc comments
//     pub ident: Ident,                         // the name
//     pub fields: Fields,                       // the data it carries
//     pub discriminant: Option<(Eq, Expr)>,     // explicit `= value`
// }
