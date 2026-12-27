//! The one method of the `num-integer` crate that `CubeCL` uses.

// Written in Rattle: maraca_lib/src/integers.rt
unsafe extern "C" {
    safe fn int_mod_floor(value: i64, other: i64) -> i64;
}

/// Adds [`mod_floor`](Integer::mod_floor) to the signed integers.
pub trait Integer {
    /// What is left after dividing by `other` and rounding down. It has the sign of `other`.
    ///
    /// # Panics
    ///
    /// Where `%` does: if `other` is 0, or if it is -1 and `self` is the least value.
    fn mod_floor(&self, other: &Self) -> Self;
}

macro_rules! integer {
    ($($Int:ty)*) => {$(
        impl Integer for $Int {
            fn mod_floor(&self, other: &Self) -> Self {
                // A panic in Rattle would end the whole program, so this one comes first.
                assert!(
                    self.checked_rem(*other).is_some(),
                    "attempt to divide by zero, or with overflow"
                );
                int_mod_floor(i64::from(*self), i64::from(*other)) as $Int
            }
        }
    )*};
}

integer!(i8 i16 i32 i64);
