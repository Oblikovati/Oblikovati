// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, Ordering};
#[repr(C)]
struct NativeInputStyles {
    count_styles: std::ffi::c_ushort,
    supported_styles: *mut std::ffi::c_ulong,
}

pub(super) struct NativeInputMethod {
    api: Rc<NativeX11>,
    _display: Handle<AspectDisplayConnection>,
    method: NonNull<xlib::_XIM>,
    context: Option<NonNull<xlib::_XIC>>,
    alive: Box<AtomicBool>,
}

impl NativeInputMethod {
    pub(super) fn open(
        api: Rc<NativeX11>,
        display: Handle<AspectDisplayConnection>,
        window: u64,
    ) -> Result<Self, String> {
        let owner = display.get_display_aspect() as *mut xlib::Display;
        let method = open_native_input_method(&api.api, owner, window)?;
        let mut input = Self {
            api,
            _display: display,
            method,
            context: None,
            alive: Box::new(AtomicBool::new(true)),
        };
        input.register_retirement()?;
        input.create_context(window)?;
        Ok(input)
    }
    fn register_retirement(&self) -> Result<(), String> {
        let mut callback = xlib::XIMCallback {
            client_data: (&*self.alive as *const AtomicBool).cast_mut().cast(),
            callback: Some(input_method_retired),
        };
        register_native_retirement(self, &mut callback)
    }
    fn create_context(&mut self, window: u64) -> Result<(), String> {
        let style = (xlib::XIMPreeditNothing | xlib::XIMStatusNothing) as std::ffi::c_ulong;
        self.require_input_style(style)?;
        self.context = Some(create_native_context(self, window, style)?);
        Ok(())
    }
    fn require_input_style(&self, requested: std::ffi::c_ulong) -> Result<(), String> {
        let styles = native_input_styles(self)?;
        supported_style(&styles, requested)
    }
    pub(super) fn focus(&self, focused: bool) -> Result<(), String> {
        self.require_live_context()?;
        let context = self.context.expect("live context").as_ptr();
        // SAFETY: `require_live_context` made sure that the server did not retire this context.
        unsafe {
            if focused {
                (self.api.api.XSetICFocus)(context);
            } else {
                (self.api.api.XUnsetICFocus)(context);
            }
        }
        Ok(())
    }
    pub(super) fn committed_text(&self, event: &mut xlib::XKeyEvent) -> Result<String, String> {
        self.require_live_context()?;
        let owner = self._display.get_display_aspect() as *mut xlib::Display;
        require_owned_commit(event, owner)?;
        lookup_committed_text(self, event)
    }
    fn require_live_context(&self) -> Result<(), String> {
        if !self.alive.load(Ordering::Acquire) || self.context.is_none() {
            return Err(format!(
                "XIM context alive={}: expected a live owned input method and context",
                self.alive.load(Ordering::Acquire)
            ));
        }
        Ok(())
    }
}
struct OwnedInputStyles<'a> {
    api: &'a xlib::Xlib,
    pointer: NonNull<NativeInputStyles>,
}
impl Drop for OwnedInputStyles<'_> {
    fn drop(&mut self) {
        // SAFETY: Xlib allocated this list, this value owns it, and nothing uses it after this.
        unsafe { (self.api.XFree)(self.pointer.as_ptr().cast()) };
    }
}
/// Xlib copies the callback. Its data is the box `alive`, which stays at one address until
/// `NativeInputMethod` has closed the method.
fn register_native_retirement(
    input: &NativeInputMethod,
    callback: &mut xlib::XIMCallback,
) -> Result<(), String> {
    let rejected = raw_set_callback(input, callback);
    if rejected.is_null() {
        return Ok(());
    }
    // SAFETY: the pointer is not null, and Xlib gives the static name of the refused attribute.
    let name = unsafe { CStr::from_ptr(rejected) };
    Err(format!(
        "XIM callback attribute {name:?}: expected owned retirement notification"
    ))
}
fn raw_set_callback(
    input: &NativeInputMethod,
    callback: &mut xlib::XIMCallback,
) -> *mut std::ffi::c_char {
    // SAFETY: `input` owns the method, the data of the callback is live as told above, and null
    // ends the list.
    unsafe {
        (input.api.api.XSetIMValues)(
            input.method.as_ptr(),
            c"destroyCallback".as_ptr(),
            callback,
            std::ptr::null::<std::ffi::c_char>(),
        )
    }
}
fn create_native_context(
    input: &NativeInputMethod,
    window: u64,
    style: std::ffi::c_ulong,
) -> Result<NonNull<xlib::_XIC>, String> {
    let context = raw_create_ic(input, window as xlib::Window, style);
    NonNull::new(context).ok_or_else(|| {
        format!("XCreateIC window {window}, style {style}: expected a live input context")
    })
}

