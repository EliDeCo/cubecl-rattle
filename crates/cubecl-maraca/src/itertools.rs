//! The one method of the `itertools` crate that `CubeCL` uses.
//!
//! Temporary, until the code that uses it is in Rattle too. Rattle's standard library has the same
//! `to_string`, `collect` and `join`, so this body can be used there as it is.

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::Display;

/// Adds [`join`](Itertools::join) to every iterator.
pub trait Itertools: Iterator {
    /// The text of each remaining item, with `separator` between each two.
    fn join(&mut self, separator: &str) -> String
    where
        Self::Item: Display,
    {
        let texts: Vec<String> = self.map(|item| item.to_string()).collect();
        texts.join(separator)
    }
}

impl<I: Iterator + ?Sized> Itertools for I {}
