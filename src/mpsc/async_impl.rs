use super::*;
use crate::{
    loom::atomic::{self, Ordering},
    recycling,
    wait::queue,
};
use core::{
    future::Future,
    pin::Pin,
    task::{Context, Waker},
};
use errors::*;

feature! {
    #![feature = "alloc"]

    use crate::{MAX_CAPACITY, loom::sync::Arc};
    use alloc::boxed::Box;

    #[must_use]
    pub fn channel<T: Default + Clone>(capacity: usize) -> (Sender<T>, Receiver<T>) { panic!("STUB: not implemented") }

    #[must_use]
    pub fn with_recycle<T, R: Recycle<T>>(capacity: usize, recycle: R) -> (Sender<T, R>, Receiver<T, R>) { panic!("STUB: not implemented") }

    #[derive(Debug)]
    pub struct Receiver<T, R = recycling::DefaultRecycle> {
        inner: Arc<Inner<T, R>>,
    }

    #[derive(Debug)]
    pub struct Sender<T, R = recycling::DefaultRecycle> {
        inner: Arc<Inner<T, R>>,
    }

    struct Inner<T, R> {
        core: super::ChannelCore<Waker>,
        slots: Box<[Slot<T>]>,
        recycle: R,
    }

    impl<T, R> Sender<T, R>
    where
        R: Recycle<T>,
    {
        
        pub async fn send_ref(&self) -> Result<SendRef<'_, T>, Closed> { panic!("STUB: not implemented") }

        pub async fn send(&self, val: T) -> Result<(), Closed<T>> { panic!("STUB: not implemented") }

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
        
        pub fn recv_ref(&self) -> RecvRefFuture<'_, T> { panic!("STUB: not implemented") }

        pub fn recv(&self) -> RecvFuture<'_, T, R>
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

        pub fn poll_recv_ref(&self, cx: &mut Context<'_>) -> Poll<Option<RecvRef<'_, T>>> { panic!("STUB: not implemented") }

        pub fn poll_recv(&self, cx: &mut Context<'_>) -> Poll<Option<T>>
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

    impl<T, R> Drop for Receiver<T, R> {
        fn drop(&mut self) { panic!("STUB: not implemented") }
    }

    impl<T, R: fmt::Debug> fmt::Debug for Inner<T, R> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
    }

    impl<T, R> Drop for Inner<T, R> {
        fn drop(&mut self) { panic!("STUB: not implemented") }
    }
}

#[cfg(not(all(loom, test)))]
feature! {
    #![feature = "static"]
    use crate::loom::atomic::AtomicBool;

    pub struct StaticChannel<T, const CAPACITY: usize, R = recycling::DefaultRecycle> {
        core: ChannelCore<Waker>,
        recycle: R,
        slots: [Slot<T>; CAPACITY],
        is_split: AtomicBool,
    }

    pub struct StaticSender<T: 'static, R: 'static = recycling::DefaultRecycle> {
        core: &'static ChannelCore<Waker>,
        recycle: &'static R,
        slots: &'static [Slot<T>],
    }

    pub struct StaticReceiver<T: 'static, R: 'static = recycling::DefaultRecycle> {
        core: &'static ChannelCore<Waker>,
        recycle: &'static R,
        slots: &'static [Slot<T>],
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
        
        pub async fn send_ref(&self) -> Result<SendRef<'_, T>, Closed> { panic!("STUB: not implemented") }

        pub async fn send(&self, val: T) -> Result<(), Closed<T>> { panic!("STUB: not implemented") }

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

    impl<T> Clone for StaticSender<T> {
        fn clone(&self) -> Self { panic!("STUB: not implemented") }
    }

    impl<T, R> Drop for StaticSender<T, R> {
        fn drop(&mut self) { panic!("STUB: not implemented") }
    }

    impl<T, R: fmt::Debug> fmt::Debug for StaticSender<T, R> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
    }

    impl<T, R> StaticReceiver<T, R> {
        
        pub fn recv_ref(&self) -> RecvRefFuture<'_, T> { panic!("STUB: not implemented") }

        pub fn recv(&self) -> RecvFuture<'_, T, R>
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

        pub fn poll_recv_ref(&self, cx: &mut Context<'_>) -> Poll<Option<RecvRef<'_, T>>> { panic!("STUB: not implemented") }

        pub fn poll_recv(&self, cx: &mut Context<'_>) -> Poll<Option<T>>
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

    impl<T, R> Drop for StaticReceiver<T, R> {
        fn drop(&mut self) { panic!("STUB: not implemented") }
    }

    impl<T, R: fmt::Debug> fmt::Debug for StaticReceiver<T, R> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
    }
}

impl_send_ref! {
    
    pub struct SendRef<Waker>;
}

impl_recv_ref! {
    
    pub struct RecvRef<Waker>;
}

#[must_use = "futures do nothing unless you `.await` or poll them"]
pub struct RecvRefFuture<'a, T> {
    core: &'a ChannelCore<Waker>,
    slots: &'a [Slot<T>],
}

#[must_use = "futures do nothing unless you `.await` or poll them"]
pub struct RecvFuture<'a, T, R = recycling::DefaultRecycle> {
    core: &'a ChannelCore<Waker>,
    slots: &'a [Slot<T>],
    recycle: &'a R,
}

#[pin_project::pin_project(PinnedDrop)]
struct SendRefFuture<'sender, T, R> {
    core: &'sender ChannelCore<Waker>,
    slots: &'sender [Slot<T>],
    recycle: &'sender R,
    state: State,
    #[pin]
    waiter: queue::Waiter<Waker>,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum State {
    Start,
    Waiting,
    Done,
}

#[inline]
fn poll_recv_ref<'a, T>(
    core: &'a ChannelCore<Waker>,
    slots: &'a [Slot<T>],
    cx: &mut Context<'_>,
) -> Poll<Option<RecvRef<'a, T>>> { panic!("STUB: not implemented") }

impl<'a, T> Future for RecvRefFuture<'a, T> {
    type Output = Option<RecvRef<'a, T>>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> { panic!("STUB: not implemented") }
}

impl<'a, T, R> Future for RecvFuture<'a, T, R>
where
    R: Recycle<T>,
{
    type Output = Option<T>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> { panic!("STUB: not implemented") }
}

impl<'sender, T, R> Future for SendRefFuture<'sender, T, R>
where
    R: Recycle<T> + 'sender,
    T: 'sender,
{
    type Output = Result<SendRef<'sender, T>, Closed>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> { panic!("STUB: not implemented") }
}

#[pin_project::pinned_drop]
impl<T, R> PinnedDrop for SendRefFuture<'_, T, R> {
    fn drop(self: Pin<&mut Self>) { panic!("STUB: not implemented") }
}

#[cfg(feature = "alloc")]
#[cfg(test)]
mod tests {
    use super::*;

    fn _assert_sync<T: Sync>(_: T) {}
    fn _assert_send<T: Send>(_: T) {}

    #[test]
    fn recv_ref_future_is_send() {
        fn _compiles() {
            let (_, rx) = channel::<usize>(10);
            _assert_send(rx.recv_ref());
        }
    }

    #[test]
    fn recv_ref_future_is_sync() {
        fn _compiles() {
            let (_, rx) = channel::<usize>(10);
            _assert_sync(rx.recv_ref());
        }
    }

    #[test]
    fn send_ref_future_is_send() {
        fn _compiles() {
            let (tx, _) = channel::<usize>(10);
            _assert_send(tx.send_ref());
        }
    }

    #[test]
    fn send_ref_future_is_sync() {
        fn _compiles() {
            let (tx, _) = channel::<usize>(10);
            _assert_sync(tx.send_ref());
        }
    }
}
