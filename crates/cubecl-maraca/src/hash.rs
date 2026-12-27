// use core::hash::Hasher;
use core::hash::{BuildHasher, Hasher};

pub use u128 as StableHash;

// Written in Rattle: maraca_lib/src/hashes.rt
#[allow(improper_ctypes)]
unsafe extern "C" {
    safe fn stable_hasher_write(state_low: u64, state_high: u64, bytes: &[u8]) -> u128;
    safe fn foldhash_new() -> u64;
    safe fn foldhash_write(state: u64, bytes: &[u8]) -> u64;
}

/// Stable, secure hasher.
/// # Important
/// *Do not call the [`Hasher::finish`] method. It will panic.*
/// Use [`StableHasher::finalize`] instead.
#[derive(Default)]
pub struct StableHasher(StableHash);

impl StableHasher {
    /// Create a new stable hasher
    pub fn new() -> Self {
        Self::default()
    }

    /// Hash one value
    pub fn hash_one<T: core::hash::Hash>(value: &T) -> StableHash {
        let mut hasher = Self::new();
        value.hash(&mut hasher);
        hasher.finalize()
    }

    /// Finalize and return the hash
    pub fn finalize(&self) -> StableHash {
        self.0
    }
}

impl Hasher for StableHasher {
    fn finish(&self) -> u64 {
        unimplemented!("Can't finish to `u64`, use `StableHasher::finalize`")
    }

    fn write(&mut self, bytes: &[u8]) {
        self.0 = stable_hasher_write(self.0 as u64, (self.0 >> 64) as u64, bytes);
    }
}

/// Fast 64-bit hasher. Use [`StableHasher`] where a collision must be practically impossible.
pub struct Foldhash(u64);

impl Default for Foldhash {
    fn default() -> Self {
        Self(foldhash_new())
    }
}

impl Foldhash {
    /// Create a new hasher
    pub fn new() -> Self {
        Self::default()
    }

    /// Hash one value
    pub fn hash_one<T: core::hash::Hash>(value: &T) -> u64 {
        let mut hasher = Self::new();
        value.hash(&mut hasher);
        hasher.finalize()
    }

    /// Finalize and return the hash
    pub fn finalize(&self) -> u64 {
        self.0
    }
}

impl Hasher for Foldhash {
    fn finish(&self) -> u64 {
        self.finalize()
    }

    fn write(&mut self, bytes: &[u8]) {
        self.0 = foldhash_write(self.0, bytes);
    }
}

/// The default hasher of [`HashMap`](crate::hashbrown::HashMap) and
/// [`HashSet`](crate::hashbrown::HashSet). It has no seed, so a key always has the same hash.
#[derive(Clone, Copy, Debug, Default)]
pub struct FoldState;

impl BuildHasher for FoldState {
    type Hasher = Foldhash;

    fn build_hasher(&self) -> Foldhash {
        Foldhash::new()
    }
}
