//! Hash maps and sets, with only the functions that `CubeCL` uses.
//!
//! Temporary, until the code that uses them is in Rattle too. Names, arguments and results follow
//! Rattle's `std::lang::rust::collections` (`hash_map.rt` and `hash_set.rt`), so that its own
//! `HashMap` and `HashSet` can take over. A lookup takes `&Q` here, where Rattle's takes `Q`.
//!
//! The table inside is our own. The default hasher is written in Rattle.

use alloc::vec::{self, Vec};
use core::borrow::Borrow;
use core::fmt::{self, Debug, Formatter};
use core::hash::{BuildHasher, Hash};
use core::mem;
use core::ops::Index;
use core::slice;

use crate::hash::FoldState;

// ---- The table

/// The size of the smallest table that isn't empty.
const SMALLEST: usize = 8;

/// One place in the table.
#[derive(Clone)]
enum Slot<K, V> {
    Empty,
    /// Had an entry. A search goes on past it.
    Deleted,
    Used {
        hash: u64,
        key: K,
        value: V,
    },
}

/// A map without its hasher.
#[derive(Clone)]
struct RawMap<K, V> {
    /// None, or a power of two that is at least [`SMALLEST`].
    slots: Vec<Slot<K, V>>,
    /// How many slots are used.
    len: usize,
    /// How many more empty slots may be filled before the table is rebuilt. An eighth of the slots
    /// stay empty, which keeps searches short.
    room: usize,
}

/// How many slots of a table may be filled.
fn capacity(size: usize) -> usize {
    size / 8 * 7
}

/// The order in which a search visits the slots. In a power of two, it reaches each of them once.
fn probe(hash: u64, size: usize) -> impl Iterator<Item = usize> {
    let mask = size.wrapping_sub(1);
    let mut index = hash as usize & mask;

    (0..size).map(move |step| {
        index = (index + step) & mask;
        index
    })
}

impl<K, V> RawMap<K, V> {
    /// Takes no memory if `size` is 0.
    fn with_size(size: usize) -> Self {
        let mut slots = Vec::new();
        slots.resize_with(size, || Slot::Empty);

        Self {
            slots,
            len: 0,
            room: capacity(size),
        }
    }

    /// The index of the used slot that has this hash and passes the test.
    fn find(&self, hash: u64, is_match: impl Fn(&K) -> bool) -> Option<usize> {
        for index in probe(hash, self.slots.len()) {
            match &self.slots[index] {
                Slot::Empty => return None,
                Slot::Used { hash: own, key, .. } if *own == hash && is_match(key) => {
                    return Some(index);
                }
                _ => {}
            }
        }
        None
    }

    /// Adds a key that isn't in the table yet, and returns the index of its slot.
    fn insert_new(&mut self, hash: u64, key: K, value: V) -> usize {
        if self.room == 0 {
            self.rebuild();
        }

        let index = probe(hash, self.slots.len())
            .find(|index| !matches!(self.slots[*index], Slot::Used { .. }))
            .expect("a table with room has a slot that isn't used");

        if matches!(self.slots[index], Slot::Empty) {
            self.room -= 1;
        }
        self.slots[index] = Slot::Used { hash, key, value };
        self.len += 1;
        index
    }

    /// Makes room, by doubling the table or, if most of it was deleted entries, by dropping those.
    fn rebuild(&mut self) {
        let size = self.slots.len();
        let new_size = if self.len >= capacity(size) / 2 {
            (size * 2).max(SMALLEST)
        } else {
            size
        };

        let old = mem::replace(self, Self::with_size(new_size));
        for slot in old.slots {
            if let Slot::Used { hash, key, value } = slot {
                self.insert_new(hash, key, value);
            }
        }
    }

    /// Takes the entry out of a used slot.
    fn take(&mut self, index: usize) -> (K, V) {
        match mem::replace(&mut self.slots[index], Slot::Deleted) {
            Slot::Used { key, value, .. } => {
                self.len -= 1;
                (key, value)
            }
            _ => unreachable!("only the index of a used slot is passed around"),
        }
    }

    fn value(&self, index: usize) -> &V {
        match &self.slots[index] {
            Slot::Used { value, .. } => value,
            _ => unreachable!("only the index of a used slot is passed around"),
        }
    }

    fn value_mut(&mut self, index: usize) -> &mut V {
        match &mut self.slots[index] {
            Slot::Used { value, .. } => value,
            _ => unreachable!("only the index of a used slot is passed around"),
        }
    }

