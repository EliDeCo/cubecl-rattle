//! The parts of the `smallvec` crate that `CubeCL` uses, with the interface of the `smallvec` seed for Rattle.
//!
//! Temporary, until the code that uses it is in Rattle too. As in the seed, the type is `SmallVec<T, N>` and not
//! `SmallVec<[T; N]>`, and the items are either in place or in a [`Vec`]. The seed has all of these methods except
//! [`retain_mut`](SmallVec::retain_mut).
//!
//! All `unsafe` code is in `Inline`.

use alloc::vec::Vec;
use core::cmp::Ordering;
use core::fmt::{self, Debug, Formatter};
use core::hash::{Hash, Hasher};
use core::iter::repeat_n;
use core::mem::MaybeUninit;
use core::ops::{Deref, DerefMut};

/// Up to `N` items in place. The first `len` slots are full, and the others count as empty.
struct Inline<T, const N: usize> {
    slots: [MaybeUninit<T>; N],
    len: usize,
}

impl<T, const N: usize> Inline<T, N> {
    fn new() -> Self {
        Self {
            slots: [const { MaybeUninit::uninit() }; N],
            len: 0,
        }
    }

    /// Panics if all slots are full.
    fn push(&mut self, value: T) {
        self.slots[self.len].write(value);
        self.len += 1;
    }

    fn pop(&mut self) -> Option<T> {
        self.len = self.len.checked_sub(1)?;
        // SAFETY: this slot was full, and `len` no longer counts it, so its value is only read out once.
        Some(unsafe { self.slots[self.len].assume_init_read() })
    }

    fn as_slice(&self) -> &[T] {
        // SAFETY: the first `len` slots are full.
        unsafe { self.slots[..self.len].assume_init_ref() }
    }

    fn as_mut_slice(&mut self) -> &mut [T] {
        // SAFETY: the first `len` slots are full.
        unsafe { self.slots[..self.len].assume_init_mut() }
    }

    /// Moves the items to the heap, with room for more. None are left in place.
    fn take_to_heap(&mut self) -> Vec<T> {
        let mut items = Vec::with_capacity(2 * N);
        while let Some(item) = self.pop() {
            items.push(item);
        }
        items.reverse();
        items
    }
}

impl<T, const N: usize> Drop for Inline<T, N> {
    fn drop(&mut self) {
        while self.pop().is_some() {}
    }
}

/// Where the items are. Those that went to the heap stay there.
enum Place<T, const N: usize> {
    Inline(Inline<T, N>),
    Heap(Vec<T>),
}

/// A list that keeps up to `N` items in place, and uses the heap only when it has more.
pub struct SmallVec<T, const N: usize> {
    place: Place<T, N>,
}

impl<T, const N: usize> SmallVec<T, N> {
    /// An empty list.
    pub fn new() -> Self {
        Self {
            place: Place::Inline(Inline::new()),
        }
    }

    /// An empty list with room for `capacity` items. It stays in place if `N` is enough.
    pub fn with_capacity(capacity: usize) -> Self {
        if capacity <= N {
            return Self::new();
        }
        Self {
            place: Place::Heap(Vec::with_capacity(capacity)),
        }
    }

    /// All `N` items, in place.
    pub fn from_buf(items: [T; N]) -> Self {
        Self {
            place: Place::Inline(Inline {
                slots: items.map(MaybeUninit::new),
                len: N,
            }),
        }
    }

    /// Clones of the items in `items`.
    pub fn from_slice(items: &[T]) -> Self
    where
        T: Clone,
    {
        items.iter().cloned().collect()
    }

    /// `len` clones of `value`.
    pub fn from_elem(value: T, len: usize) -> Self
    where
        T: Clone,
    {
        repeat_n(value, len).collect()
    }

    /// The items.
    pub fn as_slice(&self) -> &[T] {
        match &self.place {
            Place::Inline(items) => items.as_slice(),
            Place::Heap(items) => items.as_slice(),
        }
    }

