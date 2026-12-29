use core::{
    cmp::Ordering,
    fmt::{Debug, Display, Formatter},
    hash::{Hash, Hasher},
    num::FpCategory,
    ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Rem, RemAssign, Sub, SubAssign},
};

use bytemuck::{Pod, Zeroable};
// use num_traits::{Float, Num, NumCast, One, ToPrimitive, Zero};
use crate::num_traits::{Float, Num, NumCast, One, ToPrimitive, Zero};

// Written in Rattle: maraca_lib/src/floats.rt
// Floats cross as their bits. The maths takes and gives the bits of an `f32`.
unsafe extern "C" {
    safe fn float_floor(value: u32) -> u32;
    safe fn float_ceil(value: u32) -> u32;
    safe fn float_round(value: u32) -> u32;
    safe fn float_trunc(value: u32) -> u32;
    safe fn float_fract(value: u32) -> u32;
    safe fn float_abs(value: u32) -> u32;
    safe fn float_signum(value: u32) -> u32;
    safe fn float_recip(value: u32) -> u32;
    safe fn float_to_degrees(value: u32) -> u32;
    safe fn float_to_radians(value: u32) -> u32;
    safe fn float_sqrt(value: u32) -> u32;
    safe fn float_cbrt(value: u32) -> u32;
    safe fn float_exp(value: u32) -> u32;
    safe fn float_exp2(value: u32) -> u32;
    safe fn float_exp_m1(value: u32) -> u32;
    safe fn float_ln(value: u32) -> u32;
    safe fn float_log2(value: u32) -> u32;
    safe fn float_log10(value: u32) -> u32;
    safe fn float_ln_1p(value: u32) -> u32;
    safe fn float_sin(value: u32) -> u32;
    safe fn float_cos(value: u32) -> u32;
    safe fn float_tan(value: u32) -> u32;
    safe fn float_asin(value: u32) -> u32;
    safe fn float_acos(value: u32) -> u32;
    safe fn float_atan(value: u32) -> u32;
    safe fn float_sinh(value: u32) -> u32;
    safe fn float_cosh(value: u32) -> u32;
    safe fn float_tanh(value: u32) -> u32;
    safe fn float_asinh(value: u32) -> u32;
    safe fn float_acosh(value: u32) -> u32;
    safe fn float_atanh(value: u32) -> u32;

    safe fn float_powf(value: u32, other: u32) -> u32;
    safe fn float_log(value: u32, other: u32) -> u32;
    safe fn float_hypot(value: u32, other: u32) -> u32;
    safe fn float_atan2(value: u32, other: u32) -> u32;
    safe fn float_powi(value: u32, exponent: i32) -> u32;
    safe fn float_mul_add(value: u32, factor: u32, term: u32) -> u32;

    // These take the bits of an `f64`.
    safe fn float_ord_compare(a: u64, b: u64) -> u32;
    safe fn float_ord_key(value: u64) -> u64;
}

macro_rules! unary {
    ($($method:ident $rattle:ident;)*) => {$(
        fn $method(self) -> Self {
            Self::from_f32_bits($rattle(self.to_f32_bits()))
        }
    )*};
}

macro_rules! binary {
    ($($method:ident $rattle:ident;)*) => {$(
        fn $method(self, other: Self) -> Self {
            Self::from_f32_bits($rattle(self.to_f32_bits(), other.to_f32_bits()))
        }
    )*};
}

macro_rules! operator {
    ($float:ident, $Trait:ident $method:ident, $Assign:ident $assign:ident, $rattle:ident) => {
        impl $Trait for $float {
            type Output = Self;

            fn $method(self, other: Self) -> Self {
                Self($rattle(self.0, other.0) as u16)
            }
        }

        impl $Assign for $float {
            fn $assign(&mut self, other: Self) {
                *self = $Trait::$method(*self, other);
            }
        }
    };
}

