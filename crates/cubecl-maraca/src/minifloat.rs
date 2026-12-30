//! Conversions for floats of 8 and 4 bits, given as their bits. The types themselves are in `cubecl-common`.

use core::cmp::Ordering;

macro_rules! minifloat {
    ($(#[$doc:meta])* $format:ident, $from_f64:ident, $to_f64:ident) => {
        // Written in Rattle: maraca_lib/src/minifloats.rt
        // An `f64` crosses as its bits. Results of 8 bits come back as a `u64`.
        unsafe extern "C" {
            safe fn $from_f64(value: u64) -> u64;
            safe fn $to_f64(code: u8) -> u64;
        }

        $(#[$doc])*
        pub mod $format {
            /// Round an [`prim@f64`] to this format
            pub fn from_f64(value: f64) -> u8 {
                super::$from_f64(value.to_bits()) as u8
            }

            /// Convert to [`prim@f64`], which is exact
            pub fn to_f64(bits: u8) -> f64 {
                f64::from_bits(super::$to_f64(bits))
            }
        }
    };
}

minifloat! {
    /// 8 bits, with 4 of exponent and 3 of digits. It rounds to the nearest value, and at most to 448.
    e4m3, e4m3_from_f64, e4m3_to_f64
}

minifloat! {
    /// 8 bits, with 5 of exponent and 2 of digits. It rounds to the nearest value, and at most to 57344.
    e5m2, e5m2_from_f64, e5m2_to_f64
}

minifloat! {
    /// 4 bits, with 2 of exponent and 1 of digits. It rounds to the nearest value, and at most to 6, as does a `NaN`.
    e2m1, e2m1_from_f64, e2m1_to_f64
}

minifloat! {
    /// 8 bits of exponent, without a sign. It rounds up, to a power of two from 2^-127 to 2^127.
    ue8m0, ue8m0_from_f64, ue8m0_to_f64
}

unsafe extern "C" {
    safe fn float8_compare(a: u8, b: u8) -> u32;
}

/// A total order for [`e4m3`] and [`e5m2`], like [`f64::total_cmp`]
pub fn total_cmp(a: u8, b: u8) -> Ordering {
    match float8_compare(a, b) {
        0 => Ordering::Less,
        1 => Ordering::Equal,
        _ => Ordering::Greater,
    }
}
