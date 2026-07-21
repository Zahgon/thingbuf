
use super::*;
use crate::{
    loom::{
        atomic::{self, Ordering},
        sync::Arc,
        thread::{self, Thread},
    },
    recycling::{self, Recycle},
    util::Backoff,
    wait::queue,
    MAX_CAPACITY,
};
use core::{fmt, pin::Pin};
use errors::*;
use std::time::{Duration, Instant};

#[must_use]
pub fn channel<T: Default + Clone>(capacity: usize) -> (Sender<T>, Receiver<T>) { panic!("STUB: not implemented") }

#[must_use]
pub fn with_recycle<T, R: Recycle<T>>(
    capacity: usize,
    recycle: R,
) -> (Sender<T, R>, Receiver<T, R>) { panic!("STUB: not implemented") }

#[derive(Debug)]
pub struct Sender<T, R = recycling::DefaultRecycle> {
    inner: Arc<Inner<T, R>>,
}

#[derive(Debug)]
pub struct Receiver<T, R = recycling::DefaultRecycle> {
    inner: Arc<Inner<T, R>>,
}

struct Inner<T, R> {
    core: super::ChannelCore<Thread>,
    slots: Box<[Slot<T>]>,
    recycle: R,
}

#[cfg(not(all(loom, test)))]
feature! {
    #![feature = "static"]

    use crate::loom::atomic::AtomicBool;

    pub struct StaticChannel<T, const CAPACITY: usize, R = recycling::DefaultRecycle> {
        core: ChannelCore<Thread>,
        slots: [Slot<T>; CAPACITY],
        is_split: AtomicBool,
        recycle: R,
    }

    pub struct StaticSender<T: 'static, R: 'static = recycling::DefaultRecycle> {
        core: &'static ChannelCore<Thread>,
        slots: &'static [Slot<T>],
        recycle: &'static R,
    }

    pub struct StaticReceiver<T: 'static, R: 'static = recycling::DefaultRecycle> {
        core: &'static ChannelCore<Thread>,
        slots: &'static [Slot<T>],
        recycle: &'static R,
    }

    impl<T, const CAPACITY: usize> StaticChannel<T, CAPACITY> {
        
        #[must_use]
        pub const fn new() -> Self {
            Self {
                core: ChannelCore::new(CAPACITY),
                slots: Slot::make_static_array::<CAPACITY>(),
                is_split: AtomicBool::new(false),
                recycle: recycling::DefaultRecycle::new(),
            }
        }
    }

    impl<T, R, const CAPACITY: usize> StaticChannel<T, CAPACITY, R> {
        
        #[must_use]
        pub fn split(&'static self) -> (StaticSender<T, R>, StaticReceiver<T, R>) { panic!("STUB: not implemented") }

        #[must_use]
        pub fn try_split(&'static self) -> Option<(StaticSender<T, R>, StaticReceiver<T, R>)> { panic!("STUB: not implemented") }
    }

    impl<T, R> StaticSender<T, R>
    where
        R: Recycle<T>,
    {
        
        pub fn send_ref(&self) -> Result<SendRef<'_, T>, Closed> { panic!("STUB: not implemented") }

        pub fn send(&self, val: T) -> Result<(), Closed<T>> { panic!("STUB: not implemented") }

        #[cfg(not(all(test, loom)))]
        pub fn send_ref_timeout(&self, timeout: Duration) -> Result<SendRef<'_, T>, SendTimeoutError> { panic!("STUB: not implemented") }

        #[cfg(not(all(test, loom)))]
        pub fn send_timeout(&self, val: T, timeout: Duration) -> Result<(), SendTimeoutError<T>> { panic!("STUB: not implemented") }

        pub fn try_send_ref(&self) -> Result<SendRef<'_, T>, TrySendError> { panic!("STUB: not implemented") }

        pub fn try_send(&self, val: T) -> Result<(), TrySendError<T>> { panic!("STUB: not implemented") }

        #[inline]
        #[must_use]
        pub fn capacity(&self) -> usize { panic!("STUB: not implemented") }

        #[must_use]
        pub fn remaining(&self) -> usize { panic!("STUB: not implemented") }

        #[inline]
        #[must_use]
        pub fn len(&self) -> usize { panic!("STUB: not implemented") }

        #[inline]
        #[must_use]
        pub fn is_empty(&self) -> bool { panic!("STUB: not implemented") }
    }

    impl<T, R> Clone for StaticSender<T, R> {
        fn clone(&self) -> Self { panic!("STUB: not implemented") }
    }

    impl<T, R> Drop for StaticSender<T, R> {
        fn drop(&mut self) { panic!("STUB: not implemented") }
    }

    impl<T, R: fmt::Debug> fmt::Debug for StaticSender<T, R> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
    }

    impl<T, R> StaticReceiver<T, R> {
        
        pub fn recv_ref(&self) -> Option<RecvRef<'_, T>> { panic!("STUB: not implemented") }

        pub fn recv(&self) -> Option<T>
        where
            R: Recycle<T>,
        { panic!("STUB: not implemented") }

        #[cfg(not(all(test, loom)))]
        pub fn recv_ref_timeout(&self, timeout: Duration) -> Result<RecvRef<'_, T>, RecvTimeoutError> { panic!("STUB: not implemented") }

        #[cfg(not(all(test, loom)))]
        pub fn recv_timeout(&self, timeout: Duration) -> Result<T, RecvTimeoutError>
        where
            R: Recycle<T>,
        { panic!("STUB: not implemented") }

        pub fn try_recv_ref(&self) -> Result<RecvRef<'_, T>, TryRecvError>
        where
            R: Recycle<T>,
        { panic!("STUB: not implemented") }

        pub fn try_recv(&self) -> Result<T, TryRecvError>
        where
            R: Recycle<T>,
        { panic!("STUB: not implemented") }

        pub fn is_closed(&self) -> bool { panic!("STUB: not implemented") }

        #[inline]
        #[must_use]
        pub fn capacity(&self) -> usize { panic!("STUB: not implemented") }

        #[must_use]
        pub fn remaining(&self) -> usize { panic!("STUB: not implemented") }

        #[inline]
        #[must_use]
        pub fn len(&self) -> usize { panic!("STUB: not implemented") }

        #[inline]
        #[must_use]
        pub fn is_empty(&self) -> bool { panic!("STUB: not implemented") }
    }

    impl<'a, T, R> Iterator for &'a StaticReceiver<T, R> {
        type Item = RecvRef<'a, T>;

        fn next(&mut self) -> Option<Self::Item> { panic!("STUB: not implemented") }
    }

    impl<T, R> Drop for StaticReceiver<T, R> {
        fn drop(&mut self) { panic!("STUB: not implemented") }
    }

    impl<T, R: fmt::Debug> fmt::Debug for StaticReceiver<T, R> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
    }
}

