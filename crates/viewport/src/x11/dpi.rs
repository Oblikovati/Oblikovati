// SPDX-License-Identifier: GPL-2.0-only
//! User-configured display density from X resources or XSETTINGS.
use martensite_tkservice::aspect::AspectDisplayConnection;
use std::{cell::Cell, ptr, slice};
use x11_dl::xlib;

mod xsettings;

const BASE_DPI: f32 = 96.;
const MAX_RESOURCE_WORDS: std::ffi::c_long = 256 * 1024;

pub(super) struct DisplayScale {
    root: xlib::Window,
    manager: xlib::Atom,
    settings_selection: xlib::Atom,
    settings_property: xlib::Atom,
    settings_owner: Cell<xlib::Window>,
    scale: Cell<f32>,
}

impl DisplayScale {
    pub(super) fn watch(api: &xlib::Xlib, connection: &AspectDisplayConnection) -> Self {
        let display = connection.get_display_aspect() as *mut xlib::Display;
        // RESOURCE_MANAGER is the display-wide database on screen zero.
        // SAFETY: the native window retains this display until it is destroyed.
        let root = unsafe { (api.XRootWindow)(display, 0) };
        // SAFETY: the display remains live while the native window owns this watcher.
        let atom = |name: &std::ffi::CStr| unsafe { (api.XInternAtom)(display, name.as_ptr(), 0) };
        let state = Self {
            root,
            manager: atom(c"MANAGER"),
            settings_selection: atom(c"_XSETTINGS_S0"),
            settings_property: atom(c"_XSETTINGS_SETTINGS"),
            settings_owner: Cell::new(0),
            scale: Cell::new(1.),
        };
        watch_window(api, display, root);
        state.refresh(api, display);
        state
    }

    pub(super) fn get(&self) -> f32 {
        self.scale.get()
    }

    pub(super) fn handles(&self, event: &xlib::XEvent, display: *mut xlib::Display) -> bool {
        // SAFETY: each arm reads only the member identified by the event's type.
        unsafe {
            match event.get_type() {
                xlib::PropertyNotify => self.handles_property(event.property, display),
                xlib::ClientMessage => self.handles_client_message(event.client_message, display),
                xlib::DestroyNotify => {
                    let destroyed = event.destroy_window;
                    destroyed.display == display && destroyed.window == self.settings_owner.get()
                }
                _ => false,
            }
        }
    }

    fn handles_property(
        &self,
        property: xlib::XPropertyEvent,
        display: *mut xlib::Display,
    ) -> bool {
        property.display == display
            && ((property.window == self.root && property.atom == xlib::XA_RESOURCE_MANAGER)
                || (property.window == self.settings_owner.get()
                    && property.atom == self.settings_property))
    }

    fn handles_client_message(
        &self,
        message: xlib::XClientMessageEvent,
        display: *mut xlib::Display,
    ) -> bool {
        message.display == display
            && message.window == self.root
            && message.message_type == self.manager
            && message.format == 32
            && message.data.get_long(1) as xlib::Atom == self.settings_selection
    }

    pub(super) fn refresh(&self, api: &xlib::Xlib, display: *mut xlib::Display) -> bool {
        let resource = read_property(
            api,
            display,
            self.root,
            xlib::XA_RESOURCE_MANAGER,
            xlib::XA_STRING,
            |bytes| resource_dpi(&String::from_utf8_lossy(bytes)),
        );
        let dpi = resource.or_else(|| self.settings_dpi(api, display));
        let density = dpi.map_or(1., |dpi| (dpi / BASE_DPI).clamp(0.5, 4.));
        self.scale.replace(density) != density
    }

    fn settings_dpi(&self, api: &xlib::Xlib, display: *mut xlib::Display) -> Option<f32> {
        // Keep the manager window stable while finding, watching, and reading it.
        // SAFETY: this connection is live and the grab is released before returning.
        unsafe { (api.XGrabServer)(display) };
        let dpi = self.read_grabbed_settings_dpi(api, display);
        // SAFETY: release this connection's server grab and send the release promptly.
        unsafe {
            (api.XUngrabServer)(display);
            (api.XFlush)(display);
        }
        dpi
    }

    fn read_grabbed_settings_dpi(
        &self,
        api: &xlib::Xlib,
        display: *mut xlib::Display,
    ) -> Option<f32> {
        // SAFETY: the selection atom was interned on the live display.
        let owner = unsafe { (api.XGetSelectionOwner)(display, self.settings_selection) };
        let previous = self.settings_owner.replace(owner);
        if owner == 0 {
            return None;
        }
        if owner != previous {
            watch_window(api, display, owner);
        }
        let prop = self.settings_property;
        read_property(api, display, owner, prop, prop, xsettings::dpi)
    }
}

