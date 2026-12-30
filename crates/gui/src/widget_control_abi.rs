// SPDX-License-Identifier: GPL-2.0-only
//! Scalar ImGui table, multiline input, and sized selectable bridges (#3803).
#[cfg(test)]
use imgui::SelectableFlags;
use imgui::{ImString, TableFlags, Ui, sys};
use std::ffi::{c_char, c_int, c_void};

unsafe extern "C" {
    fn oblikovati_gui_begin_table(
        id: *const c_char,
        columns: c_int,
        flags: c_int,
        outer_width: f32,
        outer_height: f32,
        inner_width: f32,
    ) -> bool;
    fn oblikovati_gui_input_text_multiline(
        label: *const c_char,
        buf: *mut c_char,
        buf_size: usize,
        width: f32,
        height: f32,
        flags: c_int,
        callback: sys::ImGuiInputTextCallback,
        user_data: *mut c_void,
    ) -> bool;
    #[cfg(test)]
    fn oblikovati_gui_selectable_sized(
        label: *const c_char,
        selected: bool,
        flags: c_int,
        width: f32,
        height: f32,
    ) -> bool;
}

/// Active ImGui table scope; `Drop` ends the table when `BeginTable` returned `true`.
pub(crate) struct TableToken<'ui> {
    _ui: &'ui Ui,
}

impl Drop for TableToken<'_> {
    fn drop(&mut self) {
        // SAFETY: this token is created only when BeginTable returned true for this live Ui frame.
        unsafe { sys::igEndTable() };
    }
}

/// Begin an ImGui table through scalar dimensions; example: `begin_table(ui, "##rows", 4)`.
#[cfg(test)]
pub(crate) fn begin_table<'ui>(ui: &'ui Ui, id: &str, columns: usize) -> Option<TableToken<'ui>> {
    begin_table_with_sizing(ui, id, columns, TableFlags::empty(), [0., 0.], 0.)
}

/// Begin a sized ImGui table without passing `ImVec2` across the FFI ABI (#3803).
pub(crate) fn begin_table_with_sizing<'ui>(
    ui: &'ui Ui,
    id: &str,
    columns: usize,
    flags: TableFlags,
    [w, h]: [f32; 2],
    inner_width: f32,
) -> Option<TableToken<'ui>> {
    let columns = c_int::try_from(columns).ok()?;
    let (id, bits) = (ImString::new(id), flags.bits() as c_int);
    // SAFETY: the Ui frame owns the current ImGui context and C++ consumes the NUL-terminated ID synchronously.
    let opened =
        unsafe { oblikovati_gui_begin_table(id.as_ptr(), columns, bits, w, h, inner_width) };
    opened.then(|| TableToken { _ui: ui })
}

/// Draw a selectable with an explicit scalar size; example: `selectable_sized(ui, "##tile", true, flags, [96., 112.])`.
#[cfg(test)]
pub(crate) fn selectable_sized(
    _: &Ui,
    label: &str,
    selected: bool,
    flags: SelectableFlags,
    size: [f32; 2],
) -> bool {
    let label = ImString::new(label);
    // SAFETY: the Ui frame owns the context and C++ consumes the NUL-terminated label synchronously.
    unsafe {
        oblikovati_gui_selectable_sized(
            label.as_ptr(),
            selected,
            flags.bits() as c_int,
            size[0],
            size[1],
        )
    }
}

/// Safe view of ImGui's active multiline text-edit callback payload.
pub(crate) struct MultilineCallbackData(*mut sys::ImGuiInputTextCallbackData);

impl MultilineCallbackData {
    /// The selected bytes, or an empty range at the cursor.
    pub(crate) fn selection(&self) -> std::ops::Range<usize> {
        // SAFETY: ImGui keeps the callback record valid during the callback.
        let (start, end, cursor) = unsafe {
            (
                (*self.0).SelectionStart,
                (*self.0).SelectionEnd,
                (*self.0).CursorPos,
            )
        };
        let (from, to) = if start == end {
            (cursor, cursor)
        } else {
            (start.min(end), start.max(end))
        };
        from.max(0) as usize..to.max(0) as usize
    }

    #[cfg(test)]
    pub(crate) fn str(&self) -> &str {
        // SAFETY: ImGui provides a valid UTF-8 buffer of length `BufTextLen` during the callback.
        unsafe {
            std::str::from_utf8(std::slice::from_raw_parts(
                (*self.0).Buf.cast::<u8>(),
                (*self.0).BufTextLen as usize,
            ))
            .expect("ImGui multiline buffer must remain valid UTF-8")
        }
    }
}

