//! The parts of the `num-traits` crate that `CubeCL` uses.
//!
//! Temporary, until the code that uses them is in Rattle too. The names are those of the `num_traits` seed, and of
//! `all_num_traits` for floats. Conversions that can fail are decided in Rattle.

use core::num::FpCategory;
use core::ops::{
    Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Rem, RemAssign, Sub, SubAssign,
};

/// Where the seed keeps the conversions
pub mod cast {
    pub use super::{AsPrimitive, NumCast, ToPrimitive};
}

// ---- Zero and one

/// Numbers that have a zero.
pub trait Zero: Sized + Add<Self, Output = Self> {
    /// Zero
    fn zero() -> Self;

    /// Whether this is zero.
    fn is_zero(&self) -> bool;
}

/// Numbers that have a one.
pub trait One: Sized + Mul<Self, Output = Self> {
    /// One
    fn one() -> Self;

    /// Whether this is one.
    fn is_one(&self) -> bool
    where
        Self: PartialEq,
    {
        *self == Self::one()
    }
}

// ---- Arithmetic

/// Numbers with the basic arithmetic. The seed's also has `from_str_radix`, which nothing here needs.
pub trait Num: PartialEq + Zero + One + NumOps {}

/// `+`, `-`, `*`, `/` and `%`
pub trait NumOps<Rhs = Self, Output = Self>:
    Add<Rhs, Output = Output>
    + Sub<Rhs, Output = Output>
    + Mul<Rhs, Output = Output>
    + Div<Rhs, Output = Output>
    + Rem<Rhs, Output = Output>
{
}

impl<T, Rhs, Output> NumOps<Rhs, Output> for T where
    T: Add<Rhs, Output = Output>
        + Sub<Rhs, Output = Output>
        + Mul<Rhs, Output = Output>
        + Div<Rhs, Output = Output>
        + Rem<Rhs, Output = Output>
{
}

/// `+=`, `-=`, `*=`, `/=` and `%=`
pub trait NumAssignOps<Rhs = Self>:
    AddAssign<Rhs> + SubAssign<Rhs> + MulAssign<Rhs> + DivAssign<Rhs> + RemAssign<Rhs>
{
}

impl<T, Rhs> NumAssignOps<Rhs> for T where
    T: AddAssign<Rhs> + SubAssign<Rhs> + MulAssign<Rhs> + DivAssign<Rhs> + RemAssign<Rhs>
{
}

/// A [`Num`] that can also be changed in place.
pub trait NumAssign: Num + NumAssignOps {}

impl<T> NumAssign for T where T: Num + NumAssignOps {}

macro_rules! numbers {
    ($($Number:ident)*) => {$(
        impl Zero for $Number {
            #[inline]
            fn zero() -> Self {
                0 as Self
            }

            #[inline]
            fn is_zero(&self) -> bool {
                *self == Self::zero()
            }
        }

        impl One for $Number {
            #[inline]
            fn one() -> Self {
                1 as Self
            }
        }

        impl Num for $Number {}
    )*};
}

numbers!(isize i8 i16 i32 i64 usize u8 u16 u32 u64 f32 f64);

// ---- Conversions

/// Conversions to the built-in numbers. They give `None` if the value is out of range, and drop any fraction.
#[allow(missing_docs)]
pub trait ToPrimitive {
    fn to_i64(&self) -> Option<i64>;

    fn to_u64(&self) -> Option<u64>;

    #[inline]
    fn to_isize(&self) -> Option<isize> {
        self.to_i64()?.to_isize()
    }

    #[inline]
    fn to_i8(&self) -> Option<i8> {
        self.to_i64()?.to_i8()
    }

    #[inline]
    fn to_i16(&self) -> Option<i16> {
        self.to_i64()?.to_i16()
    }

    #[inline]
    fn to_i32(&self) -> Option<i32> {
        self.to_i64()?.to_i32()
    }

    #[inline]
    fn to_i128(&self) -> Option<i128> {
        self.to_i64()?.to_i128()
    }

