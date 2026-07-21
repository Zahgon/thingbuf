pub(crate) use self::inner::*;
pub(crate) use core::panic::*;

#[cfg(feature = "std")]
mod inner {
    pub(crate) fn panicking() -> bool { panic!("STUB: not implemented") }

    pub use std::panic::{catch_unwind, resume_unwind};
}

#[cfg(not(feature = "std"))]
mod inner {
    use super::*;
    pub(crate) fn panicking() -> bool { panic!("STUB: not implemented") }

    pub(crate) fn catch_unwind<F: FnOnce() -> R + UnwindSafe, R>(f: F) -> Result<R, ()> { panic!("STUB: not implemented") }

    pub(crate) fn resume_unwind(_: ()) -> ! { panic!("STUB: not implemented") }
}
