#![cfg_attr(feature = "std", allow(dead_code))]
use crate::{
    loom::{
        atomic::{AtomicBool, Ordering::*},
        cell::{MutPtr, UnsafeCell},
    },
    util::Backoff,
};
use core::{fmt, ops};

#[derive(Debug)]
pub(crate) struct Mutex<T> {
    locked: AtomicBool,
    data: UnsafeCell<T>,
}

pub(crate) struct MutexGuard<'lock, T> {
    locked: &'lock AtomicBool,
    data: MutPtr<T>,
}

#[cfg(not(loom))]
pub(crate) const fn const_mutex<T>(data: T) -> Mutex<T> {
    Mutex {
        locked: AtomicBool::new(false),
        data: UnsafeCell::new(data),
    }
}

impl<T> Mutex<T> {
    #[cfg(loom)]
    pub(crate) fn new(data: T) -> Self {
        Self {
            locked: AtomicBool::new(false),
            data: UnsafeCell::new(data),
        }
    }

    #[inline]
    pub(crate) fn lock(&self) -> MutexGuard<'_, T> { panic!("STUB: not implemented") }
}

impl<T> MutexGuard<'_, T> {
    
    #[inline]
    fn get_ref(&self) -> &T { panic!("STUB: not implemented") }
}

impl<T> ops::Deref for MutexGuard<'_, T> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &T { panic!("STUB: not implemented") }
}

impl<T> ops::DerefMut for MutexGuard<'_, T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut T { panic!("STUB: not implemented") }
}

impl<T> Drop for MutexGuard<'_, T> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

impl<T: fmt::Debug> fmt::Debug for MutexGuard<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

unsafe impl<T: Send> Send for Mutex<T> {}
unsafe impl<T: Send> Sync for Mutex<T> {}
unsafe impl<T: Send> Send for MutexGuard<'_, T> {}
unsafe impl<T: Send> Sync for MutexGuard<'_, T> {}
