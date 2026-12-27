// SPDX-License-Identifier: GPL-2.0-only
//! Free Move: the user drags a component of the open assembly to a new place (#4433).

use super::DesktopRuntime;
use oblikovati_api::{types::Matrix, wire::*};
use oblikovati_command_core::ModelItem;
use oblikovati_foundation::{DocumentKind, Vec3};
use oblikovati_gui::GuiCommandState;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};
use oblikovati_workspace::DocumentFiles;

const PROMPT: &str = "Drag a component to a new location";
const GROUNDED: &str = "Cannot drag ground component";
const BAND_COLOR: [f32; 4] = [0.98, 0.72, 0.2, 1.0];

/// The command while it is active.
#[derive(Default)]
pub(super) struct FreeMove {
    /// The component that the user selected before the command.
    target: Option<u64>,
    drag: Option<Drag>,
}

/// One drag; it is one undo step.
struct Drag {
    component: u64,
    name: String,
    start: Matrix,
    /// The point of the component below the cursor.
    grabbed: [f64; 3],
    /// Where the pointer is; the component follows one time in each frame.
    pointer: [i32; 2],
    moved_to: [i32; 2],
    /// The places of the components that have a relationship with this one.
    related: Vec<[f64; 3]>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_free_move_command(&mut self, command: &str) -> Result<bool, String> {
        if command != "Assembly.FreeMove" {
            return Ok(false);
        }
        if !self.is_active_kind(DocumentKind::Assembly) {
            return Err(format!("{command}: expected an open assembly in front"));
        }
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        let items = self.selected_model_items();
        let mut items = items.iter();
        let target = items.find_map(|item| ModelItem::of(item).whole_component());
        self.frame.free_move = Some(FreeMove { target, drag: None });
        let grounded = match target {
            Some(id) => self.placed_component(id)?.grounded,
            None => false,
        };
        self.status_message = if grounded { GROUNDED } else { PROMPT }.into();
        Ok(true)
    }

    /// Escape gives the drag back, then the selected component, and then it ends the command.
    pub(super) fn escape_free_move(&mut self) -> bool {
        let Some(command) = &mut self.frame.free_move else {
            return false;
        };
        let target = command.target.take();
        if command.drag.take().is_some() {
            self.close_drag(METHOD_TRANSACTION_ABORT);
        } else if target.is_none() {
            self.frame.free_move = None;
            self.status_message = "Ready".into();
            return true;
        }
        self.status_message = PROMPT.into();
        true
    }

    /// Give the pointer to the active command; `true` when nothing else must get the event.
    pub(super) fn try_route_free_move_event(&mut self, event: &ViewportEvent) -> bool {
        if self.frame.free_move.is_none() {
            return false;
        }
        match event {
            ViewportEvent::Input(input) => self.route_free_move_input(input),
            // The window can lose the release of the button, thus the drag ends at its last place.
            ViewportEvent::Focus(false) | ViewportEvent::Mapped(false) => {
                self.drop_component();
                false
            }
            _ => false,
        }
    }

    fn route_free_move_input(&mut self, input: &ViewportInput) -> bool {
        match input {
            ViewportInput::Button {
                button: ViewportButton::Left,
                pressed,
                position,
                ..
            } => self.press_or_drop(*pressed, *position),
            ViewportInput::Motion { position, .. } => self
                .free_drag()
                .map(|drag| drag.pointer = *position)
                .is_some(),
            _ => false,
        }
    }

    fn free_drag(&mut self) -> Option<&mut Drag> {
        self.frame.free_move.as_mut()?.drag.as_mut()
    }

    fn press_or_drop(&mut self, pressed: bool, position: [i32; 2]) -> bool {
        if !pressed {
            return self.drop_component();
        }
        if self.frame.navigation.gui_has_pointer || self.frame.popup_open {
            return false;
        }
        if let Err(reason) = self.grab_component(position) {
            self.status_message = reason;
        }
        true
    }

    fn grab_component(&mut self, position: [i32; 2]) -> Result<(), String> {
        let (component, grabbed) = self.component_below(position)?;
        let placed = self.placed_component(component)?;
        if placed.grounded {
            return Err(GROUNDED.into());
        }
        let related = self.places_of_related(component)?;
        let label = TransactionBeginArgs {
            label: "Free Move".into(),
        };
        let _ = self.call_assembly_wire(METHOD_TRANSACTION_BEGIN, &label)?;
        self.status_message = format!("Moving {}", placed.name);
        let drag = Drag::start(component, placed, grabbed, position, related);
        self.frame.free_move = Some(FreeMove {
            target: Some(component),
            drag: Some(drag),
        });
        Ok(())
    }

    /// The nearest component at the pointer, and its point there.
    fn component_below(&mut self, position: [i32; 2]) -> Result<(u64, [f64; 3]), String> {
        let (ray, spans) = self.view_line_at(position)?;
        let line = [ray.origin, ray.direction];
        let found = self.workspace.components_on_line(line, &spans);
        let found = found.map_err(|cause| cause.to_string())?;
        found.first().copied().ok_or_else(|| PROMPT.into())
    }

    /// Move the component one time for all pointer events of a frame.
    pub(super) fn follow_free_move(&mut self) {
        let Some(drag) = self.free_drag() else {
            return;
        };
        if drag.pointer == drag.moved_to {
            return;
        }
        drag.moved_to = drag.pointer;
        if let Err(reason) = self.move_component() {
            self.status_message = reason;
        }
    }

