// SPDX-License-Identifier: GPL-2.0-only
//! Win32 owner-thread window and presentation of the Martensite offscreen target.
use crate::{ViewportEvent, ViewportReady, ViewportWake, types::valid_extent};
use martensite_tkernel::standard::Handle;
use martensite_tkservice::aspect::{AspectNeutralWindow, AspectWindowMembers};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    ptr,
    time::Duration,
};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
    Graphics::Gdi::{InvalidateRect, UpdateWindow},
    System::LibraryLoader::GetModuleHandleW,
    UI::HiDpi::{
        DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForSystem, GetDpiForWindow,
        SetProcessDpiAwarenessContext,
    },
    UI::WindowsAndMessaging::*,
};
mod app_icon;
mod clipboard;
mod frame;
mod input;
mod pixels;
pub use clipboard::WindowsClipboard;

#[derive(Default)]
struct WindowEvents {
    queue: RefCell<VecDeque<ViewportEvent>>,
    frame: RefCell<Option<pixels::WindowFrame>>,
    custom_frame: Cell<bool>,
    mapped: Cell<bool>,
    wheel: Cell<i32>,
    releasing_capture: Cell<bool>,
    press_clock: crate::press_clock::PressClock,
    surrogate: Cell<Option<u16>>,
}

pub(crate) struct NativeWindow {
    // The pointer installed in GWLP_USERDATA stays valid until DestroyWindow returns.
    events: std::rc::Rc<WindowEvents>,
    hwnd: HWND,
    style: u32,
    pub window: Handle<AspectNeutralWindow>,
}
/// The `HWND` that a setup gets before the window is visible.
pub type WindowHandle = isize;
const STYLE: u32 = WS_POPUP | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;

