//! Memory for values that are kept until the end, in place of the `bumpalo` crate.
//!
//! Temporary, until the code that uses it is in Rattle too. Rattle calculates where a value goes. The rest has to work
//! for any Rust type, so it is done here.

use alloc::{
    alloc::{alloc, dealloc, handle_alloc_error},
    vec::Vec,
};
use core::{alloc::Layout, num::NonZeroUsize, ptr::NonNull};

// Written in Rattle: maraca_lib/src/arenas.rt
unsafe extern "C" {
    safe fn arena_place(start: usize, top: usize, size: usize, align: usize) -> usize;
    safe fn arena_block_size(last: usize, size: usize, align: usize) -> usize;
}

/// Memory that is filled from its end. It never moves.
#[derive(Debug)]
struct Block {
    start: NonNull<u8>,
    layout: Layout,
    /// The address where the free bytes end
    top: usize,
}

impl Block {
    /// `size` can't be 0.
    fn new(size: usize) -> Self {
        assert!(size > 0);
        let layout = Layout::from_size_align(size, align_of::<u128>())
            .expect("the value is too large for an arena");
        // SAFETY: the size is not 0.
        let start =
            NonNull::new(unsafe { alloc(layout) }).unwrap_or_else(|| handle_alloc_error(layout));
        Self {
            start,
            layout,
            top: start.addr().get() + size,
        }
    }

    /// Takes bytes from the end of the free ones, if there are enough.
    fn cut(&mut self, wanted: Layout) -> Option<NonNull<u8>> {
        let start = self.start.addr().get();
        // Rattle gives 0 if there is no room.
        let address =
            NonZeroUsize::new(arena_place(start, self.top, wanted.size(), wanted.align()))?;
        self.top = address.get();
        Some(self.start.with_addr(address))
    }
}

impl Drop for Block {
    fn drop(&mut self) {
        // SAFETY: `new` got this memory with the same layout.
        unsafe { dealloc(self.start.as_ptr(), self.layout) }
    }
}

/// Takes values of any type, and keeps each in the same place until the arena is dropped.
///
/// Like `bumpalo`, it only frees the memory of the values then. It doesn't drop them.
#[derive(Debug, Default)]
pub struct Arena {
    blocks: Vec<Block>,
}

impl Arena {
    /// An empty arena, which takes no memory yet
    pub const fn new() -> Self {
        Self { blocks: Vec::new() }
    }

    /// Moves a value into the arena.
    ///
    /// # Panics
    /// If the value is too large for the address space.
    pub fn alloc<T>(&mut self, value: T) -> &mut T {
        let place = if size_of::<T>() == 0 {
            NonNull::dangling()
        } else {
            self.reserve(Layout::new::<T>()).cast::<T>()
        };
        // SAFETY: the place is aligned, large enough, and given out only once. It stays valid while `self` is borrowed.
        unsafe {
            place.write(value);
            &mut *place.as_ptr()
        }
    }

    /// Takes bytes from the last block, or from a new one if they don't fit.
    fn reserve(&mut self, wanted: Layout) -> NonNull<u8> {
        if let Some(place) = self.blocks.last_mut().and_then(|block| block.cut(wanted)) {
            return place;
        }
        let last = self.blocks.last().map_or(0, |block| block.layout.size());
        let mut block = Block::new(arena_block_size(last, wanted.size(), wanted.align()));
        let place = block
            .cut(wanted)
            .expect("a new block has room for the value");
        self.blocks.push(block);
        place
    }
}
