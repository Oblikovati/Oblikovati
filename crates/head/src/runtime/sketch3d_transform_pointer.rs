// SPDX-License-Identifier: GPL-2.0-only
//! The pointer in 3D Transform: it selects geometry and references, and it drags the handles of
//! the triad. The pixels of the triad for the window also come from here (#4430).

use super::super::super::super::DesktopRuntime;
use super::{
    HandleDrag, KIND, Step, VALUE_PROMPT, stepped_value,
    triad::{TriadFrame, TriadHandle, TriadMotion, pixels_to_path},
};
use oblikovati_command_core::SelectorKind;
use oblikovati_gui::declarative::sketch3d_panels::transform_bar::{
    GuiTransformBar, GuiTransformHandle,
};
use oblikovati_viewport::{ViewportButton, ViewportInput};
use oblikovati_workspace::DocumentFiles;

const ARM_PIXELS: f64 = 80.0;
/// The pointer holds a handle when it is at most this far from its line, in pixels.
const REACH_PIXELS: f64 = 7.0;
/// X is red, Y is green, and Z is blue, as in the view triad.
const AXIS_COLORS: [[f32; 4]; 3] = [
    [0.92, 0.25, 0.25, 1.0],
    [0.25, 0.85, 0.35, 1.0],
    [0.28, 0.56, 0.96, 1.0],
];
/// The references of Locate and Orient, from the smallest to the largest.
const REFERENCES: [SelectorKind; 4] = [
    SelectorKind::Vertex,
    SelectorKind::SketchEntity,
    SelectorKind::Edge,
    SelectorKind::Face,
];

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Give a pointer event of the view to the command; false when it is not for it.
    pub(in crate::runtime) fn route_spatial_transform(&mut self, input: &ViewportInput) -> bool {
        match input {
            ViewportInput::Motion { position, .. } => self.move_over_triad(*position),
            ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: true,
                position,
                ..
            } => self.press_transform(*position),
            ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: false,
                ..
            } => self.transform_tool().drag.take().is_some(),
            _ => false,
        }
    }

    fn move_over_triad(&mut self, position: [i32; 2]) -> bool {
        if self.frame.spatial_tools.transform.drag.is_some() {
            self.drag_transform_to(position);
            return true;
        }
        let hovered = self.triad_handle_at(position);
        self.transform_tool().hovered = hovered;
        false
    }

    fn press_transform(&mut self, position: [i32; 2]) -> bool {
        if self.frame.navigation.gui_has_pointer || self.frame.popup_open {
            return false;
        }
        let step = self.frame.spatial_tools.transform.step;
        if step == Step::Geometry
            && let Some(handle) = self.triad_handle_at(position)
        {
            self.hold_handle(handle, position);
            return true;
        }
        let taken = match step {
            Step::Geometry => self.pick_transform_geometry(position),
            Step::Locate | Step::Orient => self.pick_transform_reference(position, step),
        };
        if let Err(reason) = taken {
            self.status_message = reason;
        }
        true
    }

    /// The first drag of a handle opens its fields with the values of the triad.
    fn hold_handle(&mut self, handle: TriadHandle, position: [i32; 2]) {
        self.settle_transform_frame();
        let held = self.handle_held_at(handle, position);
        let tool = self.transform_tool();
        let before = tool.motion;
        tool.handle = handle;
        tool.set_motion(before);
        tool.drag = held.map(|held| HandleDrag { held, before });
        self.tell_transform(VALUE_PROMPT);
    }

    fn handle_held_at(&self, handle: TriadHandle, position: [i32; 2]) -> Option<TriadMotion> {
        let frame = self.frame.spatial_tools.transform.frame;
        let (ray, _) = self.view_line_at(position).ok()?;
        handle.held_at(&ray, &frame)
    }

    /// A view line that gives no value keeps the last one.
    fn drag_transform_to(&mut self, position: [i32; 2]) {
        let tool = &self.frame.spatial_tools.transform;
        let (handle, drag) = (tool.handle, tool.drag);
        let (Some(drag), Some(now)) = (drag, self.handle_held_at(handle, position)) else {
            return;
        };
        let Ok(units) = self.sketch_units() else {
            return;
        };
        let mut motion = drag.before;
        for index in handle.values() {
            let value = drag.before.value(index) + handle.change(index, &drag.held, &now);
            motion.set_value(index, stepped_value(&units, index, value));
        }
        self.transform_tool().set_motion(motion);
    }

    /// A second click on an item removes it from the selection.
    fn pick_transform_geometry(&mut self, position: [i32; 2]) -> Result<(), String> {
        let found = self.pick_spatial_at(SelectorKind::SketchEntity, position)?;
        let found = match found {
            Some(found) => Some(found),
            None => self.pick_spatial_at(SelectorKind::Vertex, position)?,
        };
        let is_sketch_item = |item: &str| item.starts_with("entity:") || item.starts_with("point:");
        let found = found.filter(|(item, _)| is_sketch_item(item));
        let (item, at) = found.ok_or("3D Transform: no 3D sketch geometry at this point")?;
        self.toggle_transform_item(&item, at);
        self.settle_transform_geometry();
        self.tell_transform(KIND.prompt());
        Ok(())
    }

    fn toggle_transform_item(&mut self, item: &str, at: [f64; 3]) {
        let picks = self.sketch3d_panels.selector_picks("entities");
        let mut items: Vec<String> = picks.iter().map(|(_, known)| known.clone()).collect();
        if !items.iter().any(|known| known == item) {
            let panel = &mut self.sketch3d_panels;
            drop(panel.handle_selector_pick("entities", item, at, None));
            return;
        }
        items.retain(|known| known != item);
        let panel = &mut self.sketch3d_panels;
        panel.set_selector_picks("entities", &items, None);
    }

    fn pick_transform_reference(&mut self, position: [i32; 2], step: Step) -> Result<(), String> {
        for kind in REFERENCES {
            let Some((item, at)) = self.pick_spatial_at(kind, position)? else {
                continue;
            };
            match step {
                Step::Orient => self.orient_transform(&item),
                Step::Geometry | Step::Locate => self.place_transform_triad(Some(at), None),
            }
            return Ok(());
        }
        let name = if step == Step::Orient {
            "Orient"
        } else {
            "Locate"
        };
        Err(format!(
            "{name}: no point, line, edge, or face at this point"
        ))
    }

    /// The triad after the current motion, and the length of its arms.
    fn shown_triad(&self) -> Option<(TriadFrame, f64)> {
        let tool = &self.frame.spatial_tools.transform;
        if tool.outline.is_empty() {
            return None;
        }
        let frame = self.followed_transform_frame();
        let origin = frame.to_model(tool.motion.shift);
        Some((TriadFrame { origin, ..frame }, self.triad_arm(origin)?))
    }

    /// The length of an arm (cm) for a constant size in the window.
    pub(in crate::runtime) fn triad_arm(&self, origin: [f64; 3]) -> Option<f64> {
        Some(self.pixel_scale().ok()?.at(origin) * ARM_PIXELS)
    }

    /// The handles that the view shows, with their pixels.
    fn shown_handles(&self) -> Vec<(TriadHandle, GuiTransformHandle)> {
        let Some(triad) = self.shown_triad() else {
            return Vec::new();
        };
        let tool = &self.frame.spatial_tools.transform;
        let offered = TriadHandle::ALL.into_iter();
        let offered = offered.filter(|it| tool.offers(*it));
        self.lines_of_handles(&triad, offered, Some(tool.handle))
    }

    /// The offered handles that are not edge-on in the view, with their pixels.
    pub(in crate::runtime) fn lines_of_handles(
        &self,
        (frame, arm): &(TriadFrame, f64),
        offered: impl Iterator<Item = TriadHandle>,
        active: Option<TriadHandle>,
    ) -> Vec<(TriadHandle, GuiTransformHandle)> {
        let camera = &self.current_camera;
        let view = oblikovati_foundation::Vec3::sub(camera.target, camera.eye);
        let shown = offered.filter(|it| it.is_open_to(frame, view));
        let line = |it| self.handle_line(it, (frame, *arm), active == Some(it));
        shown.filter_map(|it| Some((it, line(it)?))).collect()
    }

    fn handle_line(
        &self,
        handle: TriadHandle,
        (frame, arm): (&TriadFrame, f64),
        active: bool,
    ) -> Option<GuiTransformHandle> {
        let pixel = |at: [f64; 3]| self.view_pixel(frame.to_model(at.map(|part| part * arm)));
        let path: Option<Vec<_>> = handle.path().into_iter().map(pixel).collect();
        Some(GuiTransformHandle {
            name: handle.name(),
            path: path?,
            grip: pixel(handle.grip())?,
            color: AXIS_COLORS[handle.axis()],
            active,
        })
    }

    fn triad_handle_at(&self, position: [i32; 2]) -> Option<TriadHandle> {
        nearest_handle(self.shown_handles(), position)
    }

    /// The toolbar and the triad for the window; `None` when the command does not run.
    pub(in crate::runtime) fn spatial_transform_bar(&self) -> Option<GuiTransformBar> {
        if self.sketch3d_panels.active_panel() != Some(KIND) {
            return None;
        }
        let tool = &self.frame.spatial_tools.transform;
        let center = self.shown_triad();
        let center = center.and_then(|(frame, _)| self.view_pixel(frame.origin));
        let held = tool.drag.map(|_| tool.handle).or(tool.hovered);
        Some(GuiTransformBar {
            mode: tool.mode,
            space: tool.space,
            step: tool.step,
            center,
            handles: lines_only(self.shown_handles()),
            fields: center.map_or_else(Vec::new, |_| self.transform_fields()),
            preview: self.transform_preview(),
            tip: held.map(TriadHandle::tip),
            in_panel: false,
        })
    }

    fn transform_preview(&self) -> Vec<[[i32; 2]; 2]> {
        let tool = &self.frame.spatial_tools.transform;
        if tool.motions().next().is_none() {
            return Vec::new();
        }
        let lines = tool.moved_outline().into_iter();
        let pixels =
            lines.filter_map(|[start, end]| Some([self.view_pixel(start)?, self.view_pixel(end)?]));
        pixels.collect()
    }
}

/// The handle whose line is at the pixel.
pub(in crate::runtime) fn nearest_handle(
    handles: Vec<(TriadHandle, GuiTransformHandle)>,
    position: [i32; 2],
) -> Option<TriadHandle> {
    let handles = handles.into_iter();
    let measured = handles.map(|(handle, line)| (pixels_to_path(position, &line.path), handle));
    let near = measured.filter(|(distance, _)| *distance <= REACH_PIXELS);
    let nearest = near.min_by(|a, b| a.0.total_cmp(&b.0));
    nearest.map(|(_, handle)| handle)
}

pub(in crate::runtime) fn lines_only(
    handles: Vec<(TriadHandle, GuiTransformHandle)>,
) -> Vec<GuiTransformHandle> {
    handles.into_iter().map(|(_, line)| line).collect()
}