    #[inline]
    fn to_usize(&self) -> Option<usize> {
        self.to_u64()?.to_usize()
    }

    #[inline]
    fn to_u8(&self) -> Option<u8> {
        self.to_u64()?.to_u8()
    }

    #[inline]
    fn to_u16(&self) -> Option<u16> {
        self.to_u64()?.to_u16()
    }

    #[inline]
    fn to_u32(&self) -> Option<u32> {
        self.to_u64()?.to_u32()
    }

    #[inline]
    fn to_f32(&self) -> Option<f32> {
        self.to_f64()?.to_f32()
    }

    #[inline]
    fn to_f64(&self) -> Option<f64> {
        match self.to_i64() {
            Some(value) => value.to_f64(),
            None => self.to_u64()?.to_f64(),
        }
    }
}

// Written in Rattle: maraca_lib/src/conversions.rt
unsafe extern "C" {
    safe fn int_to_isize(value: i128) -> i128;
    safe fn int_to_i8(value: i128) -> i128;
    safe fn int_to_i16(value: i128) -> i128;
    safe fn int_to_i32(value: i128) -> i128;
    safe fn int_to_i64(value: i128) -> i128;
    safe fn int_to_usize(value: i128) -> i128;
    safe fn int_to_u8(value: i128) -> i128;
    safe fn int_to_u16(value: i128) -> i128;
    safe fn int_to_u32(value: i128) -> i128;
    safe fn int_to_u64(value: i128) -> i128;
    // This one takes the bits of an `f64`.
    safe fn float_to_i128(value: u64) -> i128;
}

/// Rattle gives `i128::MAX` for `None`.
#[inline]
fn some_value(result: i128) -> Option<i128> {
    (result != i128::MAX).then_some(result)
}

macro_rules! to_floats {
    () => {
        #[inline]
        fn to_f32(&self) -> Option<f32> {
            Some(*self as f32)
        }

        #[inline]
        fn to_f64(&self) -> Option<f64> {
            Some(*self as f64)
        }
    };
}

macro_rules! integers_to_primitive {
    ($($From:ident)* => $methods:tt) => {$(
        integers_to_primitive!(@ $From $methods);
    )*};
    (@ $From:ident { $($method:ident $To:ident $rattle:ident;)* }) => {
        impl ToPrimitive for $From {
            $(
                #[inline]
                fn $method(&self) -> Option<$To> {
                    some_value($rattle(*self as i128)).map(|value| value as $To)
                }
            )*

            #[inline]
            fn to_i128(&self) -> Option<i128> {
                Some(*self as i128)
            }

            to_floats!();
        }
    };
}

integers_to_primitive! {
    isize i8 i16 i32 i64 i128 usize u8 u16 u32 u64 => {
        to_isize isize int_to_isize;
        to_i8 i8 int_to_i8;
        to_i16 i16 int_to_i16;
        to_i32 i32 int_to_i32;
        to_i64 i64 int_to_i64;
        to_usize usize int_to_usize;
        to_u8 u8 int_to_u8;
        to_u16 u16 int_to_u16;
        to_u32 u32 int_to_u32;
        to_u64 u64 int_to_u64;
    }
}

macro_rules! floats_to_primitive {
    ($($From:ident)* => $methods:tt) => {$(
        floats_to_primitive!(@ $From $methods);
    )*};
    (@ $From:ident { $($method:ident $To:ident;)* }) => {
        impl ToPrimitive for $From {
            $(
                #[inline]
                fn $method(&self) -> Option<$To> {
                    self.to_i128()?.$method()
                }
            )*

            #[inline]
            fn to_i128(&self) -> Option<i128> {
                some_value(float_to_i128((*self as f64).to_bits()))
            }

            to_floats!();
        }
    };
}

floats_to_primitive! {
    f32 f64 => {
        to_isize isize;
        to_i8 i8;
        to_i16 i16;
        to_i32 i32;
        to_i64 i64;
        to_usize usize;
        to_u8 u8;
        to_u16 u16;
        to_u32 u32;
        to_u64 u64;
    }
}