    /// Drops the entries and keeps the memory.
    fn clear(&mut self) {
        // The map is empty while the entries are dropped, in case one of them panics.
        let mut slots = mem::replace(self, Self::with_size(0)).slots;
        let size = slots.len();
        slots.clear();
        slots.resize_with(size, || Slot::Empty);

        self.slots = slots;
        self.room = capacity(size);
    }

    fn iter(&self) -> Iter<'_, K, V> {
        Iter {
            slots: self.slots.iter(),
            left: self.len,
        }
    }

    fn iter_mut(&mut self) -> IterMut<'_, K, V> {
        IterMut {
            slots: self.slots.iter_mut(),
            left: self.len,
        }
    }

    fn into_iter(self) -> IntoIter<K, V> {
        IntoIter {
            slots: self.slots.into_iter(),
            left: self.len,
        }
    }
}

// ---- The map

/// A map that finds a value by its key's hash. Its entries are in no particular order.
#[derive(Clone)]
pub struct HashMap<K, V, S = FoldState> {
    raw: RawMap<K, V>,
    hasher: S,
}

impl<K, V> HashMap<K, V> {
    /// An empty map, which takes no memory yet.
    pub fn new() -> Self {
        Self::default()
    }
}

impl<K, V, S> HashMap<K, V, S> {
    /// How many entries there are.
    pub fn len(&self) -> usize {
        self.raw.len
    }

    /// Whether there are no entries.
    pub fn is_empty(&self) -> bool {
        self.raw.len == 0
    }

    /// Each key and its value.
    pub fn iter(&self) -> Iter<'_, K, V> {
        self.raw.iter()
    }

    /// Each key and its value, which can be changed.
    pub fn iter_mut(&mut self) -> IterMut<'_, K, V> {
        self.raw.iter_mut()
    }

    /// Each key.
    pub fn keys(&self) -> Keys<'_, K, V> {
        Keys(self.iter())
    }

    /// Each value.
    pub fn values(&self) -> Values<'_, K, V> {
        Values(self.iter())
    }

    /// Each value, which can be changed.
    pub fn values_mut(&mut self) -> ValuesMut<'_, K, V> {
        ValuesMut(self.iter_mut())
    }

    /// Removes every entry.
    pub fn clear(&mut self) {
        self.raw.clear();
    }

    /// Removes the entries that fail the test.
    pub fn retain<F: FnMut(&K, &mut V) -> bool>(&mut self, mut keep: F) {
        self.extract_if(|key, value| !keep(key, value))
            .for_each(drop);
    }

    /// Removes the entries that pass the test, and returns them. Those that the iterator hasn't
    /// reached when it is dropped stay.
    pub fn extract_if<F: FnMut(&K, &mut V) -> bool>(&mut self, test: F) -> ExtractIf<'_, K, V, F> {
        ExtractIf {
            raw: &mut self.raw,
            next: 0,
            test,
        }
    }
}

impl<K: Hash + Eq, V, S: BuildHasher> HashMap<K, V, S> {
    /// The index of the key's slot.
    fn find<Q: Hash + Eq + ?Sized>(&self, key: &Q) -> Option<usize>
    where
        K: Borrow<Q>,
    {
        if self.is_empty() {
            return None;
        }
        self.raw.find(self.hasher.hash_one(key), |own| {
            let own: &Q = own.borrow();
            own == key
        })
    }

    /// The key's value.
    pub fn get<Q: Hash + Eq + ?Sized>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        let index = self.find(key)?;
        Some(self.raw.value(index))
    }

    /// The key's value, which can be changed.
    pub fn get_mut<Q: Hash + Eq + ?Sized>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
    {
        let index = self.find(key)?;
        Some(self.raw.value_mut(index))
    }

    /// Whether the key has a value.
    pub fn contains_key<Q: Hash + Eq + ?Sized>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
    {
        self.find(key).is_some()
    }

    /// Sets the key's value, and returns the old one. If the key was there, the stored key stays.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        match self.entry(key) {
            Entry::Occupied(entry) => Some(mem::replace(entry.into_mut(), value)),
            Entry::Vacant(entry) => {
                entry.insert(value);
                None
            }
        }
    }

    /// Removes the key, and returns its value.
    pub fn remove<Q: Hash + Eq + ?Sized>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
    {
        let index = self.find(key)?;
        let (_key, value) = self.raw.take(index);
        Some(value)
    }

    /// The key's place in the map, whether or not it has a value.
    pub fn entry(&mut self, key: K) -> Entry<'_, K, V> {
        let hash = self.hasher.hash_one(&key);

        match self.raw.find(hash, |own| *own == key) {
            Some(index) => Entry::Occupied(OccupiedEntry {
                raw: &mut self.raw,
                index,
            }),
            None => Entry::Vacant(VacantEntry {
                raw: &mut self.raw,
                hash,
                key,
            }),
        }
    }
}

