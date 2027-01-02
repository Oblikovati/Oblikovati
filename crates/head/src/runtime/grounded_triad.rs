// SPDX-License-Identifier: GPL-2.0-only
//! The move triad of a grounded work point: the triad of 3D Transform without its rotations (#4432).
//!
//! The panel owns the coordinates. A drag of a handle writes them, and the triad is always at the
//! place that the fields give.

use super::{
    DesktopRuntime,
    sketch3d_panels::dynamic::transform::{
        pointer::{lines_only, nearest_handle},
        stepped_value,
        triad::{TriadFrame, TriadHandle, TriadMotion, middle_of},
    },
};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{Dimension, Quantity, UnitsOfMeasure};
use oblikovati_gui::declarative::sketch3d_panels::transform_bar::GuiTransformBar;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};
use oblikovati_workspace::DocumentFiles;

const COMMAND: &str = "WorkPoint.Coordinates";
const START: &str = "start";
const FIELDS: [&str; 3] = ["x", "y", "z"];

#[derive(Default)]
pub(super) struct GroundedTriad {
    hovered: Option<TriadHandle>,
    drag: Option<PointDrag>,
}

/// The place of the point and of the pointer on the handle when the drag started.
#[derive(Clone, Copy)]
struct PointDrag {
    handle: TriadHandle,
    held: TriadMotion,
    before: [f64; 3],
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The place that the fields of the open panel give; `None` for each other command.
    fn grounded_place(&self) -> Option<[f64; 3]> {
        let tool = self.workspace.repl().active_tool()?;
        if tool.command_id() != COMMAND {
            return None;
        }
        // The commit values have only the fields that the user changed.
        let spec = tool.panel_spec();
        let part = self.workspace.active_document()?.as_part()?;
        let sheet = part.document().parameters();
        let mut place = [0.0; 3];
        for (slot, field) in place.iter_mut().zip(FIELDS) {
            let text = quantity_text(&spec, field)?;
            let read = sheet.evaluate_scalar_expression(text, Dimension::Length);
            *slot = read.ok()?.value;
        }
        Some(place)
    }

    fn shown_point_triad(&self) -> Option<(TriadFrame, f64)> {
        let origin = self.grounded_place()?;
        let frame = TriadFrame {
            origin,
            ..TriadFrame::default()
        };
        Some((frame, self.triad_arm(origin)?))
    }

    /// The triad for the window; `None` when no panel of a grounded point is open.
    pub(super) fn grounded_point_bar(&self) -> Option<GuiTransformBar> {
        let triad = self.shown_point_triad()?;
        let state = &self.frame.grounded_triad;
        let held = state.drag.map(|drag| drag.handle).or(state.hovered);
        let lines = self.lines_of_handles(&triad, moves(), held);
        Some(GuiTransformBar {
            center: Some(self.view_pixel(triad.0.origin)?),
            handles: lines_only(lines),
            tip: held.map(TriadHandle::tip),
            in_panel: true,
            ..GuiTransformBar::default()
        })
    }

