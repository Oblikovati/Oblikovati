// SPDX-License-Identifier: GPL-2.0-only
use crate::{ViewportEvent, types::valid_extent};
mod dpi;
pub(crate) mod input;
mod keyboard;
mod keyboard_map;
pub(crate) mod layout;
mod pixels;
mod text;
mod text_channel;
mod title_publication;
mod window_frame;
use martensite_tkernel::standard::Handle;
use martensite_tkservice::{
    aspect::{AspectDisplayConnection, AspectWindow, AspectXAtom},
    xw::XwWindow,
};
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::{
    ffi::{CStr, CString},
    rc::Rc,
    sync::{Arc, OnceLock},
    time::{Duration, Instant},
};
use title_publication::TitlePublication;
use x11_dl::xlib;
pub(crate) struct NativeX11 {
    api: Arc<xlib::Xlib>,
    input_locale: Result<(), String>,
}
#[derive(Clone)]
struct InitializedXlib {
    api: Arc<xlib::Xlib>,
    input_locale: Result<(), String>,
}
impl NativeX11 {
    /// Load Xlib with thread support initialized and return a shared handle.
    pub fn open() -> Result<Rc<Self>, String> {
        // Runtime creation precedes all application X11 connections and add-in activation.
        // Keep the initialized library loaded: XInitThreads state belongs to that library.
        static API: OnceLock<Result<InitializedXlib, String>> = OnceLock::new();
        let initialized = API.get_or_init(load_threaded_xlib).clone()?;
        Ok(Rc::new(Self {
            api: initialized.api,
            input_locale: initialized.input_locale,
        }))
    }
}
fn load_threaded_xlib() -> Result<InitializedXlib, String> {
    let api = xlib::Xlib::open()
        .map_err(|cause| format!("X11 runtime: expected loadable Xlib: {cause}"))?;
    // Xlib's thread contract: https://www.x.org/releases/current/doc/libX11/libX11/libX11.html
    require_threaded_xlib(unsafe { (api.XInitThreads)() })?;
    let input_locale = text::configure_input_locale(&api);
    Ok(InitializedXlib {
        api: Arc::new(api),
        input_locale,
    })
}
fn require_threaded_xlib(status: i32) -> Result<(), String> {
    if status == 0 {
        return Err(format!(
            "XInitThreads returned {status}: expected thread-safe Xlib initialization"
        ));
    }
    Ok(())
}
pub(crate) struct NativeWindow {
    keyboard: keyboard::NativeKeyboard,
    copied_input: RefCell<VecDeque<ViewportEvent>>,
    pub window: Handle<XwWindow>,
    display: Handle<AspectDisplayConnection>,
    x11: Rc<NativeX11>,
    capture: RefCell<Option<pixels::NativePixelReader>>,
    maximized: Cell<bool>,
    frame_cursor: Cell<u32>,
    /// The last button press on the screen, where a drag of the window or an edge starts.
    frame_press: Cell<[i32; 2]>,
    frame_extent: Cell<[i32; 2]>,
    state_atom: xlib::Atom,
    display_scale: dpi::DisplayScale,
    published_title: TitlePublication,
}
impl NativeWindow {
    /// Create and map a new X11 viewport window on the default display connection.
    pub fn create(
        x11: Rc<NativeX11>,
        title: &str,
        extent: [u32; 2],
        system_frame: bool,
    ) -> Result<Self, String> {
        valid_extent(extent)?;
        validate_title(title)?;
        // The desktop session can advertise Wayland even when this host owns Xlib windows.
        let display =
            Handle::new(AspectDisplayConnection::new_x11().map_err(|error| error.to_string())?);
        Self::create_with_display(x11, display, title, extent, system_frame)
    }
    pub(super) fn create_with_display(
        x11: Rc<NativeX11>,
        display: Handle<AspectDisplayConnection>,
        title: &str,
        extent: [u32; 2],
        system_frame: bool,
    ) -> Result<Self, String> {
        let [width, height] = valid_extent(extent)?;
        validate_title(title)?;
        let window = Handle::new(
            XwWindow::create(&display, title, 100, 100, width, height)
                .map_err(|error| error.to_string())?,
        );
        let result = Self::assemble(x11, display, window, [width, height])?;
        if !system_frame {
            result.set_application_frame()?;
        }
        result.activate_window()?;
        Ok(result)
    }
    fn assemble(
        x11: Rc<NativeX11>,
        display: Handle<AspectDisplayConnection>,
        window: Handle<XwWindow>,
        extent: [i32; 2],
    ) -> Result<Self, String> {
        let raw_display = display.get_display_aspect() as *mut xlib::Display;
        let state_atom =
            unsafe { (x11.api.XInternAtom)(raw_display, c"_NET_WM_STATE".as_ptr(), 0) };
        let display_scale = dpi::DisplayScale::watch(&x11.api, &display);
        let keyboard =
            keyboard::NativeKeyboard::open(x11.clone(), display.clone(), window.native_handle())?;
        Ok(Self {
            keyboard,
            copied_input: RefCell::new(VecDeque::new()),
            capture: RefCell::new(None),
            maximized: Cell::new(false),
            frame_cursor: Cell::new(0),
            frame_press: Cell::new([0; 2]),
            frame_extent: Cell::new(extent),
            state_atom,
            display_scale,
            published_title: TitlePublication::default(),
            window,
            display,
            x11,
        })
    }
    fn activate_window(&self) -> Result<(), String> {
        self.configure_events()?;
        self.mapped(true)?;
        self.window.do_resize();
        let (width, height) = self.window.size();
        self.frame_extent.set([width, height]);
        Ok(())
    }
    pub(super) fn text_input_issue(&self) -> Option<String> {
        self.keyboard.text_input_issue()
    }
    fn pointer(&self) -> *mut xlib::Display {
        self.display.get_display_aspect() as *mut xlib::Display
    }
    fn configure_events(&self) -> Result<(), String> {
        let mut atom = self
            .display
            .get_atom(AspectXAtom::DeleteWindow)
            .map_err(|error| error.to_string())?;
        // The connection/window handles stay owned until view removal; no raw handle escapes.
        unsafe {
            (self.x11.api.XSetWMProtocols)(
                self.pointer(),
                self.window.native_handle(),
                &mut atom,
                1,
            );
        }
        self.select_events();
        Ok(())
    }
    fn select_events(&self) {
        unsafe {
            (self.x11.api.XSelectInput)(
                self.pointer(),
                self.window.native_handle(),
                xlib::ExposureMask
                    | xlib::StructureNotifyMask
                    | xlib::FocusChangeMask
                    | xlib::ButtonPressMask
                    | xlib::ButtonReleaseMask
                    | xlib::PointerMotionMask
                    | xlib::PropertyChangeMask
                    | xlib::KeyPressMask
                    | xlib::KeyReleaseMask,
            );
        }
    }
    pub(crate) fn backing_scale(&self) -> f32 {
        self.display_scale.get()
    }
    /// Flush the X11 request queue and wait for server processing.
    pub fn sync(&self) {
        unsafe {
            (self.x11.api.XSync)(self.pointer(), 0);
        }
    }
    /// Resize the X11 window to `extent` and synchronize the kernel window state.
    pub fn resize(&self, extent: [u32; 2]) -> Result<(), String> {
        valid_extent(extent)?;
        unsafe {
            (self.x11.api.XResizeWindow)(
                self.pointer(),
                self.window.native_handle(),
                extent[0],
                extent[1],
            );
        }
        self.sync();
        self.window.do_resize();
        Ok(())
    }
    /// Return whether the X11 window is currently mapped.
    pub fn is_mapped(&self) -> bool {
        self.window.is_mapped()
    }
    /// Map or unmap the X11 window and wait until the server reflects the state.
    pub fn mapped(&self, mapped: bool) -> Result<(), String> {
        if mapped {
            self.window.map();
        } else {
            unsafe {
                (self.x11.api.XUnmapWindow)(self.pointer(), self.window.native_handle());
            }
        }
        self.sync();
        self.await_mapping(mapped)
    }
    fn await_mapping(&self, mapped: bool) -> Result<(), String> {
        let deadline = Instant::now() + Duration::from_secs(3);
        while self.window.is_mapped() != mapped {
            if Instant::now() >= deadline {
                return Err(format!(
                    "native window {} mapping: expected mapped={mapped} within three seconds",
                    self.window.native_handle()
                ));
            }
            std::thread::sleep(Duration::from_millis(5));
            self.sync();
        }
        Ok(())
    }
    pub(crate) fn has_pending_input(&self) -> bool {
        !self.copied_input.borrow().is_empty()
            || unsafe { (self.x11.api.XPending)(self.pointer()) } != 0
    }
    pub(crate) fn connection_descriptor(&self) -> Result<rustix::fd::BorrowedFd<'_>, String> {
        let descriptor = unsafe { (self.x11.api.XConnectionNumber)(self.pointer()) };
        if descriptor < 0 {
            return Err(format!(
                "X11 descriptor {descriptor}: expected a live connection"
            ));
        }
        // The borrowed connection stays owned by this native target throughout the wait.
        Ok(unsafe { rustix::fd::BorrowedFd::borrow_raw(descriptor) })
    }
    /// Drain up to `limit` pending X11 events translated into viewport events.
    pub fn poll(&self, limit: usize) -> Result<Vec<ViewportEvent>, String> {
        let mut events = Vec::new();
        for _ in 0..limit {
            if let Some(event) = self.copied_input.borrow_mut().pop_front() {
                events.push(event);
                continue;
            }
            if unsafe { (self.x11.api.XPending)(self.pointer()) } == 0 {
                break;
            }
            let mut event = std::mem::MaybeUninit::<xlib::XEvent>::uninit();
            unsafe {
                (self.x11.api.XNextEvent)(self.pointer(), event.as_mut_ptr());
            }
            self.copied_input
                .borrow_mut()
                .extend(self.copy_event(unsafe { event.assume_init() })?);
        }
        Ok(events)
    }
    fn translate(&self, event: xlib::XEvent) -> Option<ViewportEvent> {
        if unsafe { event.any.window } != self.window.native_handle() {
            return None;
        }
        match event.get_type() {
            xlib::Expose => Some(ViewportEvent::Expose),
            xlib::PropertyNotify if unsafe { event.property.atom } == self.state_atom => {
                Some(ViewportEvent::Expose)
            }
            xlib::FocusIn | xlib::FocusOut => {
                Some(ViewportEvent::Focus(event.get_type() == xlib::FocusIn))
            }
            xlib::ConfigureNotify => self.resize_event(unsafe { event.configure }),
            xlib::MapNotify | xlib::UnmapNotify => {
                Some(ViewportEvent::Mapped(event.get_type() == xlib::MapNotify))
            }
            xlib::ClientMessage => self.close_event(event),
            _ => input::translate_native_pointer(self.pointer(), event).map(ViewportEvent::Input),
        }
    }
    fn resize_event(&self, event: xlib::XConfigureEvent) -> Option<ViewportEvent> {
        if event.window != self.window.native_handle() || event.width <= 0 || event.height <= 0 {
            return None;
        }
        // Keep the kernel's fallback rectangle current at actual configure boundaries.
        self.window.do_resize();
        self.frame_extent.set([event.width, event.height]);
        Some(ViewportEvent::Resized([
            event.width as u32,
            event.height as u32,
        ]))
    }
    fn close_event(&self, event: xlib::XEvent) -> Option<ViewportEvent> {
        let atom = self.display.get_atom(AspectXAtom::DeleteWindow).ok()?;
        let message = unsafe { event.client_message };
        let protocols =
            unsafe { (self.x11.api.XInternAtom)(self.pointer(), c"WM_PROTOCOLS".as_ptr(), 0) };
        (message.format == 32
            && message.message_type == protocols
            && message.data.get_long(0) as u64 == atom)
            .then_some(ViewportEvent::CloseRequested)
    }
    /// Read back the current RGBA pixels of the X11 window drawable.
    pub fn pixels(&self) -> Result<Vec<u8>, String> {
        let mut capture = self.capture.borrow_mut();
        if capture.is_none() {
            *capture = Some(pixels::NativePixelReader::open_checked_capture(
                &self.capture_display_name()?,
            )?);
        }
        capture
            .as_ref()
            .expect("initialized checked image reader")
            .read_drawable_rgba(self.window.native_handle())
    }
    fn capture_display_name(&self) -> Result<String, String> {
        // XDisplayString reads the owned connection's client metadata, not another native resource.
        let name = unsafe { (self.x11.api.XDisplayString)(self.pointer()) };
        if name.is_null() {
            return Err("native capture display pointer 0: expected an owned display name".into());
        }
        let name = unsafe { CStr::from_ptr(name) };
        name.to_str().map(str::to_owned).map_err(|cause| {
            format!(
                "native capture display bytes {:?}: expected a UTF-8 display name: {cause}",
                name.to_bytes()
            )
        })
    }
}
fn color_channel(value: u64, mask: u64) -> u8 {
    if mask == 0 {
        return 0;
    }
    let shift = mask.trailing_zeros();
    let maximum = mask >> shift;
    (u128::from((value & mask) >> shift) * 255 / u128::from(maximum)) as u8
}

