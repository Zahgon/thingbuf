use crate::{recycling::{self, Recycle}, Core, Full, Ref, Slot, MAX_CAPACITY};
use alloc::boxed::Box;
use core::fmt;

#[cfg(all(loom, test))]
mod tests;

#[cfg_attr(docsrs, doc(cfg(feature = "alloc")))]
pub struct ThingBuf<T, R = recycling::DefaultRecycle> {
    pub(crate) core: Core,
    pub(crate) slots: Box<[Slot<T>]>,
    recycle: R,
}

impl<T: Default + Clone> ThingBuf<T> {
    
    #[must_use]
    pub fn new(capacity: usize) -> Self { panic!("STUB: not implemented") }
}

impl<T, R> ThingBuf<T, R> {
    
    #[inline]
    pub fn capacity(&self) -> usize { panic!("STUB: not implemented") }

    pub fn remaining(&self) -> usize { panic!("STUB: not implemented") }

    #[inline]
    pub fn len(&self) -> usize { panic!("STUB: not implemented") }

    #[inline]
    pub fn is_empty(&self) -> bool { panic!("STUB: not implemented") }
}

impl<T, R> ThingBuf<T, R>
where
    R: Recycle<T>,
{
    
    #[must_use]
    pub fn with_recycle(capacity: usize, recycle: R) -> Self { panic!("STUB: not implemented") }

    pub fn push_ref(&self) -> Result<Ref<'_, T>, Full> { panic!("STUB: not implemented") }

    #[inline]
    pub fn push(&self, val: T) -> Result<(), Full<T>> { panic!("STUB: not implemented") }

    #[inline]
    pub fn push_with<U>(&self, f: impl FnOnce(&mut T) -> U) -> Result<U, Full> { panic!("STUB: not implemented") }

    pub fn pop_ref(&self) -> Option<Ref<'_, T>> { panic!("STUB: not implemented") }

    #[inline]
    pub fn pop(&self) -> Option<T> { panic!("STUB: not implemented") }

    #[inline]
    pub fn pop_with<U>(&self, f: impl FnOnce(&mut T) -> U) -> Option<U> { panic!("STUB: not implemented") }
}

impl<T, R> Drop for ThingBuf<T, R> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

impl<T, R: fmt::Debug> fmt::Debug for ThingBuf<T, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}
