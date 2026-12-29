// #[cfg(not(feature = "std"))]
// use spin::{Mutex as MutexImported, MutexGuard, Once as OnceImported, RwLock as RwLockImported};
// #[cfg(feature = "std")]
// use std::sync::{
//     Mutex as MutexImported, MutexGuard, OnceLock as OnceImported, RwLock as RwLockImported,
// };
use std::sync::{Mutex as MutexImported, OnceLock as OnceImported, RwLock as RwLockImported};

// #[cfg(not(feature = "std"))]
// pub use spin::{LazyLock, RwLockReadGuard, RwLockWriteGuard};
// #[cfg(feature = "std")]
// pub use std::sync::{LazyLock, RwLockReadGuard, RwLockWriteGuard};
pub use std::sync::{LazyLock, MutexGuard, RwLockReadGuard, RwLockWriteGuard};

// /// A spin-based one-time initialization cell, identical on every target.
// ///
// /// Prefer [`SyncOnceCell`] for plain lazy initialization; use this when the
// /// fallible [`spin::Once::try_call_once`] API is needed.
// pub use spin::Once;

#[cfg(target_has_atomic = "ptr")]
pub use alloc::sync::Arc;
#[cfg(not(target_has_atomic = "ptr"))]
pub use portable_atomic_util::Arc;

#[cfg(target_has_atomic = "ptr")]
pub use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicUsize, Ordering};
#[cfg(not(target_has_atomic = "ptr"))]
pub use portable_atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicUsize, Ordering};

// No `AtomicU64`: `target_has_atomic = "ptr"` says nothing about 64-bit
// atomics, and a 32-bit target can have pointer-width CAS without them
// (thumbv7m). Its one user is behind `stream_local`, which is `std`, and every
// std target has them — so it takes `core`'s directly rather than making this
// shim carry a width it cannot provide on both arms.

/// A mutual exclusion primitive useful for protecting shared data
///
/// This mutex will block threads waiting for the lock to become available. The
/// mutex can also be statically initialized or created via a [`Mutex::new`]
///
/// [Mutex] wrapper around `std::sync::Mutex` that ignores poisoning
#[derive(Debug, Default)]
pub struct Mutex<T> {
    inner: MutexImported<T>,
}

impl<T> Mutex<T> {
    /// Creates a new mutex in an unlocked state ready for use.
    #[inline(always)]
    pub const fn new(value: T) -> Self {
        Self {
            inner: MutexImported::new(value),
        }
    }

