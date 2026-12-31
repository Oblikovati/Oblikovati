// SPDX-License-Identifier: GPL-2.0-only
//! Win32 custom-chrome non-client frame handling so no light strip appears above the app bar (#4239).
use crate::display_identity::display_identity;
use crate::win32_frame_math::{CustomHitTest, FrameRect, custom_client_rect, custom_hit_test};
use std::ptr;
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
    Graphics::Gdi::{
        CreateDCW, DeleteDC, GetDeviceCaps, GetMonitorInfoW, HORZSIZE, MONITOR_DEFAULTTONEAREST,
        MONITORINFO, MONITORINFOEXW, MonitorFromWindow, VERTSIZE,
    },
    UI::{
        HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi},
        WindowsAndMessaging::*,
    },
};

pub(super) fn toggle_maximize(hwnd: HWND) {
    // SAFETY: the caller gives its live window, and both calls have only numbers as other
    // parameters.
    unsafe {
        let cmd = if IsZoomed(hwnd) != 0 {
            SW_RESTORE
        } else {
            SW_MAXIMIZE
        };
        ShowWindow(hwnd, cmd);
    }
}

pub(super) type WindowCreateSpec<'a> = (
    *const u16,
    *const u16,
    u32,
    &'a RECT,
    windows_sys::Win32::Foundation::HINSTANCE,
);

pub(super) fn create_window_ex((class, title, style, r, inst): WindowCreateSpec<'_>) -> HWND {
    // SAFETY: the caller registered `class`, and `title` and `r` stay live during the call. The
    // null parameters mean no parent, no menu, and no creation data.
    unsafe {
        CreateWindowExW(
            0,
            class,
            title,
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            r.right - r.left,
            r.bottom - r.top,
            ptr::null_mut(),
            ptr::null_mut(),
            inst,
            ptr::null(),
        )
    }
}

pub(super) fn apply_dpi_rect(hwnd: HWND, lparam: LPARAM) {
    // SAFETY: `WM_DPICHANGED` gives a pointer to a `RECT` that is valid until the message returns;
    // `as_ref` refuses a null pointer.
    if let Some(r) = unsafe { (lparam as *const RECT).as_ref() } {
        // SAFETY: `hwnd` is the window that gets this message, and `SWP_NOZORDER` permits a null
        // second window.
        unsafe {
            SetWindowPos(
                hwnd,
                ptr::null_mut(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            )
        };
    }
}

pub(super) fn apply_custom_frame(hwnd: HWND) {
    // Force Windows to recompute WM_NCCALCSIZE now that GWLP_USERDATA is installed.
    // SAFETY: the caller gives its live window, and `SWP_NOZORDER` permits a null second window.
    unsafe {
        SetWindowPos(
            hwnd,
            ptr::null_mut(),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}

pub(super) fn handle_nc_calc_size(hwnd: HWND, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if wparam != 0
        // SAFETY: with a nonzero `wparam`, `WM_NCCALCSIZE` gives a pointer to `NCCALCSIZE_PARAMS`
        // that only this call uses until it returns; `as_mut` refuses a null pointer.
        && let Some(params) = unsafe { (lparam as *mut NCCALCSIZE_PARAMS).as_mut() }
    {
        let proposed = to_frame_rect(params.rgrc[0]);
        // SAFETY: `hwnd` is the window that gets this message.
        let maximized = unsafe { IsZoomed(hwnd) != 0 };
        let work_area = if maximized {
            monitor_work_area(hwnd)
        } else {
            None
        };
        let adjusted = custom_client_rect(proposed, maximized, work_area, frame_inset(hwnd));
        params.rgrc[0] = from_frame_rect(adjusted);
    }
    0
}

pub(super) fn handle_nc_hit_test(hwnd: HWND, lparam: LPARAM) -> LRESULT {
    let mut rect = RECT::default();
    // SAFETY: `hwnd` is the window that gets this message, and `rect` is a live, writable `RECT`.
    if unsafe { GetWindowRect(hwnd, &mut rect) } == 0 {
        return HTCLIENT as LRESULT;
    }
    let cursor = [lparam as i16 as i32, (lparam >> 16) as i16 as i32];
    let maximized = unsafe { IsZoomed(hwnd) != 0 }; // SAFETY: `hwnd` is live, as above.
    match custom_hit_test(to_frame_rect(rect), cursor, frame_inset(hwnd), maximized) {
        CustomHitTest::Client => HTCLIENT as LRESULT,
        CustomHitTest::Left => HTLEFT as LRESULT,
        CustomHitTest::Right => HTRIGHT as LRESULT,
        CustomHitTest::Top => HTTOP as LRESULT,
        CustomHitTest::Bottom => HTBOTTOM as LRESULT,
        CustomHitTest::TopLeft => HTTOPLEFT as LRESULT,
        CustomHitTest::TopRight => HTTOPRIGHT as LRESULT,
        CustomHitTest::BottomLeft => HTBOTTOMLEFT as LRESULT,
        CustomHitTest::BottomRight => HTBOTTOMRIGHT as LRESULT,
    }
}

pub(super) fn handle_nc_activate() -> LRESULT {
    // Suppress classic non-client frame repainting on focus transitions for custom-chrome windows.
    1
}

fn frame_inset(hwnd: HWND) -> [i32; 2] {
    // SAFETY: the call only reads a value of the window, and the callers give a live window.
    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
    // SAFETY: both parameters are numbers, and the call only reads a value of the system.
    let pad = unsafe { GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi) };
    // SAFETY: both parameters are numbers, as above.
    let x = unsafe { GetSystemMetricsForDpi(SM_CXSIZEFRAME, dpi) } + pad;
    // SAFETY: both parameters are numbers, as above.
    let y = unsafe { GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi) } + pad;
    [x.max(4), y.max(4)]
}

fn monitor_work_area(hwnd: HWND) -> Option<FrameRect> {
    // SAFETY: the callers give a live window, and the result is only a handle to compare and to
    // read.
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    if monitor.is_null() {
        return None;
    }
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..MONITORINFO::default()
    };
    // SAFETY: `info` is live and writable, and `cbSize` tells its true size.
    if unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
        return None;
    }
    Some(to_frame_rect(info.rcWork))
}