macro_rules! half_float {
    (
        $(#[$doc:meta])*
        $float:ident,
        convert: $from_f32:ident, $from_f64:ident, $to_f32:ident, $to_f64:ident;
        arithmetic: $add:ident, $sub:ident, $mul:ident, $div:ident, $rem:ident, $neg:ident;
        order: $min:ident, $max:ident, $compare:ident, $classify:ident;
        bits: {
            $($(#[$bits_doc:meta])* $bits_name:ident = $bits:literal;)*
        }
        numbers: {
            $($(#[$number_doc:meta])* $number_name:ident: $number_ty:ty = $number:expr;)*
        }
    ) => {
        // Results of 16 bits come back as a `u32`.
        unsafe extern "C" {
            safe fn $from_f32(value: u32) -> u32;
            safe fn $from_f64(value: u64) -> u32;
            safe fn $to_f32(value: u16) -> u32;
            safe fn $to_f64(value: u16) -> u64;

            safe fn $add(a: u16, b: u16) -> u32;
            safe fn $sub(a: u16, b: u16) -> u32;
            safe fn $mul(a: u16, b: u16) -> u32;
            safe fn $div(a: u16, b: u16) -> u32;
            safe fn $rem(a: u16, b: u16) -> u32;
            safe fn $neg(value: u16) -> u32;

            safe fn $min(a: u16, b: u16) -> u32;
            safe fn $max(a: u16, b: u16) -> u32;
            safe fn $compare(a: u16, b: u16) -> u32;
            safe fn $classify(value: u16) -> u32;
        }

        $(#[$doc])*
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy, Default, Pod, Zeroable)]
        #[repr(transparent)]
        pub struct $float(u16);

        impl $float {
            $($(#[$bits_doc])* pub const $bits_name: Self = Self($bits);)*
            $($(#[$number_doc])* pub const $number_name: $number_ty = $number;)*

            /// The value with these bits
            pub const fn from_bits(bits: u16) -> Self {
                Self(bits)
            }

            /// The bits of this value
            pub const fn to_bits(self) -> u16 {
                self.0
            }

            /// The nearest value to an [`prim@f32`]
            pub fn from_f32(value: f32) -> Self {
                Self::from_f32_bits(value.to_bits())
            }

            /// The nearest value to an [`prim@f64`]
            pub fn from_f64(value: f64) -> Self {
                Self($from_f64(value.to_bits()) as u16)
            }

            /// Convert to [`prim@f32`], which is exact
            pub fn to_f32(self) -> f32 {
                f32::from_bits(self.to_f32_bits())
            }

            /// Convert to [`prim@f64`], which is exact
            pub fn to_f64(self) -> f64 {
                f64::from_bits($to_f64(self.0))
            }

            fn from_f32_bits(bits: u32) -> Self {
                Self($from_f32(bits) as u16)
            }

            fn to_f32_bits(self) -> u32 {
                $to_f32(self.0)
            }

            /// Whether this is `NaN`
            pub fn is_nan(self) -> bool {
                self.classify() == FpCategory::Nan
            }

            /// Whether this is positive or negative infinity
            pub fn is_infinite(self) -> bool {
                self.classify() == FpCategory::Infinite
            }

            /// Whether this is neither infinite nor `NaN`
            pub fn is_finite(self) -> bool {
                !matches!(self.classify(), FpCategory::Nan | FpCategory::Infinite)
            }

            /// Whether this is neither zero, subnormal, infinite nor `NaN`
            pub fn is_normal(self) -> bool {
                self.classify() == FpCategory::Normal
            }

            /// The category of this value
            pub fn classify(self) -> FpCategory {
                match $classify(self.0) & 7 {
                    0 => FpCategory::Nan,
                    1 => FpCategory::Infinite,
                    2 => FpCategory::Zero,
                    3 => FpCategory::Subnormal,
                    _ => FpCategory::Normal,
                }
            }

            /// Whether this has a minus sign, which zeros and `NaN` can have too
            pub fn is_sign_negative(self) -> bool {
                $classify(self.0) & 8 != 0
            }

            /// Whether this has no minus sign
            pub fn is_sign_positive(self) -> bool {
                !self.is_sign_negative()
            }

            /// The smaller value. It ignores a `NaN`, unless both are.
            pub fn min(self, other: Self) -> Self {
                Self($min(self.0, other.0) as u16)
            }

            /// The larger value. It ignores a `NaN`, unless both are.
            pub fn max(self, other: Self) -> Self {
                Self($max(self.0, other.0) as u16)
            }

            /// Restrict this to a range. `NaN` stays `NaN`.
            ///
            /// # Panics
            /// If `min > max`, or if either is `NaN`.
            pub fn clamp(self, min: Self, max: Self) -> Self {
                assert!(min <= max);
                if self < min {
                    min
                } else if self > max {
                    max
                } else {
                    self
                }
            }
        }

        operator!($float, Add add, AddAssign add_assign, $add);
        operator!($float, Sub sub, SubAssign sub_assign, $sub);
        operator!($float, Mul mul, MulAssign mul_assign, $mul);
        operator!($float, Div div, DivAssign div_assign, $div);
        operator!($float, Rem rem, RemAssign rem_assign, $rem);

        impl Neg for $float {
            type Output = Self;

            fn neg(self) -> Self {
                Self($neg(self.0) as u16)
            }
        }

        impl PartialEq for $float {
            fn eq(&self, other: &Self) -> bool {
                self.partial_cmp(other) == Some(Ordering::Equal)
            }
        }

        impl PartialOrd for $float {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                match $compare(self.0, other.0) {
                    0 => Some(Ordering::Less),
                    1 => Some(Ordering::Equal),
                    2 => Some(Ordering::Greater),
                    _ => None,
                }
            }
        }

        impl Debug for $float {
            fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
                Debug::fmt(&(*self).to_f32(), f)
            }
        }

        impl Display for $float {
            fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
                Display::fmt(&(*self).to_f32(), f)
            }
        }

        impl ToPrimitive for $float {
            fn to_i64(&self) -> Option<i64> {
                ToPrimitive::to_i64(&(*self).to_f32())
            }

            fn to_u64(&self) -> Option<u64> {
                ToPrimitive::to_u64(&(*self).to_f32())
            }

            fn to_f32(&self) -> Option<f32> {
                Some((*self).to_f32())
            }

            fn to_f64(&self) -> Option<f64> {
                Some((*self).to_f64())
            }
        }

        impl NumCast for $float {
            fn from<T: ToPrimitive>(n: T) -> Option<Self> {
                n.to_f32().map(Self::from_f32)
            }
        }

        impl Num for $float {
            // type FromStrRadixErr = <f32 as Num>::FromStrRadixErr;

            // fn from_str_radix(str: &str, radix: u32) -> Result<Self, Self::FromStrRadixErr> {
            //     Ok(Self::from_f32(<f32 as Num>::from_str_radix(str, radix)?))
            // }
        }

        impl One for $float {
            fn one() -> Self {
                Self::ONE
            }
        }

        impl Zero for $float {
            fn zero() -> Self {
                Self::ZERO
            }

            fn is_zero(&self) -> bool {
                *self == Self::ZERO
            }
        }

        // `Self::name` is the method above, not the one of the trait.
        impl Float for $float {
            fn nan() -> Self {
                Self::NAN
            }

            fn infinity() -> Self {
                Self::INFINITY
            }

            fn neg_infinity() -> Self {
                Self::NEG_INFINITY
            }

            fn neg_zero() -> Self {
                Self::NEG_ZERO
            }

            fn min_value() -> Self {
                Self::MIN
            }

            fn min_positive_value() -> Self {
                Self::MIN_POSITIVE
            }

            fn max_value() -> Self {
                Self::MAX
            }

            fn epsilon() -> Self {
                Self::EPSILON
            }

            fn is_nan(self) -> bool {
                Self::is_nan(self)
            }

            fn is_infinite(self) -> bool {
                Self::is_infinite(self)
            }

            fn is_finite(self) -> bool {
                Self::is_finite(self)
            }

            fn is_normal(self) -> bool {
                Self::is_normal(self)
            }

            fn classify(self) -> FpCategory {
                Self::classify(self)
            }

            fn is_sign_positive(self) -> bool {
                Self::is_sign_positive(self)
            }

            fn is_sign_negative(self) -> bool {
                Self::is_sign_negative(self)
            }

            fn min(self, other: Self) -> Self {
                Self::min(self, other)
            }

            fn max(self, other: Self) -> Self {
                Self::max(self, other)
            }

            fn clamp(self, min: Self, max: Self) -> Self {
                Self::clamp(self, min, max)
            }

            // fn abs_sub(self, other: Self) -> Self {
            //     Self::max(self - other, Self::ZERO)
            // }

            unary! {
                floor float_floor;
                ceil float_ceil;
                round float_round;
                trunc float_trunc;
                fract float_fract;
                abs float_abs;
                signum float_signum;
                recip float_recip;
                to_degrees float_to_degrees;
                to_radians float_to_radians;
                sqrt float_sqrt;
                cbrt float_cbrt;
                exp float_exp;
                exp2 float_exp2;
                exp_m1 float_exp_m1;
                ln float_ln;
                log2 float_log2;
                log10 float_log10;
                ln_1p float_ln_1p;
                sin float_sin;
                cos float_cos;
                tan float_tan;
                asin float_asin;
                acos float_acos;
                atan float_atan;
                sinh float_sinh;
                cosh float_cosh;
                tanh float_tanh;
                asinh float_asinh;
                acosh float_acosh;
                atanh float_atanh;
            }

            binary! {
                powf float_powf;
                log float_log;
                hypot float_hypot;
                atan2 float_atan2;
            }

            fn powi(self, n: i32) -> Self {
                Self::from_f32_bits(float_powi(self.to_f32_bits(), n))
            }

            fn mul_add(self, a: Self, b: Self) -> Self {
                Self::from_f32_bits(float_mul_add(
                    self.to_f32_bits(),
                    a.to_f32_bits(),
                    b.to_f32_bits(),
                ))
            }

            fn sin_cos(self) -> (Self, Self) {
                (Float::sin(self), Float::cos(self))
            }

            // fn integer_decode(self) -> (u64, i16, i8) {
            //     Float::integer_decode(self.to_f32())
            // }
        }
    };
}

half_float! {
    /// 16-bit float with 5 bits of exponent and 10 of digits (`binary16` in IEEE 754)
    f16,
    convert: f16_from_f32, f16_from_f64, f16_to_f32, f16_to_f64;
    arithmetic: f16_add, f16_sub, f16_mul, f16_div, f16_rem, f16_neg;
    order: f16_min, f16_max, f16_compare, f16_classify;
    bits: {
        /// Positive zero
        ZERO = 0x0000;
        /// Negative zero
        NEG_ZERO = 0x8000;
        /// One
        ONE = 0x3C00;
        /// Positive infinity
        INFINITY = 0x7C00;
        /// Negative infinity
        NEG_INFINITY = 0xFC00;
        /// Not a number
        NAN = 0x7E00;
        /// Largest finite value
        MAX = 0x7BFF;
        /// Smallest finite value
        MIN = 0xFBFF;
        /// Smallest positive normal value
        MIN_POSITIVE = 0x0400;
        /// Smallest positive value
        MIN_POSITIVE_SUBNORMAL = 0x0001;
        /// Difference between one and the next value above it
        EPSILON = 0x1400;
    }
    numbers: {
        /// [`Self::EPSILON`], for constants, which can't call Rattle
        EPSILON_F64: f64 = 0.0009765625;
        /// [`Self::MIN_POSITIVE`], for constants, which can't call Rattle
        MIN_POSITIVE_F64: f64 = 0.00006103515625;
        /// Decimal digits that survive a round trip
        DIGITS: u32 = 3;
        /// Binary digits, with the implied one
        MANTISSA_DIGITS: u32 = 11;
        /// Largest power of ten
        MAX_10_EXP: i32 = 4;
        /// One more than the largest power of two
        MAX_EXP: i32 = 16;
        /// Smallest normal power of ten
        MIN_10_EXP: i32 = -4;
        /// One more than the smallest normal power of two
        MIN_EXP: i32 = -13;
        /// Base of the exponent
        RADIX: u32 = 2;
    }
}

half_float! {
    /// 16-bit float with 8 bits of exponent and 7 of digits (`bfloat16`), the upper half of an `f32`
    bf16,
    convert: bf16_from_f32, bf16_from_f64, bf16_to_f32, bf16_to_f64;
    arithmetic: bf16_add, bf16_sub, bf16_mul, bf16_div, bf16_rem, bf16_neg;
    order: bf16_min, bf16_max, bf16_compare, bf16_classify;
    bits: {
        /// Positive zero
        ZERO = 0x0000;
        /// Negative zero
        NEG_ZERO = 0x8000;
        /// One
        ONE = 0x3F80;
        /// Positive infinity
        INFINITY = 0x7F80;
        /// Negative infinity
        NEG_INFINITY = 0xFF80;
        /// Not a number
        NAN = 0x7FC0;
        /// Largest finite value
        MAX = 0x7F7F;
        /// Smallest finite value
        MIN = 0xFF7F;
        /// Smallest positive normal value
        MIN_POSITIVE = 0x0080;
        /// Smallest positive value
        MIN_POSITIVE_SUBNORMAL = 0x0001;
        /// Difference between one and the next value above it
        EPSILON = 0x3C00;
    }
    numbers: {
        /// [`Self::EPSILON`], for constants, which can't call Rattle
        EPSILON_F64: f64 = 0.0078125;
        /// [`Self::MIN_POSITIVE`], for constants, which can't call Rattle
        MIN_POSITIVE_F64: f64 = f32::MIN_POSITIVE as f64;
        /// Decimal digits that survive a round trip
        DIGITS: u32 = 2;
        /// Binary digits, with the implied one
        MANTISSA_DIGITS: u32 = 8;
        /// Largest power of ten
        MAX_10_EXP: i32 = 38;
        /// One more than the largest power of two
        MAX_EXP: i32 = 128;
        /// Smallest normal power of ten
        MIN_10_EXP: i32 = -37;
        /// One more than the smallest normal power of two
        MIN_EXP: i32 = -125;
        /// Base of the exponent
        RADIX: u32 = 2;
    }
}

/// An [`prim@f64`] with a total order and a hash. -0 is below 0, and a `NaN` is beyond the infinity
/// of its sign.
#[derive(Clone, Copy, Debug)]
pub struct FloatOrd(pub f64);

impl PartialEq for FloatOrd {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for FloatOrd {}

impl PartialOrd for FloatOrd {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for FloatOrd {
    fn cmp(&self, other: &Self) -> Ordering {
        match float_ord_compare(self.0.to_bits(), other.0.to_bits()) {
            0 => Ordering::Less,
            1 => Ordering::Equal,
            _ => Ordering::Greater,
        }
    }
}

impl Hash for FloatOrd {
    fn hash<H: Hasher>(&self, state: &mut H) {
        float_ord_key(self.0.to_bits()).hash(state);
    }
}
