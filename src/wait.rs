
use core::{fmt, task::Waker};

mod cell;
pub(crate) mod queue;
pub(crate) use self::{cell::WaitCell, queue::WaitQueue};

#[cfg(feature = "std")]
use crate::loom::thread;

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum WaitResult {
    
    Wait,
    
    Closed,
    
    Notified,
}

pub(crate) trait Notify: fmt::Debug + Clone {
    fn notify(self);

    fn same(&self, other: &Self) -> bool;
}

#[cfg(feature = "std")]
impl Notify for thread::Thread {
    #[inline]
    fn notify(self) { panic!("STUB: not implemented") }

    #[inline]
    fn same(&self, other: &Self) -> bool { panic!("STUB: not implemented") }
}

impl Notify for Waker {
    #[inline]
    fn notify(self) { panic!("STUB: not implemented") }

    #[inline]
    fn same(&self, other: &Self) -> bool { panic!("STUB: not implemented") }
}
