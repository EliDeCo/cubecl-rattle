use core::fmt::{Display, Formatter, Result, Write};
use std::string::ToString;

// Written in Rattle: maraca_lib/src/decimals.rt
unsafe extern "C" {
    // It takes the bits of an `f64`. The power of ten is in the upper 64 bits, and the digits are in the lower.
    safe fn float_to_decimal(value: u64, digits: usize) -> u128;
}

/// A float to write in decimal, with enough digits to read back the same value.
///
/// The layout is that of the `rustc_apfloat` crate. `{:#}` writes all digits if there is an exponent.
pub struct Decimal {
    value: f64,
    digits: i32,
}

impl Decimal {
    /// `mantissa_digits` is that of the format that the value comes from.
    pub fn new(value: f64, mantissa_digits: u32) -> Self {
        // 59 / 196 is just over log10(2).
        let digits = (2 + mantissa_digits * 59 / 196) as i32;
        Self { value, digits }
    }
}

impl Display for Decimal {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        if self.value.is_nan() {
            return f.write_str("NaN");
        }
        if self.value.is_infinite() {
            return f.write_str(if self.value > 0.0 { "+Inf" } else { "-Inf" });
        }
        if self.value.is_sign_negative() {
            f.write_char('-')?;
        }
        if self.value == 0.0 {
            return f.write_char('0');
        }

        let decimal = float_to_decimal(self.value.to_bits(), self.digits as usize);
        let exponent = (decimal >> 64) as i32;
        let digits = (decimal as u64).to_string();
        let count = digits.len() as i32;
        // The power of ten of the first digit
        let first = exponent + count - 1;

        let scientific = if exponent >= 0 {
            exponent > 3 || count + exponent > self.digits
        } else {
            first < -3
        };

        if scientific {
            let (start, rest) = digits.split_at(1);
            if f.alternate() {
                let width = self.digits as usize;
                write!(f, "{start}.{rest:0<width$}e{first:+03}")
            } else {
                let rest = if rest.is_empty() { "0" } else { rest };
                write!(f, "{start}.{rest}E{first:+}")
            }
        } else if exponent >= 0 {
            let width = (count + exponent) as usize;
            write!(f, "{digits:0<width$}")
        } else if first >= 0 {
            let (whole, fraction) = digits.split_at(first as usize + 1);
            write!(f, "{whole}.{fraction}")
        } else {
            let width = -exponent as usize;
            write!(f, "0.{digits:0>width$}")
        }
    }
}