impl NativeWindow {
    /// Create a hidden window, give it to `setup`, and then show it.
    pub fn create_with_setup(
        title: &str,
        extent: [u32; 2],
        system_frame: bool,
        setup: impl FnOnce(WindowHandle),
    ) -> Result<Self, String> {
        let style = if system_frame {
            WS_OVERLAPPEDWINDOW
        } else {
            STYLE
        };
        Self::create_with_style(title, extent, style, setup)
    }
    fn create_with_style(
        title: &str,
        extent: [u32; 2],
        style: u32,
        setup: impl FnOnce(WindowHandle),
    ) -> Result<Self, String> {
        ensure_dpi_awareness();
        // SAFETY: the call has no parameters and only reads a value of the system.
        let dpi = unsafe { GetDpiForSystem() }.max(96);
        let [width, height] = physical_extent(extent, dpi)?;
        let hwnd = create_raw_window(title, width, height, style)?;
        app_icon::apply(hwnd, dpi);
        let native = Self::bind_window(hwnd, style, width, height);
        setup(hwnd as isize);
        native.mapped(true)?;
        native.refresh_extent();
        Ok(native)
    }
    fn bind_window(hwnd: HWND, style: u32, width: i32, height: i32) -> Self {
        let events = std::rc::Rc::<WindowEvents>::default();
        events.custom_frame.set(style == STYLE);
        let window = Handle::new(AspectNeutralWindow::default());
        window.set_virtual(true);
        window.set_size(width, height);
        // SAFETY: `hwnd` is the new window of this thread. The `Rc` keeps the address of the events
        // fixed, and `NativeWindow` holds it until `DestroyWindow` returns.
        unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, ptr::from_ref(events.as_ref()) as isize) };
        if style == STYLE {
            frame::apply_custom_frame(hwnd);
        }
        Self {
            events,
            hwnd,
            style,
            window,
        }
    }
    /// Perform a minimize, maximize-toggle, or caption-drag window action.
    pub fn window_action(&self, action: crate::ViewportWindowAction) -> Result<(), String> {
        use crate::ViewportWindowAction as Action;
        match action {
            // SAFETY: `self` owns the window until `Drop`, thus the handle is valid here.
            Action::Minimize => unsafe {
                ShowWindow(self.hwnd, SW_MINIMIZE);
            },
            Action::ToggleMaximize => frame::toggle_maximize(self.hwnd),
            // SAFETY: `self` owns the window, and the message has no pointer in its parameters.
            Action::Move => unsafe {
                windows_sys::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture();
                SendMessageW(self.hwnd, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
            },
        }
        Ok(())
    }
    /// Bring the Win32 window to the foreground for accessibility focus.
    pub fn request_accessible_focus(&self) -> Result<(), String> {
        // SAFETY: `self` owns the window until `Drop`, thus the handle is valid here.
        if unsafe { SetForegroundWindow(self.hwnd) } == 0 {
            return Err(win_error("focus accessible viewport window"));
        }
        Ok(())
    }
    /// Return whether the Win32 window is currently maximized.
    pub fn window_maximized(&self) -> Result<bool, String> {
        // SAFETY: `self` owns the window until `Drop`, thus the handle is valid here.
        Ok(unsafe { IsZoomed(self.hwnd) != 0 })
    }
    /// Sync the virtual window dimensions with the current Win32 client rectangle.
    pub fn refresh_extent(&self) {
        let mut rect = RECT::default();
        // SAFETY: `self` owns the window, and `rect` is a live, writable `RECT`.
        if unsafe { GetClientRect(self.hwnd, &mut rect) } != 0 && rect.right > 0 && rect.bottom > 0
        {
            self.window.set_size(rect.right, rect.bottom);
        }
    }
    /// Return the window DPI scaling factor relative to 96 DPI.
    pub fn backing_scale(&self) -> f32 {
        // SAFETY: `self` owns the window until `Drop`, thus the handle is valid here.
        let dpi = unsafe { GetDpiForWindow(self.hwnd) };
        if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 }
    }
    /// Resize the Win32 window to fit the requested client pixel extent.
    pub fn resize(&self, extent: [u32; 2]) -> Result<(), String> {
        let [width, height] = valid_extent(extent)?;
        let rect = window_rect(width, height, self.style)?;
        // SAFETY: `self` owns the window, and `SWP_NOZORDER` permits a null second window.
        if unsafe {
            SetWindowPos(
                self.hwnd,
                ptr::null_mut(),
                0,
                0,
                rect.right - rect.left,
                rect.bottom - rect.top,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            )
        } == 0
        {
            return Err(win_error("resize viewport window"));
        }
        Ok(())
    }
    /// Return whether the Win32 window is visible and not minimized.
    pub fn is_mapped(&self) -> bool {
        // SAFETY: `self` owns the window, and both calls only read its state.
        unsafe { IsWindowVisible(self.hwnd) != 0 && IsIconic(self.hwnd) == 0 }
    }
    /// Show or hide the Win32 window and record the resulting mapping state.
    pub fn mapped(&self, mapped: bool) -> Result<(), String> {
        // SAFETY: `self` owns the window until `Drop`, thus the handle is valid here.
        unsafe { ShowWindow(self.hwnd, if mapped { SW_RESTORE } else { SW_HIDE }) };
        self.events.observe_mapping(self.hwnd);
        Ok(())
    }
    /// Pump Win32 thread messages and drain up to `limit` queued viewport events.
    pub fn poll(&self, limit: usize) -> Result<Vec<ViewportEvent>, String> {
        for _ in 0..limit {
            if self.events.queue.borrow().len() >= limit || !self.pump_one_message() {
                break;
            }
        }
        let mut queue = self.events.queue.borrow_mut();
        let count = queue.len().min(limit);
        Ok(queue.drain(..count).collect())
    }
    fn pump_one_message(&self) -> bool {
        let mut msg = MSG::default();
        // Pump thread input as well as window messages, since IME uses helper windows.
        // SAFETY: `msg` is a live, writable `MSG`, and a null window means all of this thread.
        if unsafe { PeekMessageW(&mut msg, ptr::null_mut(), 0, 0, PM_REMOVE) } == 0 {
            return false;
        }
        if msg.message == WM_QUIT {
            self.events.push(ViewportEvent::CloseRequested);
            return false;
        }
        // SAFETY: `PeekMessageW` filled `msg`, and both calls only read it.
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        true
    }
    /// Wait until pending native events or the wake signal become ready.
    pub fn wait_events(
        &self,
        wake: &ViewportWake,
        timeout: Option<Duration>,
    ) -> Result<ViewportReady, String> {
        if self.has_pending_input() {
            let mut ready = wake.wait(Some(Duration::ZERO))?;
            ready.native_events = true;
            return Ok(ready);
        }
        wake.wait(timeout)
    }
    pub(crate) fn has_pending_input(&self) -> bool {
        !self.events.queue.borrow().is_empty()
    }
    /// Set the Win32 window title text.
    pub fn set_title(&self, title: &str) -> Result<(), String> {
        let title = wide_title(title)?;
        // SAFETY: `self` owns the window, and `title` is a live, terminated text.
        if unsafe { SetWindowTextW(self.hwnd, title.as_ptr()) } == 0 {
            return Err(win_error("set viewport title"));
        }
        Ok(())
    }
    /// Read the current Win32 window title text.
    pub fn title(&self) -> Result<String, String> {
        // SAFETY: `self` owns the window until `Drop`, thus the handle is valid here.
        let len = unsafe { GetWindowTextLengthW(self.hwnd) };
        let mut title = vec![0; len as usize + 1];
        // SAFETY: `title` has `len + 1` writable units, which is the limit that the call gets.
        let copied = unsafe { GetWindowTextW(self.hwnd, title.as_mut_ptr(), len + 1) };
        String::from_utf16(&title[..copied as usize])
            .map_err(|err| format!("viewport title: {err}"))
    }
    /// Return any active platform text-input initialization diagnostic.
    pub fn text_input_issue(&self) -> Option<String> {
        None
    }
    pub(crate) fn clipboard(&self) -> WindowsClipboard {
        WindowsClipboard::new(self.hwnd, std::rc::Rc::downgrade(&self.events))
    }
    /// Stage an RGBA frame buffer and request an immediate Win32 repaint.
    pub fn present(&self, extent: [u32; 2], rgba: &[u8]) -> Result<(), String> {
        *self.events.frame.borrow_mut() = Some(pixels::WindowFrame::from_rgba(extent, rgba)?);
        // SAFETY: `self` owns the window, and a null rectangle means its full client area.
        unsafe {
            InvalidateRect(self.hwnd, ptr::null(), 0);
        }
        // SAFETY: `self` owns the window. The paint that this call starts reads the frame through a
        // shared borrow, and the mutable borrow above has ended.
        if unsafe { UpdateWindow(self.hwnd) } == 0 {
            return Err(win_error("present viewport window"));
        }
        Ok(())
    }
}