impl_send_ref! {
    
    pub struct SendRef<Thread>;
}

impl_recv_ref! {
    
    pub struct RecvRef<Thread>;
}

impl<T, R> Sender<T, R>
where
    R: Recycle<T>,
{
    
    pub fn send_ref(&self) -> Result<SendRef<'_, T>, Closed> { panic!("STUB: not implemented") }

    pub fn send(&self, val: T) -> Result<(), Closed<T>> { panic!("STUB: not implemented") }

    #[cfg(not(all(test, loom)))]
    pub fn send_ref_timeout(&self, timeout: Duration) -> Result<SendRef<'_, T>, SendTimeoutError> { panic!("STUB: not implemented") }

    #[cfg(not(all(test, loom)))]
    pub fn send_timeout(&self, val: T, timeout: Duration) -> Result<(), SendTimeoutError<T>> { panic!("STUB: not implemented") }

    pub fn try_send_ref(&self) -> Result<SendRef<'_, T>, TrySendError> { panic!("STUB: not implemented") }

    pub fn try_send(&self, val: T) -> Result<(), TrySendError<T>> { panic!("STUB: not implemented") }

    #[inline]
    #[must_use]
    pub fn capacity(&self) -> usize { panic!("STUB: not implemented") }

    #[must_use]
    pub fn remaining(&self) -> usize { panic!("STUB: not implemented") }

    #[inline]
    #[must_use]
    pub fn len(&self) -> usize { panic!("STUB: not implemented") }

    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool { panic!("STUB: not implemented") }
}

