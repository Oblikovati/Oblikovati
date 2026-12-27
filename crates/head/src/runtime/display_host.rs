// SPDX-License-Identifier: GPL-2.0-only
//! `DisplayHost`: thin composition over `WorkspaceHost` adding viewport capture & input wire methods
//! (`METHOD_VIEWPORT_CAPTURE*`, click, key, scroll, diagnostics) with zero kernel or legacy owner deps.

use crate::{NativeWindowCaptureFiles, WindowCaptureFiles};
use oblikovati_api::{Error, client::Caller, wire::*};
use oblikovati_foundation::GuidSource;
use oblikovati_viewport::{
    ViewportButton, ViewportCapture, ViewportEvent, ViewportInput, ViewportKey, ViewportModifiers,
    ViewportPhysicalKey,
};
use oblikovati_workspace::{
    DocumentFiles, Workspace, WorkspaceHost, decode_wire_arguments, encode_wire_reply,
};
use std::{cell::RefCell, collections::BTreeSet, path::PathBuf};

/// Desktop viewport wire methods layered on top of [`WorkspaceHost`].
pub const DISPLAY_WIRE_METHODS: &[&str] = &[
    METHOD_VIEWPORT_CAPTURE,
    METHOD_VIEWPORT_CAPTURE_WINDOW,
    METHOD_VIEWPORT_CLICK,
    METHOD_VIEWPORT_KEY,
    METHOD_VIEWPORT_SCROLL,
    METHOD_VIEWPORT_SET_NORMAL_DEBUG,
    METHOD_VIEWPORT_SET_MESH_COLORS,
    // `DesktopRuntime` answers the picks itself, because only it has the camera and the clicks.
    METHOD_INTERACTION_BEGIN_PICK,
    METHOD_INTERACTION_CANCEL_PICK,
];

/// Display callbacks supplied by [`super::DesktopRuntime`] or a native viewport window.
pub trait DisplaySurface {
    fn capture_framebuffer(&mut self) -> Result<ViewportCapture, String>;
    /// Pixel bounds `[left, top, right, bottom]` of the 3D view within the captured window (#4443).
    fn viewport_area(&self) -> Option<[u32; 4]> {
        None
    }
    fn push_event(&mut self, event: ViewportEvent);
    fn set_normal_debug(&mut self, on: bool);
    fn set_mesh_colors(&mut self, on: bool, per_triangle: bool);

    /// Optional live updater dispatch for `application.*Update*` wire methods (`#4315`).
    fn handle_updater_wire(
        &mut self,
        _method: &str,
        _request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        None
    }
}

/// Complete desktop wire host composing [`WorkspaceHost`] with viewport capture & input methods.
pub struct DisplayHost<'a, F: DocumentFiles, S: DisplaySurface> {
    workspace: RefCell<&'a mut Workspace<F>>,
    guids: RefCell<&'a mut dyn GuidSource>,
    surface: RefCell<&'a mut S>,
    version: &'a str,
}

impl<'a, F: DocumentFiles, S: DisplaySurface> DisplayHost<'a, F, S> {
    /// Construct a [`DisplayHost`] composing [`WorkspaceHost`] and `surface`.
    pub fn new(
        workspace: &'a mut Workspace<F>,
        guids: &'a mut dyn GuidSource,
        surface: &'a mut S,
        version: &'a str,
    ) -> Self {
        Self {
            workspace: RefCell::new(workspace),
            guids: RefCell::new(guids),
            surface: RefCell::new(surface),
            version,
        }
    }

    /// Return the full deterministic wire inventory (all [`WorkspaceHost`] + [`DISPLAY_WIRE_METHODS`]).
    pub fn supported_methods() -> Vec<String> {
        let mut set: BTreeSet<String> = WorkspaceHost::<F>::supported_methods()
            .into_iter()
            .collect();
        for &method in DISPLAY_WIRE_METHODS {
            set.insert(method.to_owned());
        }
        set.into_iter().collect()
    }

    fn dispatch(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        if let Some(reply) = self.try_display_method(method, request) {
            return reply;
        }
        let mut ws = self.workspace.borrow_mut();
        let mut guids = self.guids.borrow_mut();
        let host = WorkspaceHost::new(&mut ws, *guids, self.version);
        host.call(method, request)
    }

    fn try_display_method(&self, method: &str, bytes: &[u8]) -> Option<Result<Vec<u8>, Error>> {
        let mut surface = self.surface.borrow_mut();
        if let Some(reply) = surface.handle_updater_wire(method, bytes) {
            return Some(reply);
        }
        let result = match method {
            METHOD_VIEWPORT_CAPTURE => capture(*surface, method, bytes),
            METHOD_VIEWPORT_CAPTURE_WINDOW => capture_window(*surface, method, bytes),
            METHOD_VIEWPORT_CLICK => click(*surface, method, bytes),
            METHOD_VIEWPORT_KEY => key(*surface, method, bytes),
            METHOD_VIEWPORT_SCROLL => scroll(*surface, method, bytes),
            METHOD_VIEWPORT_SET_NORMAL_DEBUG => normal_debug(*surface, method, bytes),
            METHOD_VIEWPORT_SET_MESH_COLORS => mesh_colors(*surface, method, bytes),
            _ => return None,
        };
        Some(result)
    }
}