    /// Give a pointer event to the triad; false when it must go to the panel or to the view.
    pub(super) fn try_route_grounded_triad(&mut self, event: &ViewportEvent) -> bool {
        match event {
            ViewportEvent::Input(ViewportInput::Motion { position, .. }) => {
                self.move_over_point_triad(*position)
            }
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed,
                position,
                ..
            }) if *pressed => self.hold_point_handle(*position),
            // The window can lose the release of the button, thus a lost focus also ends the drag.
            _ => self.end_point_drag(event),
        }
    }

    fn end_point_drag(&mut self, event: &ViewportEvent) -> bool {
        let is_lost = matches!(event, ViewportEvent::Focus(false));
        let button = crate::runtime::input_routing::released_button(event);
        let is_released = matches!(button, Some((ViewportButton::Left, _)));
        if !is_lost && !is_released {
            return false;
        }
        self.frame.grounded_triad.drag.take().is_some() && is_released
    }

    fn move_over_point_triad(&mut self, position: [i32; 2]) -> bool {
        let Some(drag) = self.frame.grounded_triad.drag else {
            self.frame.grounded_triad.hovered = self.point_handle_at(position);
            return false;
        };
        if let Err(reason) = self.drag_point_to(drag, position) {
            self.status_message = reason;
        }
        true
    }

    fn point_handle_at(&self, position: [i32; 2]) -> Option<TriadHandle> {
        let triad = self.shown_point_triad()?;
        nearest_handle(self.lines_of_handles(&triad, moves(), None), position)
    }

    fn hold_point_handle(&mut self, position: [i32; 2]) -> bool {
        // The grips are in the list of widgets, thus only the window can tell that it has the
        // pointer.
        if self.frame.navigation.gui_has_pointer || self.frame.popup_open {
            return false;
        }
        let Some(handle) = self.point_handle_at(position) else {
            return false;
        };
        let before = self.grounded_place();
        let held = before.and_then(|place| self.point_handle_held(handle, place, position));
        self.frame.grounded_triad.drag = before.zip(held).map(|(before, held)| PointDrag {
            handle,
            held,
            before,
        });
        true
    }

    fn point_handle_held(
        &self,
        handle: TriadHandle,
        origin: [f64; 3],
        position: [i32; 2],
    ) -> Option<TriadMotion> {
        let (ray, _) = self.view_line_at(position).ok()?;
        let frame = TriadFrame {
            origin,
            ..TriadFrame::default()
        };
        handle.held_at(&ray, &frame)
    }

    /// A view line that gives no value keeps the last place.
    fn drag_point_to(&mut self, drag: PointDrag, position: [i32; 2]) -> Result<(), String> {
        let Some(now) = self.point_handle_held(drag.handle, drag.before, position) else {
            return Ok(());
        };
        let units = self.sketch_units()?;
        for axis in drag.handle.values() {
            let moved = drag.before[axis] + drag.handle.change(axis, &drag.held, &now);
            let moved = stepped_value(&units, axis, moved);
            self.write_coordinate(axis, &units, moved)?;
        }
        self.show_tool_panel();
        Ok(())
    }

    fn write_coordinate(
        &mut self,
        axis: usize,
        units: &UnitsOfMeasure,
        value: f64,
    ) -> Result<(), String> {
        let text = PanelValue::Expression(length_text(units, value));
        self.write_point_field(FIELDS[axis], text)
    }

    /// The point goes to the selected vertex, and the fields show its coordinates. A grounded point
    /// does not follow the vertex, thus the panel does not keep the vertex.
    pub(super) fn note_start_vertex(&mut self, field: &str) -> Result<(), String> {
        if field != START || self.grounded_place().is_none() {
            return Ok(());
        }
        let Some(item) = self.selected_items(START).pop() else {
            return Ok(());
        };
        let place = middle_of(&self.outline_of(&item)?);
        let place = place.ok_or_else(|| format!("{item}: expected an item with a place"))?;
        let units = self.sketch_units()?;
        for (axis, value) in place.into_iter().enumerate() {
            self.write_coordinate(axis, &units, value)?;
        }
        self.write_point_field(START, PanelValue::Selection(Vec::new()))
    }

    fn write_point_field(&mut self, field: &str, value: PanelValue) -> Result<(), String> {
        let edited = self.workspace.edit_active_tool_field(field, value);
        match edited.error.is_empty() {
            true => Ok(()),
            false => Err(edited.error),
        }
    }
}

fn quantity_text<'a>(spec: &'a PropertyPanelSpec, field: &str) -> Option<&'a str> {
    let mut controls = spec.sections.iter().flat_map(|section| &section.controls);
    controls.find_map(|control| match control {
        PanelControlSpec::QuantityInput { id, expression, .. } if id == field => {
            Some(&**expression)
        }
        _ => None,
    })
}

/// A point has no direction, thus the triad has no rotation.
fn moves() -> impl Iterator<Item = TriadHandle> {
    TriadHandle::ALL.into_iter().filter(|it| !it.turns())
}

/// The shortest text in the unit of the document that gives exactly this length.
fn length_text(units: &UnitsOfMeasure, value: f64) -> String {
    /// More digits cannot make a different number.
    const MOST_DIGITS: usize = 17;
    let length = Dimension::Length;
    let shown = units.to_preferred(Quantity::new(value, length));
    let same = |text: &String| {
        let read = text.parse().map(|read| units.from_preferred(read, length));
        read.is_ok_and(|read| read.value == value)
    };
    let texts = (0..MOST_DIGITS).map(|digits| format!("{shown:.digits$}"));
    match texts.into_iter().find(same) {
        Some(text) => format!("{text} {}", units.preferred_name(length)),
        // Centimeters are the unit of the model, thus this text is exact.
        None => format!("{value} cm"),
    }
}

#[cfg(test)]
#[path = "tests/grounded_triad_tests.rs"]
mod tests;