/// Numbers that can be made from any other number.
pub trait NumCast: Sized + ToPrimitive {
    /// `None` if the value is out of range. The seed's needs a `T` that is `Copy`.
    fn from<T: ToPrimitive>(n: T) -> Option<Self>;
}

macro_rules! num_cast {
    ($($To:ident $method:ident;)*) => {$(
        impl NumCast for $To {
            #[inline]
            fn from<T: ToPrimitive>(n: T) -> Option<Self> {
                n.$method()
            }
        }
    )*};
}

num_cast! {
    isize to_isize;
    i8 to_i8;
    i16 to_i16;
    i32 to_i32;
    i64 to_i64;
    usize to_usize;
    u8 to_u8;
    u16 to_u16;
    u32 to_u32;
    u64 to_u64;
    f32 to_f32;
    f64 to_f64;
}

/// Conversions that never fail, as with `as`.
pub trait AsPrimitive<T: Copy + 'static>: Copy + 'static {
    /// `self as T`
    fn as_(self) -> T;
}

macro_rules! as_primitive {
    ($($To:ident)*) => {$(
        impl AsPrimitive<$To> for i128 {
            #[inline]
            fn as_(self) -> $To {
                self as $To
            }
        }
    )*};
}

as_primitive!(isize i8 i16 i32 i64 usize u8 u16 u32 u64);

// ---- Limits

/// Keeps a value between two others. As in the Rust crate, debug builds check the limits, which the seed doesn't.
#[inline]
pub fn clamp<T: PartialOrd>(input: T, min: T, max: T) -> T {
    debug_assert!(min <= max, "min must be less than or equal to max");
    if input < min {
        min
    } else if input > max {
        max
    } else {
        input
    }
}

/// The greater of the two, or `input` if it is NaN.
#[inline]
#[allow(clippy::eq_op)]
pub fn clamp_min<T: PartialOrd>(input: T, min: T) -> T {
    debug_assert!(min == min, "min must not be NAN");
    if input < min { min } else { input }
}

/// The lesser of the two, or `input` if it is NaN.
#[inline]
#[allow(clippy::eq_op)]
pub fn clamp_max<T: PartialOrd>(input: T, max: T) -> T {
    debug_assert!(max == max, "max must not be NAN");
    if input > max { max } else { input }
}

// ---- Floats

/// What floats can do. Each method does what the one of [`prim@f32`] with the same name does.
///
/// The Rust crate's also has `abs_sub`, `integer_decode` and a few more, which nothing here needs.
#[allow(missing_docs)]
pub trait Float: Num + NumCast + Copy + PartialOrd + Neg<Output = Self> {
    fn nan() -> Self;
    fn infinity() -> Self;
    fn neg_infinity() -> Self;
    fn neg_zero() -> Self;
    fn min_value() -> Self;
    fn min_positive_value() -> Self;
    fn max_value() -> Self;

    fn epsilon() -> Self {
        <Self as NumCast>::from(f32::EPSILON).expect("every float can hold this")
    }

    fn is_nan(self) -> bool;
    fn is_infinite(self) -> bool;
    fn is_finite(self) -> bool;
    fn is_normal(self) -> bool;
    fn classify(self) -> FpCategory;
    fn is_sign_positive(self) -> bool;
    fn is_sign_negative(self) -> bool;

    fn floor(self) -> Self;
    fn ceil(self) -> Self;
    fn round(self) -> Self;
    fn trunc(self) -> Self;
    fn fract(self) -> Self;
    fn abs(self) -> Self;
    fn signum(self) -> Self;
    fn recip(self) -> Self;
    fn mul_add(self, a: Self, b: Self) -> Self;
    fn max(self, other: Self) -> Self;
    fn min(self, other: Self) -> Self;

    fn clamp(self, min: Self, max: Self) -> Self {
        clamp(self, min, max)
    }