impl Drop for NativeWindow {
    fn drop(&mut self) {
        // SAFETY: `self` owns the window and is on its thread. `events` is dropped only after this
        // function, thus the messages that this call sends still find it.
        unsafe { DestroyWindow(self.hwnd) };
    }
}

impl WindowEvents {
    fn push(&self, event: ViewportEvent) {
        self.queue.borrow_mut().push_back(event);
    }

    fn observe_mapping(&self, hwnd: HWND) {
        // SAFETY: both calls only read the state of the window and permit a bad handle.
        let mapped = unsafe { IsWindowVisible(hwnd) != 0 && IsIconic(hwnd) == 0 };
        if self.mapped.replace(mapped) != mapped {
            self.push(ViewportEvent::Mapped(mapped));
        }
    }
}

/// # Safety
/// Only Windows may call this function, for a window of the class that `register_class` makes. The
/// user data of the window must be null or point to its live `WindowEvents`.
unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: `hwnd` is the window that gets this message, and the call only reads its user data.
    let state = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *const WindowEvents;
    // SAFETY: the user data is null before `bind_window`. After it, the events stay live until
    // `DestroyWindow` returns, and only shared borrows of them exist.
    if let Some(events) = unsafe { state.as_ref() }
        && let Some(result) = dispatch(events, hwnd, msg, wparam, lparam)
    {
        return result;
    }
    // SAFETY: these are the parameters that Windows gave for this message, without a change.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

fn ensure_dpi_awareness() {
    // Must happen before creating the first top-level window.
    static DPI_AWARENESS: std::sync::Once = std::sync::Once::new();
    // SAFETY: the constant is a valid context, and the call has no other condition.
    DPI_AWARENESS.call_once(|| unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    });
}

fn create_raw_window(title: &str, width: i32, height: i32, style: u32) -> Result<HWND, String> {
    let title = wide_title(title)?;
    let class = windows_sys::w!("OblikovatiViewport");
    // SAFETY: a null name means the module of this process.
    let instance = unsafe { GetModuleHandleW(ptr::null()) };
    register_class(instance, class)?;
    let r = window_rect(width, height, style)?;
    let hwnd = frame::create_window_ex((class, title.as_ptr(), style, &r, instance));
    if hwnd.is_null() {
        Err(win_error("create viewport window"))
    } else {
        Ok(hwnd)
    }
}