    fn move_component(&mut self) -> Result<(), String> {
        let Some(drag) = self.free_drag() else {
            return Ok(());
        };
        let (id, start, pointer, grabbed) =
            (drag.component, drag.start, drag.moved_to, drag.grabbed);
        let name = drag.name.clone();
        let delta = Vec3::sub(self.point_beside(pointer, grabbed)?, grabbed);
        let transform = translated_matrix(start, delta);
        let reached = self
            .workspace
            .reach_before_contact(id, &transform)
            .map_err(|cause| cause.to_string())?;
        self.apply_drag_transform(id, &name, &transform, reached)
    }

    fn apply_drag_transform(
        &mut self,
        id: u64,
        name: &str,
        wanted: &oblikovati_api::types::Matrix,
        reached: oblikovati_api::types::Matrix,
    ) -> Result<(), String> {
        self.status_message = match reached.cells == wanted.cells {
            true => format!("Moving {name}"),
            false => format!("Moving {name}: a contact set stops the component"),
        };
        let args = TransformOccurrenceArgs {
            id,
            transform: reached,
        };
        self.call_assembly_wire(METHOD_ASSEMBLY_TRANSFORM, &args)
            .map(drop)
    }

    /// The point under a pixel, in the plane through `at` that is parallel to the screen.
    pub(super) fn point_beside(&self, pixel: [i32; 2], at: [f64; 3]) -> Result<[f64; 3], String> {
        let extent = self.frame.pick.extent.unwrap_or_default();
        let ray = self.current_camera.pixel_ray(pixel, extent)?;
        let camera = &self.current_camera;
        let forward = Vec3::sub(camera.target, camera.eye);
        let depth = Vec3::dot(Vec3::sub(at, ray.origin), forward);
        let reach = depth / Vec3::dot(ray.direction, forward);
        Ok(std::array::from_fn(|i| {
            ray.origin[i] + ray.direction[i] * reach
        }))
    }

    fn drop_component(&mut self) -> bool {
        self.follow_free_move();
        let command = self.frame.free_move.as_mut();
        if command.and_then(|command| command.drag.take()).is_none() {
            return false;
        }
        self.status_message = PROMPT.into();
        self.close_drag(METHOD_TRANSACTION_END);
        true
    }

    fn close_drag(&mut self, method: &str) {
        if let Err(reason) = self.call_assembly_wire(method, &serde_json::json!({})) {
            self.status_message = reason;
        }
    }

    pub(super) fn placed_component(&mut self, id: u64) -> Result<OccurrenceInfo, String> {
        let mut rows = self.placed_components()?.into_iter();
        rows.find(|row| row.id == id)
            .ok_or_else(|| format!("component {id}: expected a component of this assembly"))
    }

    pub(super) fn placed_components(&mut self) -> Result<Vec<OccurrenceInfo>, String> {
        let none = serde_json::json!({});
        let placed: OccurrencesResult = self.assembly_reply(METHOD_ASSEMBLY_OCCURRENCES, &none)?;
        Ok(placed.occurrences.unwrap_or_default())
    }

    fn places_of_related(&mut self, id: u64) -> Result<Vec<[f64; 3]>, String> {
        let related = self.related_components(id);
        let rows = self.placed_components()?;
        let rows = rows.iter().filter(|row| related.contains(&row.id));
        Ok(rows.map(|row| place_of(&row.transform)).collect())
    }

    /// Another command ends Free Move; a drag that did not end goes back.
    pub(super) fn end_free_move(&mut self) {
        let command = self.frame.free_move.take();
        if command.is_some_and(|command| command.drag.is_some()) {
            self.close_drag(METHOD_TRANSACTION_ABORT);
        }
    }

    pub(super) fn apply_free_move(&self, commands: &mut GuiCommandState) {
        commands.free_move_active = self.frame.free_move.is_some();
        self.apply_dependency_bands(commands);
    }

    /// The elastic bands from the moved component to the components that it depends on.
    fn apply_dependency_bands(&self, commands: &mut GuiCommandState) {
        let command = self.frame.free_move.as_ref();
        let Some(drag) = command.and_then(|command| command.drag.as_ref()) else {
            return;
        };
        let Ok(here) = self.point_beside(drag.moved_to, drag.grabbed) else {
            return;
        };
        let extent = self.frame.pick.extent.unwrap_or_default();
        let pixel = |at: &[f64; 3]| self.current_camera.model_pixel(*at, extent).ok().flatten();
        for place in &drag.related {
            if let (Some(from), Some(to)) = (pixel(&here), pixel(place)) {
                let band = (vec![from, to], BAND_COLOR, "Relationship".to_owned());
                commands.gizmo_lines.push(band);
            }
        }
    }
}

impl Drag {
    fn start(
        component: u64,
        placed: OccurrenceInfo,
        grabbed: [f64; 3],
        position: [i32; 2],
        related: Vec<[f64; 3]>,
    ) -> Self {
        Self {
            component,
            name: placed.name,
            start: placed.transform,
            grabbed,
            pointer: position,
            moved_to: position,
            related,
        }
    }
}

fn translated_matrix(mut transform: Matrix, way: [f64; 3]) -> Matrix {
    for (cell, step) in [3, 7, 11].into_iter().zip(way) {
        transform.cells[cell] += step;
    }
    transform
}

fn place_of(transform: &Matrix) -> [f64; 3] {
    [3, 7, 11].map(|cell| transform.cells[cell])
}
