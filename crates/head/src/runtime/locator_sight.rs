// SPDX-License-Identifier: GPL-2.0-only
//! Horizon: the view point that the user can move in the view, and the direction of a parallel view
//! (#4405).

use super::LocatorTool;
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::Vec3;
use oblikovati_gui::GuiCommandState;
use oblikovati_workspace::DocumentFiles;

const EYE: [&str; 3] = ["viewPointX", "viewPointY", "viewPointZ"];
const DIRECTION: [&str; 3] = ["viewDirectionX", "viewDirectionY", "viewDirectionZ"];
const PARALLEL: (&str, &str) = ("horizonType", "Orthogonal");
/// The switch that gives the next click to the view point.
const POINT: &str = "point";
const AUTO_UPDATE: &str = "autoUpdate";
const UPDATE: &str = "update";
const HANDLE: [f32; 4] = [1.0, 0.55, 0.1, 1.0];
/// Half of the size of the handle and of its square, in pixels.
const CROSS: i32 = 16;
const SQUARE: i32 = 6;
/// The pointer can be this far from the handle, in pixels.
const REACH: i32 = 10;

fn numbers(fields: [&str; 3], values: [f64; 3], unit: &str) -> [(String, PanelValue); 3] {
    std::array::from_fn(|axis| {
        let text = format!("{}{unit}", values[axis]);
        (fields[axis].to_owned(), PanelValue::Expression(text))
    })
}

impl LocatorTool {
    /// The field Point takes one click, and the next one selects a surface again.
    pub(super) fn take_item(&mut self, found: Option<String>) {
        if found.is_some() {
            self.options.retain(|(field, _)| field != POINT);
        }
        self.anchors.extend(found);
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The place of the handle while the tool runs.
    fn view_point(&self) -> Option<[f64; 3]> {
        let tool = self.running_locator_tool()?;
        let part = self.workspace.active_document()?.as_part()?.document();
        part.locator_view_point(&tool.command, &tool.options)
    }

    /// Hold the handle at the pointer. `false` when none is there.
    pub(super) fn press_view_point(&mut self, position: [i32; 2]) -> bool {
        let at = self.view_point().and_then(|at| self.badge_pixel(at));
        let is_near = |at: [i32; 2]| at[0].abs_diff(position[0]).max(at[1].abs_diff(position[1]));
        self.frame.locators.holds_view_point =
            at.is_some_and(|at| is_near(at) <= REACH.unsigned_abs());
        self.frame.locators.holds_view_point
    }

    /// The handle follows the pointer in the plane of the screen.
    pub(super) fn drag_view_point(&mut self, position: [i32; 2]) {
        let held = self.view_point();
        let held = held.filter(|_| self.frame.locators.holds_view_point);
        let Some(Ok(at)) = held.map(|at| self.place_beside(at, position)) else {
            return;
        };
        self.set_locator_numbers(numbers(EYE, at, " cm"));
    }

    pub(super) fn release_view_point(&mut self) {
        self.frame.locators.holds_view_point = false;
    }

    fn set_locator_numbers(&mut self, fields: [(String, PanelValue); 3]) {
        for (field, value) in &fields[..2] {
            self.keep_locator_option(field, value);
        }
        let [_, _, (field, value)] = &fields;
        if let Err(reason) = self.set_locator_option(field, value) {
            self.status_message = reason;
        }
    }

    /// A parallel view starts with the direction of the camera.
    pub(super) fn follow_horizon_type(&mut self, field: &str, value: &PanelValue) {
        let (list, parallel) = PARALLEL;
        if field == list && *value == PanelValue::Choice(parallel.into()) {
            let way = Vec3::sub(self.current_camera.target, self.current_camera.eye);
            let way = Vec3::scale(way, Vec3::dot(way, way).sqrt().recip());
            for (field, value) in numbers(DIRECTION, way, "") {
                self.keep_locator_option(&field, &value);
            }
        }
    }

    /// The user switched Auto Update off, and did not press Update.
    pub(super) fn waits_for_update(&self, field: &str) -> bool {
        let options = self.frame.locators.tool.iter().flat_map(|it| &it.options);
        let is_off = |(id, value): &(String, PanelValue)| {
            id == AUTO_UPDATE && *value == PanelValue::Toggle(false)
        };
        field != UPDATE && options.into_iter().any(is_off)
    }

    pub(super) fn draw_view_point(&self, commands: &mut GuiCommandState) {
        let Some([x, y]) = self.view_point().and_then(|at| self.badge_pixel(at)) else {
            return;
        };
        let square = [[-1, -1], [1, -1], [1, 1], [-1, 1], [-1, -1]];
        let square = square.map(|[dx, dy]| [x + SQUARE * dx, y + SQUARE * dy]);
        for path in [
            vec![[x - CROSS, y], [x + CROSS, y]],
            vec![[x, y - CROSS], [x, y + CROSS]],
            square.to_vec(),
        ] {
            commands.gizmo_lines.push((path, HANDLE, String::new()));
        }
    }
}

#[cfg(test)]
#[path = "locator_sight_tests.rs"]
mod tests;
