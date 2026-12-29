//! The macros and levels of the `log` crate that `CubeCL` uses.
//!
//! Temporary, until the code that uses them is in Rattle too. Rattle's standard library has the same `LazyLock`,
//! `env::var` and `eprintln!`. The `rattle_log` seed only formats a line, and has no macros or output.
//!
//! Nothing is shown unless the environment variable `CUBECL_LOG` has the name of the least important level to show,
//! such as `warn`. The messages go to stderr.

use core::fmt::Arguments;
use std::io::Write;
use std::sync::LazyLock;

pub use crate::{
    __debug as debug, __error as error, __info as info, __log as log, __trace as trace,
    __warn as warn,
};

/// How important a message is, from the least to the most. The names are those of the `rattle_log` seed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Every step
    Trace,
    /// For finding bugs
    Debug,
    /// Worth knowing
    Info,
    /// Something is wrong, but the work goes on
    Warn,
    /// Something failed
    Error,
}

impl Level {
    /// The name in lower case
    pub fn name(&self) -> &'static str {
        match self {
            Level::Trace => "trace",
            Level::Debug => "debug",
            Level::Info => "info",
            Level::Warn => "warn",
            Level::Error => "error",
        }
    }

    /// The level with this name
    pub fn parse(text: &str) -> Option<Level> {
        match text {
            "trace" => Some(Level::Trace),
            "debug" => Some(Level::Debug),
            "info" => Some(Level::Info),
            "warn" => Some(Level::Warn),
            "error" => Some(Level::Error),
            _ => None,
        }
    }
}

/// The least important level to show, if any
static LEAST: LazyLock<Option<Level>> =
    LazyLock::new(|| Level::parse(&std::env::var("CUBECL_LOG").ok()?));

/// Whether messages of this level are shown.
pub fn enabled(level: Level) -> bool {
    LEAST.is_some_and(|least| level >= least)
}

/// Shows a message. `target` is the part of the program that it comes from.
pub fn write(level: Level, target: &str, message: Arguments<'_>) {
    // `eprintln!` would panic if stderr is closed.
    let _ = writeln!(std::io::stderr(), "[{} {target}] {message}", level.name());
}

// The macros only work out a message if it is shown.

#[doc(hidden)]
#[macro_export]
macro_rules! __log {
    (target: $target:expr, $level:expr, $($message:tt)+) => {{
        let level = $level;
        if $crate::log::enabled(level) {
            $crate::log::write(level, $target, ::core::format_args!($($message)+));
        }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __error {
    ($($message:tt)+) => {
        $crate::__log!(target: ::core::module_path!(), $crate::log::Level::Error, $($message)+)
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __warn {
    ($($message:tt)+) => {
        $crate::__log!(target: ::core::module_path!(), $crate::log::Level::Warn, $($message)+)
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __info {
    ($($message:tt)+) => {
        $crate::__log!(target: ::core::module_path!(), $crate::log::Level::Info, $($message)+)
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __debug {
    ($($message:tt)+) => {
        $crate::__log!(target: ::core::module_path!(), $crate::log::Level::Debug, $($message)+)
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __trace {
    ($($message:tt)+) => {
        $crate::__log!(target: ::core::module_path!(), $crate::log::Level::Trace, $($message)+)
    };
}