fn watch_window(api: &xlib::Xlib, display: *mut xlib::Display, window: xlib::Window) {
    let mut attributes = std::mem::MaybeUninit::<xlib::XWindowAttributes>::uninit();
    // SAFETY: the root is permanent and the settings owner is watched under a server grab.
    unsafe {
        if (api.XGetWindowAttributes)(display, window, attributes.as_mut_ptr()) != 0 {
            let mask = attributes.assume_init().your_event_mask
                | xlib::PropertyChangeMask
                | xlib::StructureNotifyMask;
            (api.XSelectInput)(display, window, mask);
        }
    }
}

fn read_property<T>(
    api: &xlib::Xlib,
    display: *mut xlib::Display,
    window: xlib::Window,
    property: xlib::Atom,
    expected_type: xlib::Atom,
    read: impl FnOnce(&[u8]) -> Option<T>,
) -> Option<T> {
    let raw = fetch_raw_property(api, display, window, property, expected_type)?;
    // SAFETY: Xlib returned count bytes for this 8-bit property.
    let result = raw
        .is_valid_bytes(expected_type)
        .then(|| read(unsafe { slice::from_raw_parts(raw.data, raw.count) }))
        .flatten();
    // SAFETY: XGetWindowProperty allocated this non-null result.
    unsafe { (api.XFree)(raw.data.cast()) };
    result
}

struct RawProperty {
    status: i32,
    kind: xlib::Atom,
    format: i32,
    count: usize,
    remaining: std::ffi::c_ulong,
    data: *mut u8,
}

impl RawProperty {
    fn empty() -> Self {
        Self {
            status: 0,
            kind: 0,
            format: 0,
            count: 0,
            remaining: 0,
            data: ptr::null_mut(),
        }
    }

    fn is_valid_bytes(&self, expected_type: xlib::Atom) -> bool {
        self.status == i32::from(xlib::Success)
            && self.kind == expected_type
            && self.format == 8
            && self.remaining == 0
    }
}

fn fetch_raw_property(
    api: &xlib::Xlib,
    display: *mut xlib::Display,
    window: xlib::Window,
    property: xlib::Atom,
    expected_type: xlib::Atom,
) -> Option<RawProperty> {
    let mut raw = RawProperty::empty();
    let mut count = 0;
    let target = (display, window, property, expected_type);
    raw.status = query_x_property(api, target, (&mut raw, &mut count));
    raw.count = count as usize;
    (!raw.data.is_null()).then_some(raw)
}

type PropertyTarget = (*mut xlib::Display, xlib::Window, xlib::Atom, xlib::Atom);
type PropertyOut<'a> = (&'a mut RawProperty, &'a mut std::ffi::c_ulong);

fn query_x_property(api: &xlib::Xlib, t: PropertyTarget, out: PropertyOut<'_>) -> i32 {
    // SAFETY: output slots are writable and the caller keeps the display and window live.
    unsafe {
        (api.XGetWindowProperty)(
            t.0,
            t.1,
            t.2,
            0,
            MAX_RESOURCE_WORDS,
            0,
            t.3,
            &mut out.0.kind,
            &mut out.0.format,
            out.1,
            &mut out.0.remaining,
            &mut out.0.data,
        )
    }
}

fn resource_dpi(resource: &str) -> Option<f32> {
    resource
        .lines()
        .filter_map(|row| row.split_once(':'))
        .rfind(|(key, _)| key.trim() == "Xft.dpi")
        .and_then(|(_, value)| value.trim().trim_end_matches('\0').parse::<f32>().ok())
        .filter(|dpi| dpi.is_finite() && *dpi > 0.)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_the_desktop_dpi_and_defaults_on_absent_or_invalid_values() {
        assert_eq!(resource_dpi("Xft.dpi:\t144\n"), Some(144.));
        assert_eq!(resource_dpi("Xft.dpi: 96\nXft.dpi: 192\0"), Some(192.));
        assert_eq!(resource_dpi("Xft.dpi: 120.5"), Some(120.5));
        for resource in [
            "",
            "Xft.dpi: 0",
            "Xft.dpi: -96",
            "Xft.dpi: inf",
            "Xft.dpi: NaN",
        ] {
            assert_eq!(resource_dpi(resource), None);
        }
    }
}
