#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg, doc_auto_cfg))]

#![warn(missing_docs)]
use core::{cmp, fmt, mem::MaybeUninit, ops, ptr};

#[macro_use]
mod macros;

mod loom;
pub mod mpsc;
pub mod recycling;
mod util;
mod wait;

pub use self::recycling::Recycle;

feature! {
    #![all(feature = "static", not(all(loom, test)))]
    mod static_thingbuf;
    pub use self::static_thingbuf::StaticThingBuf;
}

feature! {
    #![feature = "alloc"]
    extern crate alloc;

    mod thingbuf;
    pub use self::thingbuf::ThingBuf;
}

use crate::{
    loom::{
        atomic::{AtomicUsize, Ordering::*},
        cell::{MutPtr, UnsafeCell},
    },
    mpsc::errors::{TryRecvError, TrySendError},
    util::{Backoff, CachePadded},
};

const HAS_READER: usize = 1 << (usize::BITS - 1);

pub const MAX_CAPACITY: usize = usize::MAX & !HAS_READER;

pub struct Ref<'slot, T> {
    ptr: MutPtr<MaybeUninit<T>>,
    slot: &'slot Slot<T>,
    new_state: usize,
    is_pop: bool,
}

#[derive(PartialEq, Eq)]
pub struct Full<T = ()>(T);

#[derive(Debug)]
struct Core {
    head: CachePadded<AtomicUsize>,
    tail: CachePadded<AtomicUsize>,
    gen: usize,
    gen_mask: usize,
    idx_mask: usize,
    closed: usize,
    capacity: usize,
    
    has_dropped_slots: bool,
}

struct Slot<T> {
    value: UnsafeCell<MaybeUninit<T>>,
    
    state: AtomicUsize,
}

impl Core {
    #[cfg(not(all(loom, test)))]
    const fn new(capacity: usize) -> Self {
        assert!(capacity <= MAX_CAPACITY);
        let closed = (capacity + 1).next_power_of_two();
        let idx_mask = closed - 1;
        let gen = closed << 1;
        let gen_mask = !(closed | idx_mask);
        Self {
            head: CachePadded(AtomicUsize::new(0)),
            tail: CachePadded(AtomicUsize::new(0)),
            gen,
            gen_mask,
            closed,
            idx_mask,
            capacity,
            has_dropped_slots: false,
        }
    }

    #[cfg(all(loom, test))]
    fn new(capacity: usize) -> Self {
        let closed = (capacity + 1).next_power_of_two();
        let idx_mask = closed - 1;
        let gen = closed << 1;
        let gen_mask = !(closed | idx_mask);
        Self {
            head: CachePadded(AtomicUsize::new(0)),
            tail: CachePadded(AtomicUsize::new(0)),
            gen,
            closed,
            gen_mask,
            idx_mask,
            capacity,
            #[cfg(debug_assertions)]
            has_dropped_slots: false,
        }
    }

    #[inline(always)]
    fn idx_gen(&self, val: usize) -> (usize, usize) { panic!("STUB: not implemented") }

    #[inline]
    fn next(&self, idx: usize, gen: usize) -> usize { panic!("STUB: not implemented") }

    #[inline]
    fn capacity(&self) -> usize { panic!("STUB: not implemented") }

    fn close(&self) -> bool { panic!("STUB: not implemented") }

    #[inline(always)]
    fn push_ref<'slots, T, R>(
        &self,
        slots: &'slots [Slot<T>],
        recycle: &R,
    ) -> Result<Ref<'slots, T>, TrySendError<()>>
    where
        R: Recycle<T>,
    { panic!("STUB: not implemented") }

    #[inline(always)]
    fn pop_ref<'slots, T>(&self, slots: &'slots [Slot<T>]) -> Result<Ref<'slots, T>, TryRecvError> { panic!("STUB: not implemented") }

    fn len(&self) -> usize { panic!("STUB: not implemented") }

    fn drop_slots<T>(&mut self, slots: &mut [Slot<T>]) { panic!("STUB: not implemented") }
}

#[inline]
fn check_has_reader(state: usize) -> bool { panic!("STUB: not implemented") }

#[inline]
fn set_has_reader(state: usize) -> usize { panic!("STUB: not implemented") }

#[inline]
fn clear_has_reader(state: usize) -> usize { panic!("STUB: not implemented") }

#[inline]
fn wrapping_add(a: usize, b: usize) -> usize { panic!("STUB: not implemented") }

impl Drop for Core {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

impl<T> Ref<'_, T> {
    #[inline]
    fn with<U>(&self, f: impl FnOnce(&T) -> U) -> U { panic!("STUB: not implemented") }

    #[inline]
    fn with_mut<U>(&mut self, f: impl FnOnce(&mut T) -> U) -> U { panic!("STUB: not implemented") }
}

impl<T> ops::Deref for Ref<'_, T> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &Self::Target { panic!("STUB: not implemented") }
}

impl<T> ops::DerefMut for Ref<'_, T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target { panic!("STUB: not implemented") }
}

