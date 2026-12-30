// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use std::{
    ffi::{c_char, c_int},
    panic::{AssertUnwindSafe, catch_unwind},
};
/// The borrowed C arguments: the method name, the payload, and its length.
type CRequest = (*const c_char, *const u8, c_int);
struct CopiedRequest {
    method: String,
    arguments: Vec<u8>,
}
pub(super) unsafe extern "C" fn host_call(
    method: *const c_char,
    arguments: *const u8,
    count: c_int,
    reply: *mut *mut u8,
    reply_length: *mut c_int,
) -> c_int {
    // SAFETY: the C caller obligations pass on unchanged.
    unsafe { answer(None, (method, arguments, count), reply, reply_length) }
}
/// Answer a call that came through `door`.
/// # Safety
/// The obligations of the C prototype apply to the pointers.
pub(super) unsafe fn answer(
    door: Option<usize>,
    request: CRequest,
    reply: *mut *mut u8,
    reply_length: *mut c_int,
) -> c_int {
    if reply.is_null() || reply_length.is_null() {
        return ffi::OBK_ERR;
    }
    // SAFETY: trusted callers provide writable aligned output slots; initialize them before any fallible work.
    unsafe {
        *reply = std::ptr::null_mut();
        *reply_length = 0;
    }
    let outcome = catch_invoke(door, request);
    // SAFETY: both output slots are not null (checked above); the C caller makes them writable.
    unsafe { buffers::write_reply(outcome, reply, reply_length) }
}

fn catch_invoke(door: Option<usize>, request: CRequest) -> Result<Vec<u8>, Error> {
    // SAFETY: the C caller obligations for the request pointers pass on unchanged.
    match catch_unwind(AssertUnwindSafe(|| unsafe { invoke(door, request) })) {
        Ok(result) => result,
        Err(_) => {
            retire_endpoint();
            Err(Error(
                "host dispatch panicked: expected a normal result; callback admission retired"
                    .into(),
            ))
        }
    }
}
unsafe fn invoke(door: Option<usize>, request: CRequest) -> Result<Vec<u8>, Error> {
    // SAFETY: the C caller obligations for the request pointers pass on unchanged.
    let request = unsafe { copy_request(request)? };
    let lease = lease_endpoint(door)?;
    let transport = &lease.endpoint.transport;
    transport.call_from(lease.addin.as_deref(), &request.method, &request.arguments)
}
unsafe fn copy_request((method, arguments, count): CRequest) -> Result<CopiedRequest, Error> {
    validate_shape(method, arguments, count)?;
    // SAFETY: null/length guards precede references; NUL termination and readable extents remain C caller obligations.
    let method = method_name(unsafe { CStr::from_ptr(method) })?;
    let arguments = if count == 0 {
        Vec::new()
    } else {
        // SAFETY: `validate_shape` refused a null pointer with a count; the C caller makes the extent readable.
        unsafe { std::slice::from_raw_parts(arguments, count as usize) }.to_vec()
    };
    Ok(CopiedRequest { method, arguments })
}

fn method_name(bytes: &CStr) -> Result<String, Error> {
    let name = bytes.to_str().map_err(|error| {
        Error(format!(
            "host method bytes {:?}: expected UTF-8; {error}",
            bytes.to_bytes()
        ))
    })?;
    Ok(name.to_owned())
}

fn validate_shape(method: *const c_char, arguments: *const u8, count: c_int) -> Result<(), Error> {
    if method.is_null() || count < 0 || (arguments.is_null() && count > 0) {
        return Err(Error(format!(
            "host request method {method:?}, payload {arguments:?}, C length {count}: expected nonnull method, nonnegative length and live nonempty payload"
        )));
    }
    Ok(())
}