fn raw_create_ic(
    input: &NativeInputMethod,
    win: xlib::Window,
    style: std::ffi::c_ulong,
) -> xlib::XIC {
    let nul = std::ptr::null::<std::ffi::c_char>();
    // SAFETY: `input` owns the method, each attribute has its XIM type, and null ends the list.
    unsafe {
        (input.api.api.XCreateIC)(
            input.method.as_ptr(),
            c"inputStyle".as_ptr(),
            style,
            c"clientWindow".as_ptr(),
            win,
            c"focusWindow".as_ptr(),
            win,
            nul,
        )
    }
}
fn native_input_styles(input: &NativeInputMethod) -> Result<Vec<std::ffi::c_ulong>, String> {
    let styles = queried_style_allocation(input)?;
    // #3794: keep nullable FFI output out of the owner and copy before native retirement.
    // SAFETY: `styles` owns the list that Xlib filled, and it stays live until the copy is done.
    unsafe { copy_input_styles(styles.pointer.as_ref()) }
}
fn queried_style_allocation(input: &NativeInputMethod) -> Result<OwnedInputStyles<'_>, String> {
    let mut pointer = std::ptr::null_mut();
    let nul = std::ptr::null::<std::ffi::c_char>();
    let key = c"queryInputStyle".as_ptr();
    let rejected =
        // SAFETY: `input` owns the method, `pointer` is live and writable, and the list ends with
        // null.
        unsafe { (input.api.api.XGetIMValues)(input.method.as_ptr(), key, &mut pointer, nul) };
    let styles = OwnedInputStyles {
        api: &input.api.api,
        pointer: require_style_pointer(pointer)?,
    };
    if !rejected.is_null() {
        return Err(format!(
            "XIM style query {:?}: expected an owned supported-style list",
            styles.pointer
        ));
    }
    Ok(styles)
}
fn require_style_pointer(
    pointer: *mut NativeInputStyles,
) -> Result<NonNull<NativeInputStyles>, String> {
    NonNull::new(pointer).ok_or_else(|| {
        format!("XIM style query {pointer:?}: expected a nonnull owned supported-style list")
    })
}
/// # Safety
/// Only Xlib may call this function, with the `client_data` that `register_retirement` gave it.
unsafe extern "C" fn input_method_retired(_: xlib::XIM, owner: xlib::XPointer, _: xlib::XPointer) {
    // SAFETY: `owner` is the box `alive`, which stays until the method is closed, and it has only
    // atomic changes.
    if let Some(alive) = unsafe { owner.cast::<AtomicBool>().as_ref() } {
        alive.store(false, Ordering::Release);
    }
}
/// # Safety
/// `supported_styles` must be null or point to `count_styles` initialized values.
unsafe fn copy_input_styles(styles: &NativeInputStyles) -> Result<Vec<std::ffi::c_ulong>, String> {
    if styles.count_styles == 0 || styles.supported_styles.is_null() {
        return Err(format!(
            "XIM styles count {}: expected a nonempty owned style list",
            styles.count_styles
        ));
    }
    // SAFETY: the pointer is not null, and the caller tells that it has `count_styles` values.
    let offered = unsafe {
        std::slice::from_raw_parts(styles.supported_styles, usize::from(styles.count_styles))
    };
    Ok(offered.to_vec())
}
fn supported_style(
    offered: &[std::ffi::c_ulong],
    requested: std::ffi::c_ulong,
) -> Result<(), String> {
    if offered.contains(&requested) {
        return Ok(());
    }
    Err(format!(
        "XIM styles {offered:?}: expected root preedit/status style {requested}"
    ))
}
impl Drop for NativeInputMethod {
    fn drop(&mut self) {
        // XIM destroy notification retires contexts; touching them afterward is invalid.
        if !self.alive.swap(false, Ordering::AcqRel) {
            return;
        }
        // SAFETY: `alive` was true, thus the server did not retire these handles. This value owns
        // them, and the context goes before its method.
        unsafe {
            if let Some(context) = self.context.take() {
                (self.api.api.XDestroyIC)(context.as_ptr());
            }
            (self.api.api.XCloseIM)(self.method.as_ptr());
        }
    }
}
struct Utf8LookupReply {
    count: i32,
    status: i32,
}
trait CommittedTextLookup {
    fn lookup(&self, event: &mut xlib::XKeyEvent, buffer: &mut [u8]) -> Utf8LookupReply;
}
impl CommittedTextLookup for NativeInputMethod {
    fn lookup(&self, event: &mut xlib::XKeyEvent, buffer: &mut [u8]) -> Utf8LookupReply {
        let mut status = xlib::XLookupNone;
        // SAFETY: the callers use a live context, and `buffer` has the number of writable bytes
        // that the call gets. The null pointer means that no key symbol is necessary.
        let count = unsafe {
            (self.api.api.Xutf8LookupString)(
                self.context.expect("live context").as_ptr(),
                event,
                buffer.as_mut_ptr().cast(),
                buffer.len() as i32,
                std::ptr::null_mut(),
                &mut status,
            )
        };
        Utf8LookupReply { count, status }
    }
}
fn lookup_committed_text(
    lookup: &impl CommittedTextLookup,
    event: &mut xlib::XKeyEvent,
) -> Result<String, String> {
    let mut buffer = vec![0; 64];
    let mut reply = lookup.lookup(event, &mut buffer);
    if reply.status == xlib::XBufferOverflow {
        buffer = required_commit_buffer(reply.count)?;
        reply = lookup.lookup(event, &mut buffer);
    }
    decode_committed_reply(&buffer, reply)
}
fn required_commit_buffer(required: i32) -> Result<Vec<u8>, String> {
    let count = usize::try_from(required)
        .ok()
        .filter(|count| *count > 0)
        .ok_or_else(|| {
            format!("XIM required UTF-8 length {required}: expected positive buffer capacity")
        })?;
    let mut buffer = Vec::new();
    buffer.try_reserve_exact(count).map_err(|cause| {
        format!("XIM UTF-8 capacity {count}: expected an allocatable commit buffer: {cause}")
    })?;
    buffer.resize(count, 0);
    Ok(buffer)
}
fn decode_committed_reply(buffer: &[u8], reply: Utf8LookupReply) -> Result<String, String> {
    if matches!(reply.status, xlib::XLookupNone | xlib::XLookupKeySym) {
        return empty_commit(reply);
    }
    if !matches!(reply.status, xlib::XLookupChars | xlib::XLookupBoth) {
        return Err(format!(
            "XIM UTF-8 status {}, length {}: expected a completed character lookup",
            reply.status, reply.count
        ));
    }
    let count = commit_byte_count(reply.count, buffer.len())?;
    let bytes = &buffer[..count];
    let committed = std::str::from_utf8(bytes)
        .map_err(|cause| format!("XIM commit {bytes:?}: expected valid UTF-8: {cause}"))?;
    Ok(committed.chars().filter(|ch| !ch.is_control()).collect())
}
fn open_native_input_method(
    api: &xlib::Xlib,
    owner: *mut xlib::Display,
    window: u64,
) -> Result<NonNull<xlib::_XIM>, String> {
    // SAFETY: the caller keeps the connection `owner` open, and null means the default resources.
    let method = unsafe {
        (api.XOpenIM)(
            owner,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    NonNull::new(method)
        .ok_or_else(|| format!("XOpenIM for window {window}, XMODIFIERS={:?}: expected an available configured input method", std::env::var_os("XMODIFIERS")))
}
fn require_owned_commit(event: &xlib::XKeyEvent, owner: *mut xlib::Display) -> Result<(), String> {
    if event.type_ != xlib::KeyPress || owner.is_null() || event.display != owner {
        return Err(format!(
            "XIM key type {}, display {:?}: expected KeyPress on the owned display {:?}",
            event.type_, event.display, owner
        ));
    }
    Ok(())
}
fn empty_commit(reply: Utf8LookupReply) -> Result<String, String> {
    if reply.count != 0 {
        return Err(format!(
            "XIM no-character status {}, length {}: expected zero committed bytes",
            reply.status, reply.count
        ));
    }
    Ok(String::new())
}
fn commit_byte_count(count: i32, capacity: usize) -> Result<usize, String> {
    let count = usize::try_from(count)
        .ok()
        .filter(|count| *count <= capacity)
        .ok_or_else(|| {
            format!(
                "XIM UTF-8 length {}, capacity {}: expected an in-buffer nonnegative length",
                count, capacity
            )
        })?;
    Ok(count)
}
pub(super) fn configure_input_locale(api: &xlib::Xlib) -> Result<(), String> {
    // LC_CTYPE is configured before native renderer threads; modelling numbers retain their locale.
    configure_character_locale()?;
    // SAFETY: the caller configured the locale, and the call has no parameters.
    if unsafe { (api.XSupportsLocale)() } == 0
        // SAFETY: the text is static and terminated, and the result is only compared with null.
        || unsafe { (api.XSetLocaleModifiers)(c"".as_ptr()) }.is_null()
    {
        return Err(format!(
            "native XIM locale {}, XMODIFIERS={:?}: expected supported locale and configured input-method modifiers",
            input_locale_environment(),
            std::env::var_os("XMODIFIERS")
        ));
    }
    Ok(())
}
fn configure_character_locale() -> Result<(), String> {
    // SAFETY: the text is static and terminated. This is before the renderer threads, thus no other
    // thread reads the locale.
    if unsafe { libc::setlocale(libc::LC_CTYPE, c"".as_ptr()) }.is_null() {
        return Err(format!(
            "native input locale {}: expected the configured LC_CTYPE locale to be available",
            input_locale_environment()
        ));
    }
    Ok(())
}
fn input_locale_environment() -> String {
    ["LC_ALL", "LC_CTYPE", "LANG"]
        .into_iter()
        .map(|name| format!("{name}={:?}", std::env::var_os(name)))
        .collect::<Vec<_>>()
        .join(", ")
}
#[cfg(test)]
mod tests;
