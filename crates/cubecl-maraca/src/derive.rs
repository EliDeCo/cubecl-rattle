//! The rules behind the derives in `cubecl-derive`, which only forwards to them.
//!
//! They are plain `macro_rules!`, so that they can move to Rattle as they are: there, `derive_new` becomes `new`,
//! and each rule starts with `derive()`. Rattle doesn't take attributes like `#[new(default)]` inside a type, so
//! these don't either. A type that needs more than this gets its code written out.

/// `new`, with the fields of a struct as its arguments.
#[macro_export]
macro_rules! derive_new {
    ($(#[$attr:meta])* $vis:vis struct $name:ident;) => {
        impl $name {
            /// Makes a new value.
            pub fn new() -> Self {
                Self
            }
        }
    };
    (
        $(#[$attr:meta])*
        $vis:vis struct $name:ident $(<$($life:lifetime),* $($param:ident $(: $bound:path)?),*>)?
        ($(#[$field_attr:meta])* $field_vis:vis $ty:ty $(,)?);
    ) => {
        impl $(<$($life,)* $($param $(: $bound)?,)*>)? $name $(<$($life,)* $($param,)*>)? {
            /// Makes a new value from what it holds.
            pub fn new(value: $ty) -> Self {
                Self(value)
            }
        }
    };
    (
        $(#[$attr:meta])*
        $vis:vis struct $name:ident $(<$($life:lifetime),* $($param:ident $(: $bound:path)?),*>)?
        { $($(#[$field_attr:meta])* $field_vis:vis $field:ident: $ty:ty),* $(,)? }
    ) => {
        impl $(<$($life,)* $($param $(: $bound)?,)*>)? $name $(<$($life,)* $($param,)*>)? {
            /// Makes a new value from its fields.
            pub fn new($($field: $ty),*) -> Self {
                Self { $($field),* }
            }
        }
    };
}

/// `From` what a wrapper holds, or what each variant of an enum holds. Variants without a value are left out.
#[macro_export]
macro_rules! derive_from {
    (
        $(#[$attr:meta])*
        $vis:vis struct $name:ident $(<$($param:ident $(: $bound:path)?),*>)?
        ($(#[$field_attr:meta])* $field_vis:vis $ty:ty $(,)?);
    ) => {
        impl $(<$($param $(: $bound)?,)*>)? core::convert::From<$ty> for $name $(<$($param,)*>)? {
            #[inline]
            fn from(value: $ty) -> Self {
                Self(value)
            }
        }
    };
    (
        $(#[$attr:meta])*
        $vis:vis enum $name:ident
        { $($(#[$variant_attr:meta])* $variant:ident $(($($ty:ty),* $(,)?))?),* $(,)? }
    ) => {
        $($($crate::derive_from_variant! { [$name] [$($ty),*] $variant })?)*
    };
    (
        $(#[$attr:meta])*
        $vis:vis enum $name:ident<$life:lifetime>
        { $($(#[$variant_attr:meta])* $variant:ident($ty:ty)),* $(,)? }
    ) => {
        $(
            impl<$life> core::convert::From<$ty> for $name<$life> {
                #[inline]
                fn from(value: $ty) -> Self {
                    Self::$variant(value)
                }
            }
        )*
    };
}

/// For `derive_from`: a variant with one value, or with two.
#[doc(hidden)]
#[macro_export]
macro_rules! derive_from_variant {
    ([$name:ident] [$ty:ty] $variant:ident) => {
        impl core::convert::From<$ty> for $name {
            #[inline]
            fn from(value: $ty) -> Self {
                Self::$variant(value)
            }
        }
    };
    ([$name:ident] [$first:ty, $second:ty] $variant:ident) => {
        impl core::convert::From<($first, $second)> for $name {
            #[inline]
            fn from(value: ($first, $second)) -> Self {
                Self::$variant(value.0, value.1)
            }
        }
    };
}

/// `Into` what a wrapper holds.
#[macro_export]
macro_rules! derive_into {
    (
        $(#[$attr:meta])*
        $vis:vis struct $name:ident($(#[$field_attr:meta])* $field_vis:vis $ty:ty $(,)?);
    ) => {
        impl core::convert::From<$name> for $ty {
            #[inline]
            fn from(value: $name) -> Self {
                value.0
            }
        }
    };
}

/// `Deref` to what a wrapper holds.
#[macro_export]
macro_rules! derive_deref {
    (
        $(#[$attr:meta])*
        $vis:vis struct $name:ident($(#[$field_attr:meta])* $field_vis:vis $ty:ty $(,)?);
    ) => {
        impl core::ops::Deref for $name {
            type Target = $ty;

            #[inline]
            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }
    };
}

/// `DerefMut` to what a wrapper holds.
#[macro_export]
macro_rules! derive_deref_mut {
    (
        $(#[$attr:meta])*
        $vis:vis struct $name:ident($(#[$field_attr:meta])* $field_vis:vis $ty:ty $(,)?);
    ) => {
        impl core::ops::DerefMut for $name {
            #[inline]
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.0
            }
        }
    };
}