impl<K, V, S: Default> Default for HashMap<K, V, S> {
    fn default() -> Self {
        Self {
            raw: RawMap::with_size(0),
            hasher: S::default(),
        }
    }
}

impl<K: Debug, V: Debug, S> Debug for HashMap<K, V, S> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

impl<K: Hash + Eq, V: PartialEq, S: BuildHasher> PartialEq for HashMap<K, V, S> {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len()
            && self
                .iter()
                .all(|(key, value)| other.get(key).is_some_and(|its| value == its))
    }
}

impl<K: Hash + Eq, V: Eq, S: BuildHasher> Eq for HashMap<K, V, S> {}

/// Panics if the key has no value.
impl<K: Hash + Eq + Borrow<Q>, Q: Hash + Eq + ?Sized, V, S: BuildHasher> Index<&Q>
    for HashMap<K, V, S>
{
    type Output = V;

    fn index(&self, key: &Q) -> &V {
        self.get(key).expect("no entry found for key")
    }
}

/// If a key comes twice, the last value counts.
impl<K: Hash + Eq, V, S: BuildHasher + Default> FromIterator<(K, V)> for HashMap<K, V, S> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(entries: I) -> Self {
        let mut map = Self::default();
        for (key, value) in entries {
            map.insert(key, value);
        }
        map
    }
}

// ---- A key's place in the map

/// A key's place in a [`HashMap`].
pub enum Entry<'a, K, V> {
    /// The key has a value.
    Occupied(OccupiedEntry<'a, K, V>),
    /// The key has no value.
    Vacant(VacantEntry<'a, K, V>),
}

/// The place of a key that has a value.
pub struct OccupiedEntry<'a, K, V> {
    raw: &'a mut RawMap<K, V>,
    index: usize,
}

/// The place of a key that has no value.
pub struct VacantEntry<'a, K, V> {
    raw: &'a mut RawMap<K, V>,
    hash: u64,
    key: K,
}

impl<'a, K, V> Entry<'a, K, V> {
    /// The key's value, which is set to this one if there was none.
    pub fn or_insert(self, value: V) -> &'a mut V {
        self.or_insert_with(|| value)
    }

    /// The key's value, which is made and set if there was none.
    pub fn or_insert_with<F: FnOnce() -> V>(self, make: F) -> &'a mut V {
        match self {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => entry.insert(make()),
        }
    }

    /// The key's value, which is set to the default if there was none.
    pub fn or_default(self) -> &'a mut V
    where
        V: Default,
    {
        self.or_insert_with(V::default)
    }
}

impl<'a, K, V> OccupiedEntry<'a, K, V> {
    /// The value, for as long as the map is borrowed.
    pub fn into_mut(self) -> &'a mut V {
        self.raw.value_mut(self.index)
    }
}

impl<'a, K, V> VacantEntry<'a, K, V> {
    /// Sets the key's value.
    pub fn insert(self, value: V) -> &'a mut V {
        let index = self.raw.insert_new(self.hash, self.key, value);
        self.raw.value_mut(index)
    }
}

// ---- The map's iterators

/// See [`HashMap::iter`].
pub struct Iter<'a, K, V> {
    slots: slice::Iter<'a, Slot<K, V>>,
    left: usize,
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        for slot in self.slots.by_ref() {
            if let Slot::Used { key, value, .. } = slot {
                self.left -= 1;
                return Some((key, value));
            }
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.left, Some(self.left))
    }
}

/// See [`HashMap::iter_mut`].
pub struct IterMut<'a, K, V> {
    slots: slice::IterMut<'a, Slot<K, V>>,
    left: usize,
}

impl<'a, K, V> Iterator for IterMut<'a, K, V> {
    type Item = (&'a K, &'a mut V);

