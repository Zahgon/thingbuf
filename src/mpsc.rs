
use crate::{
    loom::{atomic::AtomicUsize, hint},
    recycling::{take, Recycle},
    wait::{Notify, WaitCell, WaitQueue, WaitResult},
    Core, Ref, Slot,
};
use core::{fmt, task::Poll};

pub mod errors;
use self::errors::{TryRecvError, TrySendError};

#[derive(Debug)]
struct ChannelCore<N> {
    core: Core,
    rx_wait: WaitCell<N>,
    tx_count: AtomicUsize,
    tx_wait: WaitQueue<N>,
}

struct SendRefInner<'a, T, N: Notify> {
    
    slot: Ref<'a, T>,
    _notify: NotifyRx<'a, N>,
}

struct RecvRefInner<'a, T, N: Notify + Unpin> {
    
    slot: Ref<'a, T>,
    _notify: crate::mpsc::NotifyTx<'a, N>,
}

struct NotifyRx<'a, N: Notify>(&'a WaitCell<N>);
struct NotifyTx<'a, N: Notify + Unpin>(&'a WaitQueue<N>);

impl<N> ChannelCore<N> {
    #[cfg(not(loom))]
    const fn new(capacity: usize) -> Self {
        Self {
            core: Core::new(capacity),
            rx_wait: WaitCell::new(),
            tx_count: AtomicUsize::new(1),
            tx_wait: WaitQueue::new(),
        }
    }

    #[cfg(loom)]
    fn new(capacity: usize) -> Self {
        Self {
            core: Core::new(capacity),
            rx_wait: WaitCell::new(),
            tx_count: AtomicUsize::new(1),
            tx_wait: WaitQueue::new(),
        }
    }
}

impl<N> ChannelCore<N>
where
    N: Notify + Unpin,
{
    fn close_rx(&self) { panic!("STUB: not implemented") }
}

impl<N> ChannelCore<N>
where
    N: Notify + Unpin,
{
    fn try_send_ref<'a, T, R>(
        &'a self,
        slots: &'a [Slot<T>],
        recycle: &R,
    ) -> Result<SendRefInner<'a, T, N>, TrySendError>
    where
        R: Recycle<T>,
    { panic!("STUB: not implemented") }

    fn try_send<T, R>(&self, slots: &[Slot<T>], val: T, recycle: &R) -> Result<(), TrySendError<T>>
    where
        R: Recycle<T>,
    { panic!("STUB: not implemented") }

    fn try_recv_ref<'a, T>(
        &'a self,
        slots: &'a [Slot<T>],
    ) -> Result<RecvRefInner<'a, T, N>, TryRecvError> { panic!("STUB: not implemented") }

    fn try_recv<T, R>(&self, slots: &[Slot<T>], recycle: &R) -> Result<T, TryRecvError>
    where
        R: Recycle<T>,
    { panic!("STUB: not implemented") }

    fn poll_recv_ref<'a, T>(
        &'a self,
        slots: &'a [Slot<T>],
        mk_waiter: impl Fn() -> N,
    ) -> Poll<Option<Ref<'a, T>>> { panic!("STUB: not implemented") }
}

impl<T, N: Notify> core::ops::Deref for SendRefInner<'_, T, N> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &Self::Target { panic!("STUB: not implemented") }
}

impl<T, N: Notify> core::ops::DerefMut for SendRefInner<'_, T, N> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target { panic!("STUB: not implemented") }
}

impl<T, N: Notify> SendRefInner<'_, T, N> {
    #[inline]
    pub(crate) fn with<U>(&self, f: impl FnOnce(&T) -> U) -> U { panic!("STUB: not implemented") }

    #[inline]
    pub(crate) fn with_mut<U>(&mut self, f: impl FnOnce(&mut T) -> U) -> U { panic!("STUB: not implemented") }
}

impl<T: fmt::Debug, N: Notify> fmt::Debug for SendRefInner<'_, T, N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T: fmt::Display, N: Notify> fmt::Display for SendRefInner<'_, T, N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T: fmt::Write, N: Notify> fmt::Write for SendRefInner<'_, T, N> {
    #[inline]
    fn write_str(&mut self, s: &str) -> fmt::Result { panic!("STUB: not implemented") }

    #[inline]
    fn write_char(&mut self, c: char) -> fmt::Result { panic!("STUB: not implemented") }

    #[inline]
    fn write_fmt(&mut self, f: fmt::Arguments<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T, N: Notify + Unpin> core::ops::Deref for RecvRefInner<'_, T, N> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &Self::Target { panic!("STUB: not implemented") }
}

impl<T, N: Notify + Unpin> core::ops::DerefMut for RecvRefInner<'_, T, N> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target { panic!("STUB: not implemented") }
}

impl<T: fmt::Debug, N: Notify + Unpin> fmt::Debug for RecvRefInner<'_, T, N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T: fmt::Display, N: Notify + Unpin> fmt::Display for RecvRefInner<'_, T, N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T: fmt::Write, N: Notify + Unpin> fmt::Write for RecvRefInner<'_, T, N> {
    #[inline]
    fn write_str(&mut self, s: &str) -> fmt::Result { panic!("STUB: not implemented") }

    #[inline]
    fn write_char(&mut self, c: char) -> fmt::Result { panic!("STUB: not implemented") }

    #[inline]
    fn write_fmt(&mut self, f: fmt::Arguments<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<N: Notify> Drop for NotifyRx<'_, N> {
    #[inline]
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

impl<N: Notify + Unpin> Drop for NotifyTx<'_, N> {
    #[inline]
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

macro_rules! impl_ref_inner {
    ($(#[$m:meta])*, $inner:ident, $name:ident, $notify:ty) => {
        $(#[$m])*
        pub struct $name<'a, T>($inner<'a, T, $notify>);

        impl<T> core::ops::Deref for $name<'_, T> {
            type Target = T;

            #[inline]
            fn deref(&self) -> &Self::Target {
                self.0.deref()
            }
        }

        impl<T> core::ops::DerefMut for $name<'_, T> {
            #[inline]
            fn deref_mut(&mut self) -> &mut Self::Target {
                self.0.deref_mut()
            }
        }

        impl<T: fmt::Debug> fmt::Debug for $name<'_, T> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }

        impl<T: fmt::Display> fmt::Display for $name<'_, T> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }

        impl<T: fmt::Write> fmt::Write for $name<'_, T> {
            #[inline]
            fn write_str(&mut self, s: &str) -> fmt::Result {
                self.0.write_str(s)
            }

            #[inline]
            fn write_char(&mut self, c: char) -> fmt::Result {
                self.0.write_char(c)
            }

            #[inline]
            fn write_fmt(&mut self, f: fmt::Arguments<'_>) -> fmt::Result {
                self.0.write_fmt(f)
            }
        }
    };
}

macro_rules! impl_send_ref {
    ($(#[$m:meta])* pub struct $name:ident<$notify:ty>;) => {
        impl_ref_inner!($(#[$m])*, SendRefInner, $name, $notify);
    };
}

macro_rules! impl_recv_ref {
    ($(#[$m:meta])* pub struct $name:ident<$notify:ty>;) => {
        impl_ref_inner!($(#[$m])*, RecvRefInner, $name, $notify);
    };
}

mod async_impl;
pub use self::async_impl::*;

feature! {
    #![feature = "std"]
    pub mod blocking;
}

#[cfg(all(loom, test))]
mod tests;
