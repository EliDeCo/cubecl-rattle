#![no_std]
#![warn(missing_docs)]

//! # `CubeCL` Maraca Library
//!
//! The access point for the parts of `CubeCL` that are written in Rattle, in `maraca_lib`.

extern crate alloc;
extern crate std;

/// Memory for values that are kept until the end
pub mod arena;
/// Waiting for futures, and channels between them
pub mod r#async;
/// Floats written in decimal
pub mod decimal;
/// The rules behind the derives in `cubecl-derive`
pub mod derive;
/// 16-bit floats, and a total order for [`prim@f64`]
pub mod float;
/// Hashing helpers
pub mod hash;
/// Hash maps and sets
pub mod hashbrown;
// `heck.rs`, for changing the case of names, is not part of this crate: the macro crates include the file themselves.
/// Integer maths
pub mod integer;
/// Joining the items of an iterator into text
pub mod itertools;
/// Messages for whoever runs the program
pub mod log;
/// Conversions for floats of 8 and 4 bits
pub mod minifloat;
/// Traits for what number types have in common, and conversions between them
pub mod num_traits;
/// Lists that keep a few items in place
pub mod smallvec;
/// Repeating a macro for each length of tuple
pub mod tuples;