/// Edit a multiline string through the scalar C++ bridge without passing `ImVec2` across FFI (#3803).
pub(crate) fn input_text_multiline(ui: &Ui, label: &str, buf: &mut String, size: [f32; 2]) -> bool {
    run_multiline(
        ui,
        label,
        buf,
        size,
        sys::ImGuiInputTextFlags_CallbackResize as c_int,
        |_| {},
    )
}

/// Edit a multiline string with an `ALWAYS` callback through the scalar C++ bridge (#3803).
pub(crate) fn input_text_multiline_always<F: FnMut(&mut MultilineCallbackData)>(
    ui: &Ui,
    label: &str,
    buf: &mut String,
    size: [f32; 2],
    on_always: F,
) -> bool {
    let flags = (sys::ImGuiInputTextFlags_CallbackResize | sys::ImGuiInputTextFlags_CallbackAlways)
        as c_int;
    run_multiline(ui, label, buf, size, flags, on_always)
}

struct MultilineUserData<F> {
    buffer: *mut String,
    on_always: F,
}

fn run_multiline<F: FnMut(&mut MultilineCallbackData)>(
    _: &Ui,
    label: &str,
    buf: &mut String,
    size: [f32; 2],
    flags: c_int,
    on_always: F,
) -> bool {
    buf.push('\0');
    let (ptr, cap) = (buf.as_mut_ptr().cast(), buf.capacity());
    let mut ud = MultilineUserData {
        buffer: buf as *mut String,
        on_always,
    };
    let label = ImString::new(label);
    let changed = call_multiline_ffi(&label, (ptr, cap), (size, flags), &raw mut ud);
    trim_nul_terminator(buf);
    changed
}

fn call_multiline_ffi<F: FnMut(&mut MultilineCallbackData)>(
    label: &ImString,
    (ptr, cap): (*mut c_char, usize),
    ([w, h], flags): ([f32; 2], c_int),
    ud: *mut MultilineUserData<F>,
) -> bool {
    let cb = Some(multiline_callback::<F> as unsafe extern "C" fn(_) -> c_int);
    // SAFETY: `ptr` is NUL-terminated, `ud` outlives the synchronous call, and no `ImVec2` crosses FFI.
    unsafe {
        oblikovati_gui_input_text_multiline(label.as_ptr(), ptr, cap, w, h, flags, cb, ud.cast())
    }
}

fn trim_nul_terminator(buf: &mut String) {
    let cap = buf.capacity();
    // SAFETY: ImGui maintains a NUL terminator inside the string's allocation and writes valid UTF-8 before it.
    let bytes = unsafe { std::slice::from_raw_parts(buf.as_ptr(), cap) };
    if let Some(len) = bytes.iter().position(|byte| *byte == b'\0') {
        // SAFETY: `len < cap` and every byte before the NUL terminator was written as valid UTF-8 by ImGui.
        unsafe { buf.as_mut_vec().set_len(len) };
    }
}

/// # Safety
/// `data` must be the live callback record of an input whose `UserData` is a
/// `MultilineUserData<F>`.
unsafe extern "C" fn multiline_callback<F: FnMut(&mut MultilineCallbackData)>(
    data: *mut sys::ImGuiInputTextCallbackData,
) -> c_int {
    // SAFETY: ImGui passes our `MultilineUserData<F>` pointer and a live callback record.
    let event = unsafe { (*data).EventFlag as u32 };
    // SAFETY: `UserData` was set to `ud.cast()` in `input_text_multiline` and outlives this callback.
    let user_data = unsafe { &mut *((*data).UserData.cast::<MultilineUserData<F>>()) };
    if event == sys::ImGuiInputTextFlags_CallbackResize {
        // SAFETY: `data` is a live resize callback record and `user_data.buffer` is uniquely owned here.
        unsafe { resize_multiline_buffer(data, &mut *user_data.buffer) };
    } else if event == sys::ImGuiInputTextFlags_CallbackAlways {
        let mut view = MultilineCallbackData(data);
        (user_data.on_always)(&mut view);
    }
    0
}

/// # Safety
/// `data` must be a valid, non-null `ImGuiInputTextCallbackData` pointer from Dear ImGui's
/// `CallbackResize` invocation for `buffer`.
unsafe fn resize_multiline_buffer(data: *mut sys::ImGuiInputTextCallbackData, buffer: &mut String) {
    // SAFETY: caller guarantees `data` is a live `ImGuiInputTextCallbackData` record.
    let requested_size = unsafe { (*data).BufSize as usize };
    if requested_size > buffer.capacity() {
        buffer.reserve(requested_size - buffer.len());
        // SAFETY: `buffer` now owns at least `requested_size` bytes and `data` is exclusively borrowed.
        unsafe {
            (*data).Buf = buffer.as_mut_ptr().cast::<c_char>();
            (*data).BufDirty = true;
        }
    }
}
