// SPDX-License-Identifier: GPL-2.0-only
//! One C entry function for each add-in. An add-in can call the host from its own threads, and the
//! C ABI does not name the caller; the entry that the library got is the only sign of it (#4389).
use super::{entry::answer, *};
use std::ffi::{c_char, c_int};

macro_rules! doors {
    ($($door:literal)*) => { [$(host_call_through::<$door>),*] };
}

/// The compiler must make each function, thus the number of add-ins has a limit.
pub(super) const DOORS: [ffi::ObkHostCall; 64] = doors!(
    0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15
    16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31
    32 33 34 35 36 37 38 39 40 41 42 43 44 45 46 47
    48 49 50 51 52 53 54 55 56 57 58 59 60 61 62 63
);

unsafe extern "C" fn host_call_through<const DOOR: usize>(
    method: *const c_char,
    arguments: *const u8,
    count: c_int,
    reply: *mut *mut u8,
    reply_length: *mut c_int,
) -> c_int {
    // SAFETY: the same C caller obligations as for the shared entry, passed on unchanged.
    unsafe { answer(Some(DOOR), (method, arguments, count), reply, reply_length) }
}
