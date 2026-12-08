use core::iter::Iterator;
use proc_macro::TokenStream;
use quote::quote;
use syn::parse::Parse;
use syn::{DeriveInput, parse_macro_input};

#[proc_macro_derive(Iterator)]
pub fn derive_iter(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as DeriveInput);
    ast.attrs
}
