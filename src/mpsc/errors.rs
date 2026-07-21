
use core::fmt;

#[cfg(feature = "std")]
#[non_exhaustive]
#[derive(PartialEq, Eq)]
pub enum SendTimeoutError<T = ()> {
    
    Timeout(T),
    
    Closed(T),
}

#[non_exhaustive]
#[derive(PartialEq, Eq)]
pub enum TrySendError<T = ()> {
    
    Full(T),
    
    Closed(T),
}

#[cfg(feature = "std")]
#[non_exhaustive]
#[derive(Debug, PartialEq, Eq)]
pub enum RecvTimeoutError {
    
    Timeout,
    
    Closed,
}

#[non_exhaustive]
#[derive(Debug, PartialEq, Eq)]
pub enum TryRecvError {
    
    Empty,
    
    Closed,
}

#[derive(PartialEq, Eq)]
pub struct Closed<T = ()>(pub(crate) T);

impl<T> Closed<T> {
    
    pub fn into_inner(self) -> T { panic!("STUB: not implemented") }
}

impl<T> fmt::Debug for Closed<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T> fmt::Display for Closed<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl<T> std::error::Error for Closed<T> {}

#[cfg(feature = "std")]
impl SendTimeoutError {
    pub(crate) fn with_value<T>(self, value: T) -> SendTimeoutError<T> { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl<T> SendTimeoutError<T> {
    
    pub fn is_timeout(&self) -> bool { panic!("STUB: not implemented") }

    pub fn is_closed(&self) -> bool { panic!("STUB: not implemented") }

    pub fn into_inner(self) -> T { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl<T> fmt::Debug for SendTimeoutError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl<T> fmt::Display for SendTimeoutError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl<T> std::error::Error for SendTimeoutError<T> {}

impl TrySendError {
    pub(crate) fn with_value<T>(self, value: T) -> TrySendError<T> { panic!("STUB: not implemented") }
}

impl<T> TrySendError<T> {
    
    pub fn is_full(&self) -> bool { panic!("STUB: not implemented") }

    pub fn is_closed(&self) -> bool { panic!("STUB: not implemented") }

    pub fn into_inner(self) -> T { panic!("STUB: not implemented") }
}

impl<T> fmt::Debug for TrySendError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T> fmt::Display for TrySendError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl<T> std::error::Error for TrySendError<T> {}

#[cfg(feature = "std")]
impl std::error::Error for RecvTimeoutError {}

#[cfg(feature = "std")]
impl fmt::Display for RecvTimeoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl std::error::Error for TryRecvError {}

impl fmt::Display for TryRecvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}
