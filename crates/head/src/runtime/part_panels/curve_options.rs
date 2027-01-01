// SPDX-License-Identifier: GPL-2.0-only
//! What the window does for the options of New CV Curve and New Edit Point Curve: the next curve,
//! the lines between the points, and the list of the points at a click (#4405).

use crate::runtime::DesktopRuntime;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{Dimension, DocumentId, Quantity, UnitsOfMeasure};
use oblikovati_gui::{GuiPickCueChoice, GuiSketchPickCue};
use oblikovati_workspace::DocumentFiles;

const COMMANDS: [&str; 2] = ["Surface.CvCurve", "Surface.EditPointCurve"];
const POINTS: &str = "points";
const GUIDELINES: &str = "guidelines";
const PICK_CHOOSER: &str = "pickChooser";
const NEXT_CURVE: &str = "nextCurve";

/// The points at the last click of a curve tool, from which the user chooses one.
#[derive(Default)]
pub(in crate::runtime) struct PointChooser {
    /// An edit or an undo can remove the points, thus the list is only for this document state.
    state: Option<(DocumentId, u64)>,
    pixel: [i32; 2],
    points: Vec<String>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    fn curve_option(&self, field: &str) -> bool {
        let tool = self.workspace.repl().active_tool();
        let tool = tool.filter(|tool| COMMANDS.contains(&tool.command_id()));
        let values = tool.map(|tool| tool.commit_values()).unwrap_or_default();
        values.get(field) == Some(&PanelValue::Toggle(true))
    }

    /// Make the curve of the panel and wait for the points of the next one. False for another field.
    pub(in crate::runtime) fn press_next_curve(&mut self, field: &str) -> bool {
        if field != NEXT_CURVE {
            return false;
        }
        self.commit_panel_tool(true);
        true
    }

    /// The points that the view must connect with lines.
    pub(in crate::runtime) fn guideline_points(&self) -> Vec<String> {
        match self.curve_option(GUIDELINES) {
            true => self.selected_items(POINTS),
            false => Vec::new(),
        }
    }

    /// A line from each point to the next one.
    pub(in crate::runtime) fn guidelines(&mut self, points: &[String]) -> Vec<[[f64; 3]; 2]> {
        let places = points.iter().filter_map(|point| {
            let outline = self.outline_of(point).ok()?;
            outline.first().map(|line| line[0])
        });
        let places: Vec<_> = places.collect();
        places.windows(2).map(|pair| [pair[0], pair[1]]).collect()
    }

    /// Open the list when the click that gave a point to `field` also found other ones.
    pub(in crate::runtime) fn offer_point_chooser(&mut self, field: &str, pixel: [i32; 2]) {
        self.frame.point_chooser = PointChooser::default();
        if field != POINTS || !self.curve_option(PICK_CHOOSER) {
            return;
        }
        let points = self.points_under(pixel).unwrap_or_else(|cause| {
            self.status_message = cause;
            Vec::new()
        });
        if points.len() > 1 {
            self.frame.point_chooser = PointChooser {
                state: self.document_state(),
                pixel,
                points,
            };
        }
    }

    fn points_under(&mut self, pixel: [i32; 2]) -> Result<Vec<String>, String> {
        let ((ray, spans), aperture) = self.pick_sight(pixel)?;
        let line = [ray.origin, ray.direction];
        let found = self.workspace.points_at(line, &spans, aperture);
        found.map_err(|cause| cause.to_string())
    }

    fn open_point_chooser(&self) -> Option<&PointChooser> {
        let chooser = &self.frame.point_chooser;
        let is_open = chooser.state.is_some() && chooser.state == self.document_state();
        (is_open && self.curve_option(PICK_CHOOSER)).then_some(chooser)
    }

    /// The list beside the click; the mark is at the point that the tool has.
    pub(in crate::runtime) fn point_chooser_cue(&self) -> Option<GuiSketchPickCue> {
        let chooser = self.open_point_chooser()?;
        let taken = self.selected_items(POINTS).pop();
        let active = chooser
            .points
            .iter()
            .position(|it| Some(it) == taken.as_ref());
        let part = self.workspace.active_document()?.as_part()?;
        let units = part.document().parameters().units();
        let named = |(index, point): (usize, &String)| {
            format!("{}. Point {}", index + 1, shown_point(point, units))
        };
        Some(GuiSketchPickCue {
            pixel: chooser.pixel,
            candidates: chooser.points.iter().enumerate().map(named).collect(),
            active: active.unwrap_or_default(),
            list_open: true,
        })
    }

    /// Put the chosen point in the place of the clicked one. `None` when the list is not open.
    pub(in crate::runtime) fn use_point_chooser(
        &mut self,
        choice: GuiPickCueChoice,
    ) -> Option<Result<(), String>> {
        let points = self.open_point_chooser()?.points.clone();
        self.frame.point_chooser = PointChooser::default();
        let GuiPickCueChoice::Choose(index) = choice else {
            return Some(Ok(()));
        };
        let Some(point) = points.get(index).cloned() else {
            let count = points.len();
            return Some(Err(format!(
                "point {index}: expected a number below {count}"
            )));
        };
        let mut items = self.selected_items(POINTS);
        items.pop();
        items.push(point);
        Some(self.store_items(POINTS, items))
    }
}

/// A point item has centimeters, and the user reads the unit of the document.
fn shown_point(point: &str, units: &UnitsOfMeasure) -> String {
    let shown = point.split(',').map(|text| match text.trim().parse() {
        Ok(cm) => {
            let length = units.display_rounded_expression(Quantity::new(cm, Dimension::Length));
            length.unwrap_or_else(|cause| cause.to_string())
        }
        Err(_) => text.to_owned(),
    });
    shown.collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
#[path = "curve_options_tests.rs"]
mod tests;
