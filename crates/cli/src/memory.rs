//! The program's own count of its memory.
//!
//! Every request for memory goes through here on its way to the system, and
//! its size is added up. So the program can say how much it held at most,
//! on any system, without asking the system. The count is of the memory the
//! program asked for. What the system reports for the process is somewhat
//! more: the program itself, the threads' stacks, and what the system keeps
//! in hand.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// The system's allocator, with the sizes counted on the way.
pub struct Counting;

/// The bytes held now.
static HELD: AtomicUsize = AtomicUsize::new(0);
/// The most bytes held at one time.
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn took(bytes: usize) {
    let now = HELD.fetch_add(bytes, Relaxed) + bytes;
    PEAK.fetch_max(now, Relaxed);
}

fn gave_back(bytes: usize) {
    HELD.fetch_sub(bytes, Relaxed);
}

// SAFETY: every call is passed straight to the system allocator, with the
// arguments it was given. The counters only observe the sizes.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller keeps `alloc`'s contract, which is the system
        // allocator's own.
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            took(layout.size());
        }
        pointer
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: as for `alloc`.
        let pointer = unsafe { System.alloc_zeroed(layout) };
        if !pointer.is_null() {
            took(layout.size());
        }
        pointer
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: the caller hands back a block that `alloc` gave out with
        // this layout, and every block here came from the system allocator.
        unsafe { System.dealloc(pointer, layout) };
        gave_back(layout.size());
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: as for `dealloc`, and the caller keeps `realloc`'s
        // contract on the new size.
        let new = unsafe { System.realloc(pointer, layout, new_size) };
        if !new.is_null() {
            // The new block is counted before the old one is let go, as the
            // system may hold both for a moment.
            took(new_size);
            gave_back(layout.size());
        }
        new
    }
}

/// The most memory the program has held at one time so far, in bytes.
pub fn peak() -> usize {
    PEAK.load(Relaxed)
}

#[cfg(test)]
mod tests {
    use super::{HELD, peak};
    use std::sync::atomic::Ordering::Relaxed;

    // The tests of this program run with the counting allocator in place,
    // since `main.rs` installs it.
    #[test]
    fn a_large_buffer_shows_in_the_peak_and_is_given_back() {
        const SIZE: usize = 50_000_000;
        let before = peak();
        let buffer = vec![1u8; SIZE];
        assert_eq!(buffer[SIZE - 1], 1);
        let with = peak();
        assert!(with >= SIZE, "the peak is {with} with {SIZE} bytes held");
        assert!(with >= before);
        drop(buffer);
        // The peak stays. What is held now is well below it again, whatever
        // the other tests hold at the moment.
        assert!(peak() >= with);
        assert!(HELD.load(Relaxed) < with);
    }
}
