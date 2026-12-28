// SPDX-License-Identifier: GPL-2.0-only
//! The add-in gizmos in the window: their lines, and the pointer that moves them (#4423).

use super::DesktopRuntime;
use oblikovati_api::{
    types::{Point, Vector},
    wire::DragContext,
};
use oblikovati_foundation::Vec3;
use oblikovati_gui::GuiCommandState;
use oblikovati_viewport::{
    ViewRay, ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers,
};
use oblikovati_workspace::DocumentFiles;

/// What the pointer does with a gizmo.
#[derive(Clone, Copy)]
enum Step {
    Move,
    Press,
    Release,
}

/// The size of a pixel at a point of the model.
pub(super) struct PixelScale {
    middle: ViewRay,
    near: f64,
    growth: f64,
}

impl PixelScale {
    pub(super) fn at(&self, point: [f64; 3]) -> f64 {
        let depth = Vec3::dot(Vec3::sub(point, self.middle.origin), self.middle.direction);
        self.near + self.growth * depth.max(0.)
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn apply_addin_menu(&self, commands: &mut GuiCommandState) {
        commands.addin_menu_rows = self.workspace.context_menu_rows();
    }

    /// The lines of the gizmos at the pixels of this camera.
    pub(super) fn apply_gizmo_lines(&self, commands: &mut GuiCommandState) {
        // Without a size of the view there is no picture that needs lines.
        let Ok(scale) = self.pixel_scale() else {
            return;
        };
        let extent = self.frame.pick.extent.unwrap_or_default();
        let pixel = |at: &[f64; 3]| self.current_camera.model_pixel(*at, extent).ok().flatten();
        let colors = self.window_colors();
        let strokes = self.workspace.gizmo_strokes(&|at| scale.at(at), &colors);
        let strokes = strokes.into_iter();
        // A line that goes behind the viewer has no correct picture.
        let lines = strokes.filter_map(|(points, color, name)| {
            let pixels: Option<Vec<_>> = points.iter().map(pixel).collect();
            Some((pixels?, color, name))
        });
        commands.gizmo_lines = lines.collect();
        if self.frame.cog_visible {
            self.append_cog_triad_lines(commands, &scale, &pixel);
        }
    }

    fn append_cog_triad_lines(
        &self,
        commands: &mut GuiCommandState,
        scale: &PixelScale,
        pixel: &impl Fn(&[f64; 3]) -> Option<[i32; 2]>,
    ) {
        let center = self.frame.scene_bounds.map_or([0.0, 0.0, 0.0], |[lo, hi]| {
            [
                0.5 * (lo[0] + hi[0]),
                0.5 * (lo[1] + hi[1]),
                0.5 * (lo[2] + hi[2]),
            ]
        });
        let arm = (scale.at(center) * 36.0).max(1.0);
        let axes = [
            (
                [center[0] + arm, center[1], center[2]],
                [0.92, 0.25, 0.25, 1.0],
                "Center of Gravity Triad",
            ),
            (
                [center[0], center[1] + arm, center[2]],
                [0.25, 0.85, 0.35, 1.0],
                "",
            ),
            (
                [center[0], center[1], center[2] + arm],
                [0.28, 0.56, 0.96, 1.0],
                "",
            ),
        ];
        for (tip, color, label) in axes {
            if let (Some(p0), Some(p1)) = (pixel(&center), pixel(&tip)) {
                commands
                    .gizmo_lines
                    .push((vec![p0, p1], color, label.to_owned()));
            }
        }
    }

    pub(super) fn pixel_scale(&self) -> Result<PixelScale, String> {
        let extent = self.frame.pick.extent.unwrap_or_default();
        let [x, y] = extent.map(|side| i32::try_from(side / 2).unwrap_or(i32::MAX - 1));
        let middle = self.current_camera.pixel_ray([x, y], extent)?;
        let beside = self.current_camera.pixel_ray([x + 1, y], extent)?;
        let apart = |a, b| Vec3::norm(Vec3::sub(a, b));
        Ok(PixelScale {
            near: apart(beside.origin, middle.origin),
            growth: apart(beside.direction, middle.direction),
            middle,
        })
    }

    /// Give the event to the gizmos; `true` when it must not go to other consumers.
    pub(super) fn try_route_gizmo_event(&mut self, event: &ViewportEvent) -> bool {
        if let ViewportEvent::Focus(false) | ViewportEvent::Mapped(false) = event {
            self.let_gizmo_go();
            return false;
        }
        let Some((step, position, modifiers)) = pointer_step(event) else {
            return false;
        };
        let free = self.frame.gizmo_pointer.is_none();
        if free && (self.frame.navigation.gui_has_pointer || self.frame.popup_open) {
            return false;
        }
        let pointer = self.gizmo_pointer(position, modifiers);
        let (Ok(pointer), Ok(scale)) = (pointer, self.pixel_scale()) else {
            return false;
        };
        self.step_gizmo(step, pointer, &scale)
    }

    fn step_gizmo(&mut self, step: Step, pointer: DragContext, scale: &PixelScale) -> bool {
        let dragging = self.frame.gizmo_pointer.is_some();
        match step {
            Step::Press => self.press_gizmo_at(pointer, scale),
            Step::Move if dragging => self.drag_gizmo_to(pointer),
            Step::Move => {
                self.workspace.hover_gizmo(&pointer, &|at| scale.at(at));
                false
            }
            Step::Release => {
                self.frame.gizmo_pointer = None;
                self.workspace.drag_gizmo(&pointer, true);
                dragging
            }
        }
    }

    fn press_gizmo_at(&mut self, pointer: DragContext, scale: &PixelScale) -> bool {
        let taken = self.workspace.press_gizmo(&pointer, &|at| scale.at(at));
        self.frame.gizmo_pointer = taken.then_some(pointer);
        taken
    }

    fn drag_gizmo_to(&mut self, pointer: DragContext) -> bool {
        let moved = self.workspace.drag_gizmo(&pointer, false);
        // The add-in can remove its gizmo during the drag.
        self.frame.gizmo_pointer = moved.then_some(pointer);
        true
    }

    /// The window can lose the release of the button, thus the drag ends at its last place.
    fn let_gizmo_go(&mut self) {
        if let Some(pointer) = self.frame.gizmo_pointer.take() {
            self.workspace.drag_gizmo(&pointer, true);
        }
    }

    fn gizmo_pointer(
        &self,
        position: [i32; 2],
        modifiers: ViewportModifiers,
    ) -> Result<DragContext, String> {
        let extent = self.frame.pick.extent.unwrap_or_default();
        let ray = self.current_camera.pixel_ray(position, extent)?;
        Ok(drag_context_from_ray(ray.origin, ray.direction, modifiers))
    }
}

fn drag_context_from_ray(
    origin: [f64; 3],
    direction: [f64; 3],
    modifiers: ViewportModifiers,
) -> DragContext {
    DragContext {
        ray_origin: point3(origin),
        ray_dir: vector3(direction),
        shift: modifiers.shift,
        ctrl: modifiers.control,
        ..DragContext::default()
    }
}

fn point3([x, y, z]: [f64; 3]) -> Point {
    Point { x, y, z }
}

fn vector3([x, y, z]: [f64; 3]) -> Vector {
    Vector { x, y, z }
}

fn pointer_step(event: &ViewportEvent) -> Option<(Step, [i32; 2], ViewportModifiers)> {
    match event {
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }) => Some((Step::Move, *position, *modifiers)),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed,
            position,
            modifiers,
        }) => {
            let step = if *pressed { Step::Press } else { Step::Release };
            Some((step, *position, *modifiers))
        }
        _ => None,
    }
}
