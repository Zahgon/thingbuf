use crate::loom;
use core::{
    fmt,
    ops::{Deref, DerefMut},
};

pub(crate) mod mutex;
pub(crate) mod panic;

#[derive(Debug)]
pub(crate) struct Backoff(u8);

#[cfg_attr(any(target_arch = "x86_64", target_arch = "aarch64"), repr(align(128)))]
#[cfg_attr(
    not(any(target_arch = "x86_64", target_arch = "aarch64")),
    repr(align(64))
)]
#[derive(Clone, Copy, Default, Hash, PartialEq, Eq)]
pub(crate) struct CachePadded<T>(pub(crate) T);

impl Backoff {
    const MAX_SPINS: u8 = 3;
    const MAX_YIELDS: u8 = 6;
    #[inline]
    pub(crate) fn new() -> Self { panic!("STUB: not implemented") }

    #[inline(always)]
    pub(crate) fn spin(&mut self) { panic!("STUB: not implemented") }

    #[inline(always)]
    pub(crate) fn spin_yield(&mut self) { panic!("STUB: not implemented") }

    pub(crate) fn done_spinning(&self) -> bool { panic!("STUB: not implemented") }
}

impl<T> Deref for CachePadded<T> {
    type Target = T;

    fn deref(&self) -> &T { panic!("STUB: not implemented") }
}

impl<T> DerefMut for CachePadded<T> {
    fn deref_mut(&mut self) -> &mut T { panic!("STUB: not implemented") }
}

impl<T: fmt::Debug> fmt::Debug for CachePadded<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}