impl<T, R> Clone for Sender<T, R> {
    fn clone(&self) -> Self { panic!("STUB: not implemented") }
}

impl<T, R> Drop for Sender<T, R> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

impl<T, R> Receiver<T, R> {
    
    pub fn recv_ref(&self) -> Option<RecvRef<'_, T>> { panic!("STUB: not implemented") }

    pub fn recv(&self) -> Option<T>
    where
        R: Recycle<T>,
    { panic!("STUB: not implemented") }

    #[cfg(not(all(test, loom)))]
    pub fn recv_ref_timeout(&self, timeout: Duration) -> Result<RecvRef<'_, T>, RecvTimeoutError> { panic!("STUB: not implemented") }

    #[cfg(not(all(test, loom)))]
    pub fn recv_timeout(&self, timeout: Duration) -> Result<T, RecvTimeoutError>
    where
        R: Recycle<T>,
    { panic!("STUB: not implemented") }

    pub fn try_recv_ref(&self) -> Result<RecvRef<'_, T>, TryRecvError> { panic!("STUB: not implemented") }

    pub fn try_recv(&self) -> Result<T, TryRecvError>
    where
        R: Recycle<T>,
    { panic!("STUB: not implemented") }

    pub fn is_closed(&self) -> bool { panic!("STUB: not implemented") }

    #[inline]
    #[must_use]
    pub fn capacity(&self) -> usize { panic!("STUB: not implemented") }

    #[must_use]
    pub fn remaining(&self) -> usize { panic!("STUB: not implemented") }

    #[inline]
    #[must_use]
    pub fn len(&self) -> usize { panic!("STUB: not implemented") }

    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool { panic!("STUB: not implemented") }
}

impl<'a, T, R> Iterator for &'a Receiver<T, R> {
    type Item = RecvRef<'a, T>;

    fn next(&mut self) -> Option<Self::Item> { panic!("STUB: not implemented") }
}

impl<T, R> Drop for Receiver<T, R> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

impl<T, R: fmt::Debug> fmt::Debug for Inner<T, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T, R> Drop for Inner<T, R> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

#[inline]
fn recv_ref<'a, T>(core: &'a ChannelCore<Thread>, slots: &'a [Slot<T>]) -> Option<RecvRef<'a, T>> { panic!("STUB: not implemented") }

#[cfg(not(all(test, loom)))]
#[inline]
fn recv_ref_timeout<'a, T>(
    core: &'a ChannelCore<Thread>,
    slots: &'a [Slot<T>],
    timeout: Duration,
) -> Result<RecvRef<'a, T>, RecvTimeoutError> { panic!("STUB: not implemented") }

#[inline]
fn send_ref<'a, T, R: Recycle<T>>(
    core: &'a ChannelCore<Thread>,
    slots: &'a [Slot<T>],
    recycle: &'a R,
) -> Result<SendRef<'a, T>, Closed<()>> { panic!("STUB: not implemented") }

#[cfg(not(all(test, loom)))]
#[inline]
fn send_ref_timeout<'a, T, R: Recycle<T>>(
    core: &'a ChannelCore<Thread>,
    slots: &'a [Slot<T>],
    recycle: &'a R,
    timeout: Duration,
) -> Result<SendRef<'a, T>, SendTimeoutError> { panic!("STUB: not implemented") }
