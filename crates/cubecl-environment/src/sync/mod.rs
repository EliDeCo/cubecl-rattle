mod base;

pub use base::*;

/// Re-entrant locking primitives, available in std environments without threads.
// #[cfg(feature = "std")]
#[cfg(all(feature = "std", not(multi_threading)))]
pub mod reentrant;
