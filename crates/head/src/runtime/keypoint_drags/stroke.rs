// SPDX-License-Identifier: GPL-2.0-only
//! New Sketch Curve: the user draws a freehand stroke in the view, and a smooth curve follows it
//! (#4405). Each stroke is one undo step, and the tool stays for the next one.

use crate::runtime::{DesktopRuntime, blend_curve_tools::front_part};
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{DocumentId, Vec3};
use oblikovati_gui::GuiCommandState;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};
use oblikovati_workspace::DocumentFiles;

const COMMAND: &str = "Surface.SketchCurve";
const NAME: &str = "New Sketch Curve";
const PROMPT: &str = "Sketch a curve.";
const DEGREE: &str = "Curve Degree";
const DEGREES: [&str; 5] = ["1", "2", "3", "5", "7"];
const TOLERANCE: &str = "Tolerance";
const SPANS: &str = "Maximum Spans";
const RESET: &str = "Reset";
/// In mm.
const TOLERANCES: std::ops::RangeInclusive<f64> = 0.01..=10.0;
const SPAN_LIMITS: std::ops::RangeInclusive<usize> = 1..=100;
/// A stroke with fewer places, or a shorter one, is a click.
const FEWEST_PLACES: usize = 3;
const SHORTEST: f64 = 2.0;
const COLOR: [f32; 4] = [1.0, 0.75, 0.2, 1.0];
const MM_IN_CM: f64 = 10.0;

/// The running tool, the choices in its panel, and the pixels of the stroke in work.
pub(in crate::runtime) struct StrokeTool {
    document: Option<DocumentId>,
    degree: String,
    tolerance: String,
    spans: String,
    stroke: Vec<[i32; 2]>,
}

impl Default for StrokeTool {
    fn default() -> Self {
        Self {
            document: None,
            degree: DEGREES[2].into(),
            tolerance: "1.0000".into(),
            spans: "2".into(),
            stroke: Vec::new(),
        }
    }
}

impl StrokeTool {
    fn edit(&mut self, name: &str, value: &PanelValue) -> bool {
        match (name, value) {
            (DEGREE, PanelValue::Choice(degree)) => self.degree.clone_from(degree),
            (TOLERANCE, PanelValue::Text(text)) => self.tolerance.clone_from(text),
            (SPANS, PanelValue::Text(text)) => self.spans.clone_from(text),
            (RESET, _) => {
                let document = self.document;
                *self = Self {
                    document,
                    ..Self::default()
                };
            }
            _ => return false,
        }
        true
    }

    /// The degree, the tolerance in mm, and the largest number of spans.
    fn limits(&self) -> Result<(usize, f64, usize), String> {
        let degree = self.degree.parse();
        let degree = degree.map_err(|_| format!("{DEGREE} {:?}: expected 1 to 7", self.degree))?;
        let tolerance = self.tolerance.trim().parse().ok();
        let tolerance = tolerance.filter(|it| TOLERANCES.contains(it));
        let spans = self.spans.trim().parse().ok();
        let spans = spans.filter(|it| SPAN_LIMITS.contains(it));
        Ok((
            degree,
            tolerance
                .ok_or_else(|| format!("{TOLERANCE} {:?}: expected 0.01 to 10", self.tolerance))?,
            spans.ok_or_else(|| format!("{SPANS} {:?}: expected 1 to 100", self.spans))?,
        ))
    }

    fn panel(&self) -> PropertyPanelSpec {
        let title = format!("{NAME} Options");
        let mut panel = PropertyPanelSpec::new(COMMAND, title.clone());
        panel.sections = vec![PanelSection {
            id: "stroke".into(),
            title,
            collapsed: false,
            controls: self.controls(),
        }];
        panel
    }

    fn controls(&self) -> Vec<PanelControlSpec> {
        vec![
            PanelControlSpec::EnumChoice {
                id: DEGREE.into(),
                label: DEGREE.into(),
                options: DEGREES.map(str::to_owned).to_vec(),
                selected: self.degree.clone(),
                radio: false,
            },
            number(TOLERANCE, &self.tolerance),
            number(SPANS, &self.spans),
            PanelControlSpec::Button {
                id: RESET.into(),
                label: RESET.into(),
                enabled: true,
            },
        ]
    }

    fn take_stroke(&mut self) -> Option<Vec<[i32; 2]>> {
        let stroke = std::mem::take(&mut self.stroke);
        let far = |at: &[i32; 2]| {
            let apart = [0, 1].map(|axis| f64::from(at[axis] - stroke[0][axis]));
            apart[0].hypot(apart[1]) >= SHORTEST
        };
        let is_drawn = stroke.len() >= FEWEST_PLACES && stroke.iter().any(far);
        is_drawn.then_some(stroke)
    }
}