    /// Locks the mutex blocking the current thread until it is able to do so.
    ///
    /// Locking cannot fail, so no `Result` is returned. A poisoned lock is
    /// recovered rather than reported: a panic under a guard must not turn
    /// every later lock into a panic.
    #[inline(always)]
    pub fn lock(&self) -> MutexGuard<'_, T> {
        // #[cfg(not(feature = "std"))]
        // {
        //     self.inner.lock()
        // }
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Consumes the mutex, returning the value it protected. A poisoned lock
    /// is recovered, as in [`lock`](Self::lock).
    #[inline(always)]
    pub fn into_inner(self) -> T {
        // #[cfg(not(feature = "std"))]
        // {
        //     self.inner.into_inner()
        // }
        self.inner
            .into_inner()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// A reader-writer lock which is exclusively locked for writing or shared for reading.
/// This reader-writer lock will block threads waiting for the lock to become available.
/// The lock can also be statically initialized or created via a [`RwLock::new`]
/// [`RwLock`] wrapper around `std::sync::RwLock` that ignores poisoning
#[derive(Debug)]
pub struct RwLock<T> {
    inner: RwLockImported<T>,
}

impl<T> RwLock<T> {
    /// Creates a new reader-writer lock in an unlocked state ready for use.
    #[inline(always)]
    pub const fn new(value: T) -> Self {
        Self {
            inner: RwLockImported::new(value),
        }
    }

    /// Locks this rwlock with shared read access, blocking the current thread
    /// until it can be acquired.
    ///
    /// Poisoning is recovered, never reported; see [`Mutex::lock`].
    #[inline(always)]
    pub fn read(&self) -> RwLockReadGuard<'_, T> {
        // #[cfg(not(feature = "std"))]
        // {
        //     self.inner.read()
        // }
        self.inner
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Locks this rwlock with exclusive write access, blocking the current thread
    /// until it can be acquired.
    ///
    /// Poisoning is recovered, never reported; see [`Mutex::lock`].
    #[inline(always)]
    pub fn write(&self) -> RwLockWriteGuard<'_, T> {
        // #[cfg(not(feature = "std"))]
        // {
        //     self.inner.write()
        // }
        self.inner
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// An opaque thread identifier.
///
/// This is a stub when no std is available to swap with `std::thread::ThreadId`.
/// There is no way to obtain one on such targets, so it exists only to keep
/// thread-keyed types nameable.
#[allow(dead_code)]
#[derive(Eq, PartialEq, Clone, Copy, Hash, Debug)]
pub struct ThreadId(core::num::NonZeroU64);

/// A cell that provides lazy one-time initialization that implements [Sync] and [Send].
///
/// Wraps [`std::sync::OnceLock`].
pub struct SyncOnceCell<T>(OnceImported<T>);

impl<T> Default for SyncOnceCell<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> SyncOnceCell<T> {
    /// Create a new once.
    #[inline(always)]
    pub fn new() -> Self {
        Self(OnceImported::new())
    }

    /// Initialize the cell with a value.
    #[inline(always)]
    pub fn initialized(value: T) -> Self {
        // #[cfg(not(feature = "std"))]
        // {
        //     let cell = OnceImported::initialized(value);
        //     Self(cell)
        // }
        let cell = OnceImported::new();
        // Infallible: the cell was just created, so it is empty. Ignoring
        // the `Err` is what keeps `T: Debug` off this whole impl.
        let _ = cell.set(value);

        Self(cell)
    }

    /// Gets the contents of the cell, initializing it with `f` if the cell
    /// was empty.
    #[inline(always)]
    pub fn get_or_init<F>(&self, f: F) -> &T
    where
        F: FnOnce() -> T,
    {
        // #[cfg(not(feature = "std"))]
        // {
        //     self.0.call_once(f)
        // }
        self.0.get_or_init(f)
    }
}

/// A cell that is filled once, on first use.
///
/// Prefer [`SyncOnceCell`] for plain lazy initialization; use this when filling
/// the cell can fail, and has to be tried again on the next use.
pub struct Once<T> {
    value: OnceImported<T>,
    /// Held while the value is made, so that only one thread makes it.
    filling: Mutex<()>,
}

impl<T> Default for Once<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Once<T> {
    /// Creates an empty cell.
    pub const fn new() -> Self {
        Self {
            value: OnceImported::new(),
            filling: Mutex::new(()),
        }
    }

    /// The value, if the cell has been filled.
    pub fn get(&self) -> Option<&T> {
        self.value.get()
    }

    /// The value, for changing it, if the cell has been filled.
    pub fn get_mut(&mut self) -> Option<&mut T> {
        self.value.get_mut()
    }

    /// Whether the cell has been filled.
    pub fn is_completed(&self) -> bool {
        self.value.get().is_some()
    }

    /// The value, made with `make` if the cell is empty.
    pub fn call_once<F: FnOnce() -> T>(&self, make: F) -> &T {
        self.value.get_or_init(make)
    }

    /// Like [`call_once`](Self::call_once), but the cell stays empty if `make` fails.
    pub fn try_call_once<F: FnOnce() -> Result<T, E>, E>(&self, make: F) -> Result<&T, E> {
        if let Some(value) = self.value.get() {
            return Ok(value);
        }
        let _filling = self.filling.lock();
        // Another thread may have filled it while this one waited
        if let Some(value) = self.value.get() {
            return Ok(value);
        }
        let value = make()?;
        Ok(self.value.get_or_init(|| value))
    }
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;

    /// Regression: a panic under a guard must not poison the lock — one
    /// failed autotune must not take down every later kernel launch.
    #[test]
    fn poisoned_mutex_recovers() {
        let mutex = Mutex::new(0u32);

        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = mutex.lock();
            panic!("poison the lock");
        }))
        .unwrap_err();

        *mutex.lock() += 1;
        assert_eq!(*mutex.lock(), 1);
    }

    #[test]
    fn poisoned_rwlock_recovers() {
        let lock = RwLock::new(0u32);

        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = lock.write();
            panic!("poison the lock");
        }))
        .unwrap_err();

        assert_eq!(*lock.read(), 0);
    }
}