impl<T> Drop for Ref<'_, T> {
    #[inline]
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

impl<T: fmt::Debug> fmt::Debug for Ref<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T: fmt::Display> fmt::Display for Ref<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T: fmt::Write> fmt::Write for Ref<'_, T> {
    #[inline]
    fn write_str(&mut self, s: &str) -> fmt::Result { panic!("STUB: not implemented") }

    #[inline]
    fn write_char(&mut self, c: char) -> fmt::Result { panic!("STUB: not implemented") }

    #[inline]
    fn write_fmt(&mut self, f: fmt::Arguments<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

unsafe impl<T: Send> Send for Ref<'_, T> {}
unsafe impl<T: Send> Sync for Ref<'_, T> {}

impl<T> Slot<T> {
    #[cfg(feature = "alloc")]
    pub(crate) fn make_boxed_array(capacity: usize) -> alloc::boxed::Box<[Self]> { panic!("STUB: not implemented") }

    feature! {
        #![all(feature = "static", not(all(loom, test)))]

        const EMPTY: Self = Self::new(usize::MAX);

        pub(crate) const fn make_static_array<const CAPACITY: usize>() -> [Self; CAPACITY] {
            let mut array = [Self::EMPTY; CAPACITY];
            let mut i = 0;
            while i < CAPACITY {
                array[i] = Self::new(i);
                i += 1;
            }

            array
        }
    }

    #[cfg(not(all(loom, test)))]
    const fn new(idx: usize) -> Self {
        Self {
            value: UnsafeCell::new(MaybeUninit::uninit()),
            state: AtomicUsize::new(idx),
        }
    }

    #[cfg(all(loom, test))]
    fn new(idx: usize) -> Self {
        Self {
            value: UnsafeCell::new(MaybeUninit::uninit()),
            state: AtomicUsize::new(idx),
        }
    }
}

unsafe impl<T: Sync> Sync for Slot<T> {}

impl<T> Full<T> {
    
    pub fn into_inner(self) -> T { panic!("STUB: not implemented") }
}

impl<T> fmt::Debug for Full<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T> fmt::Display for Full<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl<T> std::error::Error for Full<T> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_len() {
        const CAP: usize = 16;
        let mut core = Core::new(CAP);
        assert_eq!(core.len(), 0);
        assert_eq!(core.capacity(), CAP);

        core.has_dropped_slots = true;
    }

    #[test]
    fn closed_channel_len() {
        const CAP: usize = 16;
        let mut core = Core::new(CAP);
        core.close();
        assert_eq!(core.len(), 0);
        assert_eq!(core.capacity(), CAP);

        core.has_dropped_slots = true;
    }

    #[test]
    fn full_simple() {
        const CAP: usize = 3;
        let mut core = Core::new(CAP);
        let slots: Box<[Slot<usize>]> = Slot::<usize>::make_boxed_array(CAP);
        let recycle = recycling::DefaultRecycle::new();

        core.push_ref(&slots, &recycle).unwrap();
        core.push_ref(&slots, &recycle).unwrap();
        core.push_ref(&slots, &recycle).unwrap();
        assert!(matches!(
            core.push_ref(&slots, &recycle),
            Err(TrySendError::Full(()))
        ));

        core.has_dropped_slots = true;
    }

    #[test]
    fn full_read_and_write() {
        const CAP: usize = 3;
        let mut core = Core::new(CAP);
        let slots: Box<[Slot<usize>]> = Slot::<usize>::make_boxed_array(CAP);
        let recycle = recycling::DefaultRecycle::new();

        core.push_ref(&slots, &recycle).unwrap();
        core.push_ref(&slots, &recycle).unwrap();
        core.push_ref(&slots, &recycle).unwrap();
        core.pop_ref(&slots).unwrap();
        core.pop_ref(&slots).unwrap();
        core.push_ref(&slots, &recycle).unwrap();
        core.push_ref(&slots, &recycle).unwrap();
        assert!(matches!(
            core.push_ref(&slots, &recycle),
            Err(TrySendError::Full(()))
        ));

        core.has_dropped_slots = true;
    }

    #[test]
    fn full_with_skip() {
        const CAP: usize = 3;
        let mut core = Core::new(CAP);
        let slots: Box<[Slot<usize>]> = Slot::<usize>::make_boxed_array(CAP);
        let recycle = recycling::DefaultRecycle::new();

        core.push_ref(&slots, &recycle).unwrap();
        core.push_ref(&slots, &recycle).unwrap();
        core.push_ref(&slots, &recycle).unwrap();
        core.pop_ref(&slots).unwrap();
        let _hold = core.pop_ref(&slots).unwrap();
        core.pop_ref(&slots).unwrap();
        core.push_ref(&slots, &recycle).unwrap();
        core.push_ref(&slots, &recycle).unwrap();
        core.pop_ref(&slots).unwrap();
        core.push_ref(&slots, &recycle).unwrap();
        assert!(matches!(
            core.push_ref(&slots, &recycle),
            Err(TrySendError::Full(()))
        ));

        core.has_dropped_slots = true;
    }
}
