use crate::{
    recycling::{self, Recycle},
    Core, Full, Ref, Slot,
};
use core::fmt;

#[cfg_attr(docsrs, doc(cfg(feature = "static")))]
pub struct StaticThingBuf<T, const CAP: usize, R = recycling::DefaultRecycle> {
    core: Core,
    recycle: R,
    slots: [Slot<T>; CAP],
}

#[cfg(not(test))]
impl<T, const CAP: usize> StaticThingBuf<T, CAP> {
    
    #[must_use]
    pub const fn new() -> Self {
        Self::with_recycle(recycling::DefaultRecycle::new())
    }
}

impl<T, const CAP: usize, R> StaticThingBuf<T, CAP, R> {
    
    #[must_use]
    pub const fn with_recycle(recycle: R) -> Self {
        StaticThingBuf {
            core: Core::new(CAP),
            recycle,
            slots: Slot::make_static_array::<CAP>(),
        }
    }
}

impl<T, const CAP: usize, R> StaticThingBuf<T, CAP, R> {
    
    #[inline]
    pub fn capacity(&self) -> usize { panic!("STUB: not implemented") }

    pub fn remaining(&self) -> usize { panic!("STUB: not implemented") }

    #[inline]
    pub fn len(&self) -> usize { panic!("STUB: not implemented") }

    #[inline]
    pub fn is_empty(&self) -> bool { panic!("STUB: not implemented") }
}

impl<T, const CAP: usize, R> StaticThingBuf<T, CAP, R>
where
    R: Recycle<T>,
{
    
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

impl<T, const CAP: usize, R: fmt::Debug> fmt::Debug for StaticThingBuf<T, CAP, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T, const CAP: usize, R> Drop for StaticThingBuf<T, CAP, R> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}
