pub(crate) use crate::loom::sync::MutexGuard;

use std::sync::PoisonError;

#[derive(Debug)]
pub(crate) struct Mutex<T>(crate::loom::sync::Mutex<T>);

impl<T> Mutex<T> {
    pub(crate) fn new(data: T) -> Self { panic!("STUB: not implemented") }

    #[inline]
    pub(crate) fn lock(&self) -> MutexGuard<'_, T> { panic!("STUB: not implemented") }
}