impl super::NativeWindow {
    /// The display that has the window. Example: `native.display_name()` is `\\.\DISPLAY1` with
    /// a size.
    pub fn display_name(&self) -> Option<String> {
        display_name(self.hwnd)
    }
}

/// The name of the display that has the window, and the size of its glass.
fn display_name(hwnd: HWND) -> Option<String> {
    // SAFETY: the caller gives a live window, and the result is only a handle to read.
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    // SAFETY: `info` is live and writable, and `cbSize` tells that it has the longer form. A null
    // monitor gives zero.
    if unsafe { GetMonitorInfoW(monitor, (&raw mut info).cast()) } == 0 {
        return None;
    }
    let output = String::from_utf16_lossy(&info.szDevice);
    let output = output.trim_end_matches('\0');
    Some(display_identity(output, glass_size(&info.szDevice)?))
}

/// The width and the height in millimeters.
fn glass_size(device: &[u16; 32]) -> Option<[i64; 2]> {
    // SAFETY: `device` is a terminated name from the system, and the other parameters are optional.
    let context = unsafe { CreateDCW(device.as_ptr(), ptr::null(), ptr::null(), ptr::null()) };
    if context.is_null() {
        return None;
    }
    // SAFETY: `context` is live until `DeleteDC`.
    let size = [HORZSIZE, VERTSIZE].map(|side| unsafe { GetDeviceCaps(context, side as i32) });
    // SAFETY: this function made `context` and does not use it again.
    unsafe { DeleteDC(context) };
    Some(size.map(i64::from))
}

fn to_frame_rect(rect: RECT) -> FrameRect {
    FrameRect {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    }
}

fn from_frame_rect(rect: FrameRect) -> RECT {
    RECT {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    }
}

#[cfg(test)]
mod tests {
    use super::super::NativeWindow;
    use super::*;
    use windows_sys::Win32::{Foundation::POINT, Graphics::Gdi::ClientToScreen};

    #[test]
    fn custom_chrome_window_has_zero_top_non_client_strip_restored_and_maximized() {
        let native =
            NativeWindow::create_with_setup("custom frame check", [800, 600], false, |_| {})
                .expect("create custom-chrome window");
        let mut win_rect = RECT::default();
        // SAFETY: `native` owns the window, and `win_rect` is a live, writable `RECT`.
        assert_ne!(unsafe { GetWindowRect(native.hwnd, &mut win_rect) }, 0);
        let mut client_origin = POINT { x: 0, y: 0 };
        assert_ne!(
            // SAFETY: `native` owns the window, and `client_origin` is a live, writable `POINT`.
            unsafe { ClientToScreen(native.hwnd, &mut client_origin) },
            0
        );
        assert_eq!(
            client_origin.y, win_rect.top,
            "restored custom-chrome window must have 0px top non-client strip"
        );

        // SAFETY: `native` owns the window until the end of the test.
        unsafe { ShowWindow(native.hwnd, SW_MAXIMIZE) };
        let work = monitor_work_area(native.hwnd).expect("monitor work area");
        let mut max_origin = POINT { x: 0, y: 0 };
        // SAFETY: `native` owns the window, and `max_origin` is a live, writable `POINT`.
        assert_ne!(unsafe { ClientToScreen(native.hwnd, &mut max_origin) }, 0);
        assert_eq!(
            max_origin.y, work.top,
            "maximized custom-chrome window must start at exact monitor work-area top"
        );
    }
}