    /// The items, to change in place.
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        match &mut self.place {
            Place::Inline(items) => items.as_mut_slice(),
            Place::Heap(items) => items.as_mut_slice(),
        }
    }

    /// Adds an item at the end. If there is no room left in place, all items move to the heap.
    pub fn push(&mut self, value: T) {
        match &mut self.place {
            Place::Inline(items) if items.len < N => items.push(value),
            Place::Inline(items) => {
                let mut items = items.take_to_heap();
                items.push(value);
                self.place = Place::Heap(items);
            }
            Place::Heap(items) => items.push(value),
        }
    }

    /// Removes the last item.
    pub fn pop(&mut self) -> Option<T> {
        match &mut self.place {
            Place::Inline(items) => items.pop(),
            Place::Heap(items) => items.pop(),
        }
    }

    /// Puts `value` before the item at `index`, or at the end if `index` is the length.
    ///
    /// # Panics
    ///
    /// If `index` is greater than the length.
    pub fn insert(&mut self, index: usize, value: T) {
        assert!(index <= self.len(), "index exceeds length");
        self.push(value);
        self[index..].rotate_right(1);
    }

    /// Removes the item at `index`, and moves those after it forward.
    ///
    /// # Panics
    ///
    /// If there is no item at `index`.
    pub fn remove(&mut self, index: usize) -> T {
        assert!(index < self.len(), "index out of bounds");
        self[index..].rotate_left(1);
        self.pop().expect("there is an item at `index`")
    }

    /// Keeps the items that `keep` returns `true` for, in order.
    pub fn retain(&mut self, mut keep: impl FnMut(&T) -> bool) {
        self.retain_mut(|item| keep(item));
    }

    /// Like [`retain`](Self::retain), but `keep` can change the items.
    pub fn retain_mut(&mut self, mut keep: impl FnMut(&mut T) -> bool) {
        let mut kept = 0;
        for index in 0..self.len() {
            if keep(&mut self[index]) {
                self.swap(kept, index);
                kept += 1;
            }
        }
        while self.len() > kept {
            self.pop();
        }
    }
}

impl<T, const N: usize> Deref for SmallVec<T, N> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}

impl<T, const N: usize> DerefMut for SmallVec<T, N> {
    fn deref_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}

impl<T, const N: usize> Default for SmallVec<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone, const N: usize> Clone for SmallVec<T, N> {
    fn clone(&self) -> Self {
        Self::from_slice(self)
    }
}

impl<T: Debug, const N: usize> Debug for SmallVec<T, N> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.as_slice().fmt(f)
    }
}

impl<T: PartialEq, const N: usize> PartialEq for SmallVec<T, N> {
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl<T: Eq, const N: usize> Eq for SmallVec<T, N> {}

impl<T: PartialOrd, const N: usize> PartialOrd for SmallVec<T, N> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.as_slice().partial_cmp(other.as_slice())
    }
}

impl<T: Ord, const N: usize> Ord for SmallVec<T, N> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_slice().cmp(other.as_slice())
    }
}

impl<T: Hash, const N: usize> Hash for SmallVec<T, N> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_slice().hash(state);
    }
}

impl<T, const N: usize> Extend<T> for SmallVec<T, N> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, items: I) {
        for item in items {
            self.push(item);
        }
    }
}

impl<T, const N: usize> FromIterator<T> for SmallVec<T, N> {
    fn from_iter<I: IntoIterator<Item = T>>(items: I) -> Self {
        let items = items.into_iter();
        let mut made = Self::with_capacity(items.size_hint().0);
        made.extend(items);
        made
    }
}

impl<T, const N: usize> IntoIterator for SmallVec<T, N> {
    type Item = T;
    type IntoIter = IntoIter<T, N>;

    fn into_iter(mut self) -> IntoIter<T, N> {
        self.reverse();
        IntoIter { reversed: self }
    }
}

/// Moves the items out of a [`SmallVec`].
pub struct IntoIter<T, const N: usize> {
    /// The items that are left, last one first, so that the next one can be popped.
    reversed: SmallVec<T, N>,
}

impl<T, const N: usize> Iterator for IntoIter<T, N> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        self.reversed.pop()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.reversed.len();
        (len, Some(len))
    }
}

// Exported macros land at the top of the crate, where `smallvec` would be both this module and the macro.
#[doc(hidden)]
#[macro_export]
macro_rules! __smallvec {
    ($value:expr; $len:expr) => { $crate::smallvec::SmallVec::from_elem($value, $len) };
    ($($item:expr),+ $(,)?) => { $crate::smallvec::SmallVec::from_iter([$($item),+]) };
}

/// A [`SmallVec`] of the given items: `smallvec![a, b]` or `smallvec![value; len]`.
pub use crate::__smallvec as smallvec;