fn rgba_buffer(width: i32, height: i32) -> Result<Vec<u8>, String> {
    let extent = [width as u32, height as u32];
    valid_extent(extent)?;
    let capacity = (width as usize)
        .checked_mul(height as usize)
        .and_then(|count| count.checked_mul(4))
        .ok_or_else(|| {
            format!("native capture {extent:?}: expected representable RGBA byte count")
        })?;
    let mut rgba = Vec::new();
    rgba.try_reserve_exact(capacity).map_err(|error| {
        format!("native capture {extent:?}: expected allocatable RGBA bytes: {error}")
    })?;
    Ok(rgba)
}

fn validate_masks(masks: [u64; 3]) -> Result<(), String> {
    let invalid = masks.iter().any(|mask| {
        let bits = mask >> mask.trailing_zeros().min(63);
        *mask == 0 || bits & bits.wrapping_add(1) != 0
    });
    let [red, green, blue] = masks;
    if invalid || red & green != 0 || red & blue != 0 || green & blue != 0 {
        return Err(format!(
            "native image RGB masks {masks:?}: expected nonzero contiguous disjoint channels"
        ));
    }
    Ok(())
}

pub(crate) fn validate_title(title: &str) -> Result<(), String> {
    if title.is_empty() || title.contains('\0') {
        return Err(format!(
            "viewport title {title:?}: expected nonempty NUL-free text"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod capture_tests;
#[cfg(test)]
#[path = "x11/private_server_tests.rs"]
pub(crate) mod private_server;
#[cfg(test)]
mod tests;

impl NativeWindow {
    /// Store a new title on the X11 window.
    pub fn set_title(&self, title: &str) -> Result<(), String> {
        let window = self.title_target()?;
        self.store_title(window, title)
    }
    pub(crate) fn publish_owned_title(&self, title: &str) -> Result<(), String> {
        let window = self.title_target()?;
        if self.published_title.contains(window, title) {
            return Ok(());
        }
        self.store_title(window, title)
    }
    fn title_target(&self) -> Result<xlib::Window, String> {
        let native = self
            .window
            .get()
            .ok_or("X11 title target: expected a bound native window")?;
        let window = native.native_handle() as xlib::Window;
        let live_display = self
            .display
            .get()
            .is_some_and(|display| display.get_display_aspect() != 0);
        if window == 0 || !live_display || native.native_window_closure().is_some() {
            return Err(format!(
                "X11 title target {window}: expected a live native window and display"
            ));
        }
        Ok(window)
    }
    fn store_title(&self, window: xlib::Window, title: &str) -> Result<(), String> {
        self.published_title.store(window, title, || {
            validate_title(title)?;
            let name = CString::new(title).map_err(|cause| {
                format!("viewport title {title:?}: expected NUL-free text: {cause}")
            })?;
            unsafe {
                (self.x11.api.XStoreName)(self.pointer(), window, name.as_ptr());
                (self.x11.api.XFlush)(self.pointer());
            }
            Ok(())
        })
    }
    /// Read the current title stored on the X11 window.
    pub fn title(&self) -> Result<String, String> {
        let pointer = self.title_pointer()?;
        let bytes = unsafe { CStr::from_ptr(pointer) }.to_bytes().to_vec();
        unsafe {
            (self.x11.api.XFree)(pointer.cast());
        }
        String::from_utf8(bytes).map_err(|cause| {
            format!(
                "native title bytes {:?}: expected UTF-8 text: {cause}",
                cause.as_bytes()
            )
        })
    }
    fn title_pointer(&self) -> Result<*mut std::ffi::c_char, String> {
        let mut pointer = std::ptr::null_mut();
        let found = unsafe {
            (self.x11.api.XFetchName)(
                self.pointer(),
                self.window.native_handle() as xlib::Window,
                &mut pointer,
            )
        };
        if found == 0 || pointer.is_null() {
            return Err("native title is absent: expected a stored window name".into());
        }
        Ok(pointer)
    }
}
