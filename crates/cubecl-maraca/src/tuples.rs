//! Repeating a macro for each length of tuple.
//!
//! A macro can't make up names like `T0`, so they are written out here, once for each set of names in use. Rattle's
//! `core` does the same in its `impl_for_each_tuple`.

/// Calls a macro once for each length, from the first number to the second. For `T, t`, the calls get `(T0, t0)`,
/// then `(T0, t0), (T1, t1)`, and so on.
#[macro_export]
macro_rules! all_tuples {
    ($write:ident, 0, 16, T) => {
        $write!();
        $crate::grow_tuples! {
            $write [] [T0] [T1] [T2] [T3] [T4] [T5] [T6] [T7] [T8] [T9] [T10] [T11] [T12] [T13] [T14] [T15]
        }
    };
    ($write:ident, 1, 12, P) => {
        $crate::grow_tuples! { $write [] [P0] [P1] [P2] [P3] [P4] [P5] [P6] [P7] [P8] [P9] [P10] [P11] }
    };
    ($write:ident, 1, 12, T, t) => {
        $crate::grow_tuples! {
            $write [] [(T0, t0)] [(T1, t1)] [(T2, t2)] [(T3, t3)] [(T4, t4)] [(T5, t5)] [(T6, t6)] [(T7, t7)]
            [(T8, t8)] [(T9, t9)] [(T10, t10)] [(T11, t11)]
        }
    };
    ($write:ident, 2, 12, T, t) => {
        $crate::grow_tuples! {
            $write [(T0, t0)] [(T1, t1)] [(T2, t2)] [(T3, t3)] [(T4, t4)] [(T5, t5)] [(T6, t6)] [(T7, t7)]
            [(T8, t8)] [(T9, t9)] [(T10, t10)] [(T11, t11)]
        }
    };
    ($write:ident, 2, 12, T, t, o) => {
        $crate::grow_tuples! {
            $write [(T0, t0, o0)] [(T1, t1, o1)] [(T2, t2, o2)] [(T3, t3, o3)] [(T4, t4, o4)] [(T5, t5, o5)]
            [(T6, t6, o6)] [(T7, t7, o7)] [(T8, t8, o8)] [(T9, t9, o9)] [(T10, t10, o10)] [(T11, t11, o11)]
        }
    };
}

/// The same, with the position of each name: `(0, P0)`, then `(0, P0), (1, P1)`, and so on.
#[macro_export]
macro_rules! all_tuples_enumerated {
    ($write:ident, 1, 12, P) => {
        $crate::grow_tuples! {
            $write [] [(0, P0)] [(1, P1)] [(2, P2)] [(3, P3)] [(4, P4)] [(5, P5)] [(6, P6)] [(7, P7)] [(8, P8)]
            [(9, P9)] [(10, P10)] [(11, P11)]
        }
    };
}

/// For the macros above: adds one more to those in the first brackets, calls the macro, and goes on.
#[doc(hidden)]
#[macro_export]
macro_rules! grow_tuples {
    ($write:ident [$($done:tt)*]) => {};
    ($write:ident [] [$next:tt] $($later:tt)*) => {
        $write!($next);
        $crate::grow_tuples! { $write [$next] $($later)* }
    };
    ($write:ident [$($done:tt)+] [$next:tt] $($later:tt)*) => {
        $write!($($done)+, $next);
        $crate::grow_tuples! { $write [$($done)+, $next] $($later)* }
    };
}