    fn powi(self, n: i32) -> Self;
    fn powf(self, n: Self) -> Self;
    fn sqrt(self) -> Self;
    fn cbrt(self) -> Self;
    fn hypot(self, other: Self) -> Self;
    fn exp(self) -> Self;
    fn exp2(self) -> Self;
    fn exp_m1(self) -> Self;
    fn ln(self) -> Self;
    fn log(self, base: Self) -> Self;
    fn log2(self) -> Self;
    fn log10(self) -> Self;
    fn ln_1p(self) -> Self;

    fn to_degrees(self) -> Self {
        let half_pi = Self::zero().acos();
        let ninety = <Self as NumCast>::from(90u8).expect("every float can hold this");
        self * ninety / half_pi
    }

    fn to_radians(self) -> Self {
        let half_pi = Self::zero().acos();
        let ninety = <Self as NumCast>::from(90u8).expect("every float can hold this");
        self * half_pi / ninety
    }

    fn sin(self) -> Self;
    fn cos(self) -> Self;
    fn tan(self) -> Self;
    fn asin(self) -> Self;
    fn acos(self) -> Self;
    fn atan(self) -> Self;
    fn atan2(self, other: Self) -> Self;
    fn sin_cos(self) -> (Self, Self);
    fn sinh(self) -> Self;
    fn cosh(self) -> Self;
    fn tanh(self) -> Self;
    fn asinh(self) -> Self;
    fn acosh(self) -> Self;
    fn atanh(self) -> Self;
}

// `Self::name` is the built-in method, not the one of the trait.
macro_rules! built_in {
    ($($method:ident($($arg:ident: $Arg:ty),*) -> $Out:ty;)*) => {$(
        #[inline]
        fn $method(self $(, $arg: $Arg)*) -> $Out {
            Self::$method(self $(, $arg)*)
        }
    )*};
}

macro_rules! floats {
    ($($Float:ident)*) => {$(
        impl Float for $Float {
            #[inline]
            fn nan() -> Self {
                Self::NAN
            }

            #[inline]
            fn infinity() -> Self {
                Self::INFINITY
            }

            #[inline]
            fn neg_infinity() -> Self {
                Self::NEG_INFINITY
            }

            #[inline]
            fn neg_zero() -> Self {
                -0.0
            }

            #[inline]
            fn min_value() -> Self {
                Self::MIN
            }

            #[inline]
            fn min_positive_value() -> Self {
                Self::MIN_POSITIVE
            }

            #[inline]
            fn max_value() -> Self {
                Self::MAX
            }

            #[inline]
            fn epsilon() -> Self {
                Self::EPSILON
            }

            built_in! {
                is_nan() -> bool;
                is_infinite() -> bool;
                is_finite() -> bool;
                is_normal() -> bool;
                classify() -> FpCategory;
                is_sign_positive() -> bool;
                is_sign_negative() -> bool;
                floor() -> Self;
                ceil() -> Self;
                round() -> Self;
                trunc() -> Self;
                fract() -> Self;
                abs() -> Self;
                signum() -> Self;
                recip() -> Self;
                mul_add(a: Self, b: Self) -> Self;
                max(other: Self) -> Self;
                min(other: Self) -> Self;
                powi(n: i32) -> Self;
                powf(n: Self) -> Self;
                sqrt() -> Self;
                cbrt() -> Self;
                hypot(other: Self) -> Self;
                exp() -> Self;
                exp2() -> Self;
                exp_m1() -> Self;
                ln() -> Self;
                log(base: Self) -> Self;
                log2() -> Self;
                log10() -> Self;
                ln_1p() -> Self;
                to_degrees() -> Self;
                to_radians() -> Self;
                sin() -> Self;
                cos() -> Self;
                tan() -> Self;
                asin() -> Self;
                acos() -> Self;
                atan() -> Self;
                atan2(other: Self) -> Self;
                sin_cos() -> (Self, Self);
                sinh() -> Self;
                cosh() -> Self;
                tanh() -> Self;
                asinh() -> Self;
                acosh() -> Self;
                atanh() -> Self;
            }
        }
    )*};
}

floats!(f32 f64);