impl<F: DocumentFiles, S: DisplaySurface> Caller for DisplayHost<'_, F, S> {
    fn call(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        self.dispatch(method, request)
    }
}

fn capture<S: DisplaySurface>(
    surface: &mut S,
    method: &str,
    bytes: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: CaptureViewportArgs = decode_wire_arguments(method, bytes)?;
    let path = capture_path(&args.path, "viewport")?;
    let cap = capture_viewport_pixels(surface)?;
    NativeWindowCaptureFiles
        .write_capture(&path, &cap)
        .map_err(Error)?;
    encode_wire_reply(&CaptureViewportResult {
        path: path.to_string_lossy().into_owned(),
        width: i64::from(cap.extent[0]),
        height: i64::from(cap.extent[1]),
    })
}

fn capture_viewport_pixels<S: DisplaySurface>(surface: &mut S) -> Result<ViewportCapture, Error> {
    let full = surface.capture_framebuffer().map_err(Error)?;
    Ok(surface
        .viewport_area()
        .and_then(|area| crop_capture(&full, area))
        .unwrap_or(full))
}

fn crop_capture(full: &ViewportCapture, area: [u32; 4]) -> Option<ViewportCapture> {
    let [fw, fh] = full.extent;
    let [left, top] = [area[0].min(fw), area[1].min(fh)];
    let [right, bottom] = [area[2].min(fw), area[3].min(fh)];
    if right <= left || bottom <= top || full.rgba.len() < (fw as usize) * (fh as usize) * 4 {
        return None;
    }
    let (w, h) = (right - left, bottom - top);
    let mut rgba = Vec::with_capacity((w as usize) * (h as usize) * 4);
    for y in top..bottom {
        let start = ((y * fw + left) as usize) * 4;
        rgba.extend_from_slice(&full.rgba[start..start + (w as usize) * 4]);
    }
    Some(ViewportCapture {
        extent: [w, h],
        rgba,
        ..*full
    })
}

fn capture_window<S: DisplaySurface>(
    surface: &mut S,
    method: &str,
    bytes: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: CaptureWindowArgs = decode_wire_arguments(method, bytes)?;
    let path = capture_path(&args.path, "window")?;
    let cap = surface.capture_framebuffer().map_err(Error)?;
    NativeWindowCaptureFiles
        .write_capture(&path, &cap)
        .map_err(Error)?;
    encode_wire_reply(&CaptureWindowResult {
        path: path.to_string_lossy().into_owned(),
        width: i64::from(cap.extent[0]),
        height: i64::from(cap.extent[1]),
    })
}

fn normal_debug<S: DisplaySurface>(
    surface: &mut S,
    method: &str,
    bytes: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: SetNormalDebugArgs = decode_wire_arguments(method, bytes)?;
    surface.set_normal_debug(args.on);
    encode_wire_reply(&NormalDebugResult { on: args.on })
}

fn mesh_colors<S: DisplaySurface>(
    surface: &mut S,
    method: &str,
    bytes: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: SetMeshColorsArgs = decode_wire_arguments(method, bytes)?;
    surface.set_mesh_colors(args.on, args.per_triangle);
    encode_wire_reply(&MeshColorsResult {
        on: args.on,
        per_triangle: args.per_triangle,
    })
}

fn click<S: DisplaySurface>(surface: &mut S, method: &str, bytes: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ClickViewportArgs = decode_wire_arguments(method, bytes)?;
    let position = [rounded_i32(args.x, "x")?, rounded_i32(args.y, "y")?];
    let button = parse_viewport_button(&args.button)?;
    let modifiers = ViewportModifiers {
        shift: args.shift,
        control: args.ctrl,
        alt: args.alt,
        super_key: false,
    };
    push_click_events(surface, button, position, modifiers);
    encode_wire_reply(&ClickViewportResult {
        x: args.x,
        y: args.y,
        ..Default::default()
    })
}

fn push_click_events<S: DisplaySurface>(
    surface: &mut S,
    button: ViewportButton,
    position: [i32; 2],
    modifiers: ViewportModifiers,
) {
    for pressed in [true, false] {
        let input = ViewportInput::Button {
            button,
            pressed,
            position,
            modifiers,
        };
        surface.push_event(ViewportEvent::Input(input));
    }
}