fn dispatch(
    events: &WindowEvents,
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> Option<LRESULT> {
    if events.custom_frame.get()
        && let Some(res) = dispatch_custom_frame(hwnd, msg, wparam, lparam)
    {
        return Some(res);
    }
    dispatch_window_message(events, hwnd, msg, wparam, lparam)
}

fn dispatch_window_message(
    events: &WindowEvents,
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> Option<LRESULT> {
    match msg {
        WM_CLOSE => events.push(ViewportEvent::CloseRequested),
        WM_DPICHANGED => handle_dpi_changed(events, hwnd, lparam),
        WM_GETMINMAXINFO => return Some(handle_min_max_info(hwnd, lparam)),
        WM_SIZE => handle_size(events, hwnd, wparam, lparam),
        WM_SETFOCUS | WM_KILLFOCUS | WM_PAINT | WM_ERASEBKGND | WM_SHOWWINDOW => {
            return dispatch_window_state(events, hwnd, msg);
        }
        _ => return input::dispatch(events, hwnd, msg, wparam, lparam),
    }
    Some(0)
}

fn dispatch_window_state(events: &WindowEvents, hwnd: HWND, msg: u32) -> Option<LRESULT> {
    match msg {
        WM_SETFOCUS => events.push(ViewportEvent::Focus(true)),
        WM_KILLFOCUS => handle_kill_focus(events),
        WM_PAINT => pixels::paint(hwnd, events.frame.borrow().as_ref()),
        WM_ERASEBKGND => return Some(1),
        WM_SHOWWINDOW => {
            events.observe_mapping(hwnd);
            return None;
        }
        _ => return None,
    }
    Some(0)
}

fn dispatch_custom_frame(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
    match msg {
        WM_NCCALCSIZE => Some(frame::handle_nc_calc_size(hwnd, wparam, lparam)),
        WM_NCHITTEST => Some(frame::handle_nc_hit_test(hwnd, lparam)),
        WM_NCACTIVATE => Some(frame::handle_nc_activate()),
        _ => None,
    }
}

fn handle_dpi_changed(events: &WindowEvents, hwnd: HWND, lparam: LPARAM) {
    frame::apply_dpi_rect(hwnd, lparam);
    let mut client = RECT::default();
    // SAFETY: `hwnd` is the window that gets this message, and `client` is a live, writable `RECT`.
    if unsafe { GetClientRect(hwnd, &mut client) } != 0 && client.right > 0 && client.bottom > 0 {
        events.push(ViewportEvent::Resized([
            client.right as u32,
            client.bottom as u32,
        ]));
    }
}

fn handle_min_max_info(hwnd: HWND, lparam: LPARAM) -> LRESULT {
    // SAFETY: `WM_GETMINMAXINFO` gives a pointer to a `MINMAXINFO` that only this call uses until
    // it returns; `as_mut` refuses a null pointer.
    if let Some(info) = unsafe { (lparam as *mut MINMAXINFO).as_mut() } {
        // SAFETY: `hwnd` is the window that gets this message.
        let dpi = unsafe { GetDpiForWindow(hwnd) };
        let [width, height] = crate::window_frame::least_window_pixels(dpi);
        info.ptMinTrackSize.x = width;
        info.ptMinTrackSize.y = height;
    }
    0
}

fn handle_kill_focus(events: &WindowEvents) {
    events.wheel.set(0);
    events.surrogate.set(None);
    events.push(ViewportEvent::Focus(false));
}

fn handle_size(events: &WindowEvents, hwnd: HWND, wparam: WPARAM, lparam: LPARAM) {
    events.observe_mapping(hwnd);
    let (width, height) = (lparam as u16 as u32, (lparam >> 16) as u16 as u32);
    if width != 0 && height != 0 && wparam != SIZE_MINIMIZED as usize {
        events.push(ViewportEvent::Resized([width, height]));
    }
}

fn register_class(
    instance: windows_sys::Win32::Foundation::HINSTANCE,
    class: *const u16,
) -> Result<(), String> {
    let window_class = WNDCLASSW {
        lpfnWndProc: Some(window_proc),
        hInstance: instance,
        // SAFETY: a null instance with `IDC_ARROW` means the shared cursor of the system.
        hCursor: unsafe { LoadCursorW(ptr::null_mut(), IDC_ARROW) },
        lpszClassName: class,
        ..WNDCLASSW::default()
    };
    // SAFETY: `window_class` is live during the call, and its name is a static, terminated text.
    if unsafe { RegisterClassW(&window_class) } == 0
        && std::io::Error::last_os_error().raw_os_error() != Some(1410)
    {
        return Err(win_error("register viewport window class"));
    }
    Ok(())
}

fn window_rect(width: i32, height: i32, style: u32) -> Result<RECT, String> {
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: width,
        bottom: height,
    };
    if style == STYLE {
        return Ok(rect);
    }
    // SAFETY: `rect` is a live, writable `RECT`, and the other parameters are numbers.
    if unsafe { AdjustWindowRectEx(&mut rect, style, 0, 0) } == 0 {
        return Err(win_error("size viewport window frame"));
    }
    Ok(rect)
}

fn physical_extent(extent: [u32; 2], dpi: u32) -> Result<[i32; 2], String> {
    valid_extent(extent)?;
    let physical = extent.map(|logical| (u64::from(logical) * u64::from(dpi) + 48) / 96);
    if physical
        .iter()
        .any(|value| *value == 0 || *value > i32::MAX as u64)
    {
        return Err(format!(
            "viewport extent {extent:?} at {dpi} DPI: expected positive 31-bit physical dimensions"
        ));
    }
    Ok(physical.map(|value| value as i32))
}

fn wide_title(title: &str) -> Result<Vec<u16>, String> {
    if title.contains('\0') {
        return Err("viewport title: expected no embedded NUL characters".into());
    }
    Ok(title.encode_utf16().chain([0]).collect())
}

fn win_error(operation: &str) -> String {
    format!("{operation}: {}", std::io::Error::last_os_error())
}

#[cfg(test)]
mod setup_tests;