fn number(name: &str, value: &str) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: name.into(),
        label: name.into(),
        value: value.into(),
        required: true,
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_stroke_command(&mut self, command: &str) -> Result<bool, String> {
        if command != COMMAND {
            return Ok(false);
        }
        front_part!(self).map_err(|cause| format!("{NAME}: {cause}"))?;
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.keypoint_drags.stroke = StrokeTool {
            document: self.workspace.active_document_id(),
            ..StrokeTool::default()
        };
        self.status_message = format!("{NAME}: {PROMPT}");
        let panel = self.frame.keypoint_drags.stroke.panel();
        self.shell.open_property_panel(panel);
        Ok(true)
    }

    pub(in crate::runtime) fn stroke_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        let runs = self.frame.keypoint_drags.stroke.document.is_some();
        runs && spec.is_some_and(|spec| spec.command_id == COMMAND)
    }

    /// `false` when another panel is open.
    pub(in crate::runtime) fn edit_stroke_panel(
        &mut self,
        field: &str,
        value: &PanelValue,
    ) -> bool {
        let is_known =
            self.stroke_panel_is_open() && self.frame.keypoint_drags.stroke.edit(field, value);
        if is_known {
            let panel = self.frame.keypoint_drags.stroke.panel();
            self.shell.update_property_panel(panel);
        }
        is_known
    }

    /// The strokes made their curves before OK.
    pub(in crate::runtime) fn commit_stroke_panel(&mut self, keep_open: bool) -> bool {
        let is_open = self.stroke_panel_is_open();
        if is_open && !keep_open {
            self.shell.close_property_panel();
            self.frame.keypoint_drags.stroke = StrokeTool::default();
        }
        is_open
    }

    pub(in crate::runtime) fn end_stroke_tool(&mut self) -> bool {
        let runs = self.frame.keypoint_drags.stroke.document.is_some();
        if runs {
            self.frame.keypoint_drags.stroke = StrokeTool::default();
            self.status_message = "Ready".into();
        }
        runs
    }

    pub(super) fn holds_stroke(&self) -> bool {
        !self.frame.keypoint_drags.stroke.stroke.is_empty()
    }

    /// Give the event to the tool; `true` when it must not go to other consumers.
    pub(super) fn try_route_stroke(&mut self, event: &ViewportEvent) -> bool {
        match event {
            ViewportEvent::Focus(false) | ViewportEvent::Mapped(false) => {
                self.frame.keypoint_drags.stroke.stroke.clear();
                false
            }
            ViewportEvent::Input(ViewportInput::Motion { position, .. }) => {
                self.holds_stroke() && self.add_stroke_place(*position)
            }
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed,
                position,
                ..
            }) => self.press_stroke(*pressed, *position),
            _ => false,
        }
    }

    fn press_stroke(&mut self, pressed: bool, position: [i32; 2]) -> bool {
        if !pressed {
            return self.holds_stroke() && self.end_stroke(position);
        }
        let front = self.workspace.active_document_id();
        let runs = self.frame.keypoint_drags.stroke.document;
        runs.is_some()
            && runs == front
            && !self.view_is_covered(position)
            && self.add_stroke_place(position)
    }

    fn add_stroke_place(&mut self, position: [i32; 2]) -> bool {
        let stroke = &mut self.frame.keypoint_drags.stroke.stroke;
        if stroke.last() != Some(&position) {
            stroke.push(position);
        }
        true
    }

    fn end_stroke(&mut self, position: [i32; 2]) -> bool {
        self.add_stroke_place(position);
        if let Some(stroke) = self.frame.keypoint_drags.stroke.take_stroke() {
            self.status_message = match self.curve_of_stroke(&stroke) {
                Ok(distance) => format!("{NAME}: {distance:.4} mm from the stroke. {PROMPT}"),
                Err(reason) => format!("{NAME}: {reason}"),
            };
        }
        true
    }

    /// Make the curve. The reply is its largest distance from the stroke in mm.
    fn curve_of_stroke(&mut self, stroke: &[[i32; 2]]) -> Result<f64, String> {
        let limits = self.frame.keypoint_drags.stroke.limits()?;
        let places = stroke
            .iter()
            .map(|pixel| self.place_in_working_plane(*pixel));
        let places = places.collect::<Result<Vec<_>, String>>()?;
        let (request, distance) = front_part!(self)?.stroke_curve(&places, limits)?;
        self.in_one_step(NAME, |rt| {
            rt.call_freeform_wire(METHOD_FEATURES_ADD, &request)
                .map(drop)
        })?;
        Ok(distance * MM_IN_CM)
    }

    /// The place at the pixel in the construction plane, or in the XY plane without one.
    pub(in crate::runtime) fn place_in_working_plane(
        &self,
        pixel: [i32; 2],
    ) -> Result<[f64; 3], String> {
        let plane = self.working_plane();
        let plane = plane.map_or([[0.0; 3], [0.0, 0.0, 1.0]], |it| [it.origin, it.normal]);
        self.place_in_plane(pixel, plane)
    }

    /// The place at the pixel in the plane with this origin and normal.
    pub(in crate::runtime) fn place_in_plane(
        &self,
        pixel: [i32; 2],
        [origin, normal]: [[f64; 3]; 2],
    ) -> Result<[f64; 3], String> {
        let (ray, _) = self.view_line_at(pixel)?;
        let depth = Vec3::dot(Vec3::sub(origin, ray.origin), normal);
        let reach = depth / Vec3::dot(ray.direction, normal);
        // A view along the plane has no place in it.
        match reach.is_finite() {
            true => Ok(std::array::from_fn(|axis| {
                ray.origin[axis] + ray.direction[axis] * reach
            })),
            false => Err("turn the view: the drawing plane is on its edge".into()),
        }
    }

    pub(super) fn show_stroke(&self, commands: &mut GuiCommandState) {
        let stroke = &self.frame.keypoint_drags.stroke.stroke;
        if stroke.len() > 1 {
            commands
                .gizmo_lines
                .push((stroke.clone(), COLOR, String::new()));
        }
    }
}

#[cfg(test)]
#[path = "stroke_tests.rs"]
mod tests;
