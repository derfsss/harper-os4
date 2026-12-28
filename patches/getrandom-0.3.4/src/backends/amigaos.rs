//! AmigaOS 4 (clib4): arc4random_buf, the source Rust's std uses on this
//! target. It cannot fail. Added for librespot-play.
use crate::Error;
use core::mem::MaybeUninit;

#[inline]
pub fn fill_inner(dest: &mut [MaybeUninit<u8>]) -> Result<(), Error> {
    unsafe { libc::arc4random_buf(dest.as_mut_ptr().cast::<libc::c_void>(), dest.len()) };
    Ok(())
}

pub use crate::util::{inner_u32, inner_u64};