fn parse_viewport_button(raw: &str) -> Result<ViewportButton, Error> {
    match raw {
        "" | "left" => Ok(ViewportButton::Left),
        "middle" => Ok(ViewportButton::Middle),
        "right" => Ok(ViewportButton::Right),
        other => Err(Error(format!(
            "viewport button {other:?}: expected left, middle, or right"
        ))),
    }
}

fn key<S: DisplaySurface>(surface: &mut S, method: &str, bytes: &[u8]) -> Result<Vec<u8>, Error> {
    let args: PressKeyArgs = decode_wire_arguments(method, bytes)?;
    let modifiers = ViewportModifiers {
        shift: args.shift,
        control: args.ctrl || args.key.starts_with("Ctrl+"),
        alt: args.alt,
        super_key: false,
    };
    push_key_events(surface, &args.key, modifiers)?;
    encode_wire_reply(&PressKeyResult::default())
}

fn push_key_events<S: DisplaySurface>(
    surface: &mut S,
    raw_key: &str,
    modifiers: ViewportModifiers,
) -> Result<(), Error> {
    if let Some(key) = named_physical_key(raw_key) {
        push_physical_key(surface, key, modifiers);
        return Ok(());
    }
    if !modifiers.control
        && !modifiers.alt
        && raw_key.chars().count() == 1
        && let Some(ch) = raw_key.chars().next().filter(|c| !c.is_control())
    {
        surface.push_event(ViewportEvent::Input(ViewportInput::Text(ch)));
        return Ok(());
    }
    Err(Error(format!(
        "viewport key {raw_key:?}: expected a supported named key or printable character"
    )))
}

fn push_physical_key<S: DisplaySurface>(
    surface: &mut S,
    key: ViewportPhysicalKey,
    modifiers: ViewportModifiers,
) {
    let command = (key == ViewportPhysicalKey::Escape).then_some(ViewportKey::Cancel);
    for pressed in [true, false] {
        let input = ViewportInput::PhysicalKey {
            key,
            layout_key: key,
            command,
            pressed,
            modifiers,
        };
        surface.push_event(ViewportEvent::Input(input));
    }
}

fn scroll<S: DisplaySurface>(
    surface: &mut S,
    method: &str,
    bytes: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: ScrollViewportArgs = decode_wire_arguments(method, bytes)?;
    let position = [rounded_i32(args.x, "x")?, rounded_i32(args.y, "y")?];
    let notches = rounded_i32(args.dy, "dy")?;
    surface.push_event(ViewportEvent::Input(ViewportInput::Wheel {
        notches,
        position,
    }));
    encode_wire_reply(&ScrollViewportResult::default())
}

const NAMED_KEYS: &[(&str, ViewportPhysicalKey)] = &[
    ("Escape", ViewportPhysicalKey::Escape),
    ("Enter", ViewportPhysicalKey::Enter),
    ("Tab", ViewportPhysicalKey::Tab),
    ("Space", ViewportPhysicalKey::Space),
    ("Backspace", ViewportPhysicalKey::Backspace),
    ("Delete", ViewportPhysicalKey::Delete),
    ("Home", ViewportPhysicalKey::Home),
    ("End", ViewportPhysicalKey::End),
    ("Left", ViewportPhysicalKey::LeftArrow),
    ("Right", ViewportPhysicalKey::RightArrow),
    ("Up", ViewportPhysicalKey::UpArrow),
    ("Down", ViewportPhysicalKey::DownArrow),
    ("Ctrl+S", ViewportPhysicalKey::S),
    ("S", ViewportPhysicalKey::S),
    ("s", ViewportPhysicalKey::S),
    ("Ctrl+Z", ViewportPhysicalKey::Z),
    ("Z", ViewportPhysicalKey::Z),
    ("z", ViewportPhysicalKey::Z),
    ("Ctrl+Y", ViewportPhysicalKey::Y),
    ("Y", ViewportPhysicalKey::Y),
    ("y", ViewportPhysicalKey::Y),
];

fn named_physical_key(raw: &str) -> Option<ViewportPhysicalKey> {
    NAMED_KEYS.iter().find(|&&(k, _)| k == raw).map(|&(_, v)| v)
}

fn capture_path(value: &str, kind: &str) -> Result<PathBuf, Error> {
    if value.is_empty() {
        return Ok(std::env::temp_dir().join(format!("oblikovati-{kind}.png")));
    }
    if value.ends_with(".png") {
        return Ok(PathBuf::from(value));
    }
    Err(Error(format!(
        "viewport capture path {value:?}: expected a .png path"
    )))
}

fn rounded_i32(value: f64, label: &str) -> Result<i32, Error> {
    if value.is_finite() && value.round() >= i32::MIN as f64 && value.round() <= i32::MAX as f64 {
        return Ok(value.round() as i32);
    }
    Err(Error(format!(
        "viewport {label} {value:?}: expected a finite 32-bit pixel value"
    )))
}