    fn next(&mut self) -> Option<Self::Item> {
        for slot in self.slots.by_ref() {
            if let Slot::Used { key, value, .. } = slot {
                self.left -= 1;
                return Some((&*key, value));
            }
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.left, Some(self.left))
    }
}

/// The entries of a map that is no longer needed.
struct IntoIter<K, V> {
    slots: vec::IntoIter<Slot<K, V>>,
    left: usize,
}

impl<K, V> Iterator for IntoIter<K, V> {
    type Item = (K, V);

    fn next(&mut self) -> Option<Self::Item> {
        for slot in self.slots.by_ref() {
            if let Slot::Used { key, value, .. } = slot {
                self.left -= 1;
                return Some((key, value));
            }
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.left, Some(self.left))
    }
}

/// See [`HashMap::keys`] and [`HashSet::iter`].
pub struct Keys<'a, K, V>(Iter<'a, K, V>);

impl<'a, K, V> Iterator for Keys<'a, K, V> {
    type Item = &'a K;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|(key, _)| key)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

/// See [`HashMap::values`].
pub struct Values<'a, K, V>(Iter<'a, K, V>);

impl<'a, K, V> Iterator for Values<'a, K, V> {
    type Item = &'a V;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|(_, value)| value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

/// See [`HashMap::values_mut`].
pub struct ValuesMut<'a, K, V>(IterMut<'a, K, V>);

impl<'a, K, V> Iterator for ValuesMut<'a, K, V> {
    type Item = &'a mut V;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|(_, value)| value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

/// See [`HashMap::extract_if`].
pub struct ExtractIf<'a, K, V, F> {
    raw: &'a mut RawMap<K, V>,
    /// The index of the next slot to look at.
    next: usize,
    test: F,
}

impl<K, V, F: FnMut(&K, &mut V) -> bool> Iterator for ExtractIf<'_, K, V, F> {
    type Item = (K, V);

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(slot) = self.raw.slots.get_mut(self.next) {
            let index = self.next;
            self.next += 1;

            if let Slot::Used { key, value, .. } = slot
                && (self.test)(key, value)
            {
                return Some(self.raw.take(index));
            }
        }
        None
    }
}

// ---- The set

/// A set that finds a key by its hash. Its keys are in no particular order.
#[derive(Clone)]
pub struct HashSet<K, S = FoldState> {
    map: HashMap<K, (), S>,
}

impl<K> HashSet<K> {
    /// An empty set, which takes no memory yet.
    pub fn new() -> Self {
        Self::default()
    }
}

impl<K, S> HashSet<K, S> {
    /// Whether there are no keys.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Each key.
    pub fn iter(&self) -> Keys<'_, K, ()> {
        self.map.keys()
    }

    /// Removes every key, and returns them. Those that the iterator hasn't reached when it is
    /// dropped go too.
    pub fn drain(&mut self) -> IntoKeys<K> {
        IntoKeys(mem::replace(&mut self.map.raw, RawMap::with_size(0)).into_iter())
    }
}

impl<K: Hash + Eq, S: BuildHasher> HashSet<K, S> {
    /// Whether the key is in the set.
    pub fn contains<Q: Hash + Eq + ?Sized>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
    {
        self.map.contains_key(key)
    }

    /// Adds the key, and returns whether it is new. If it isn't, the stored key stays.
    pub fn insert(&mut self, key: K) -> bool {
        self.map.insert(key, ()).is_none()
    }

    /// Removes the key, and returns whether it was there.
    pub fn remove<Q: Hash + Eq + ?Sized>(&mut self, key: &Q) -> bool
    where
        K: Borrow<Q>,
    {
        self.map.remove(key).is_some()
    }
}

impl<K, S: Default> Default for HashSet<K, S> {
    fn default() -> Self {
        Self {
            map: HashMap::default(),
        }
    }
}

impl<K: Debug, S> Debug for HashSet<K, S> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}

impl<K, S> IntoIterator for HashSet<K, S> {
    type Item = K;
    type IntoIter = IntoKeys<K>;

    fn into_iter(self) -> IntoKeys<K> {
        IntoKeys(self.map.raw.into_iter())
    }
}

/// The keys of a set, taken out of it. See [`HashSet::drain`].
pub struct IntoKeys<K>(IntoIter<K, ()>);

impl<K> Iterator for IntoKeys<K> {
    type Item = K;

    fn next(&mut self) -> Option<K> {
        self.0.next().map(|(key, ())| key)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}
