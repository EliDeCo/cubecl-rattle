#![warn(missing_docs)]

//! # `CubeCL` Derive Library
//!
//! Lets `#[derive(..)]` use the rules in `cubecl-maraca`, in `derive.rs`. Nothing is decided here: stable Rust
//! can't write a derive with `macro_rules!` yet, so each of these only hands the type to its rules.
//!
//! Rattle can (`derive() (..) => { .. }`), so this crate can go once the types that use it are in Rattle.

use proc_macro::{Delimiter, Group, TokenStream, TokenTree};

/// Calls the rules of that name in `cubecl-maraca` with the type.
fn forward(rules: &str, item: TokenStream) -> TokenStream {
    let mut call: TokenStream = format!("::cubecl_maraca::{rules}!")
        .parse()
        .expect("the path of a macro");
    call.extend([TokenTree::from(Group::new(Delimiter::Brace, item))]);
    call
}

/// A function `new` that takes the fields of a struct.
#[proc_macro_derive(new)]
pub fn new(item: TokenStream) -> TokenStream {
    forward("derive_new", item)
}

/// `From` what a wrapper holds, or what each variant of an enum holds.
#[proc_macro_derive(From)]
pub fn from(item: TokenStream) -> TokenStream {
    forward("derive_from", item)
}

/// `Into` what a wrapper holds.
#[proc_macro_derive(Into)]
pub fn into(item: TokenStream) -> TokenStream {
    forward("derive_into", item)
}

/// `Deref` to what a wrapper holds.
#[proc_macro_derive(Deref)]
pub fn deref(item: TokenStream) -> TokenStream {
    forward("derive_deref", item)
}

/// `DerefMut` to what a wrapper holds.
#[proc_macro_derive(DerefMut)]
pub fn deref_mut(item: TokenStream) -> TokenStream {
    forward("derive_deref_mut", item)
}
