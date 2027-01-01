// SPDX-License-Identifier: GPL-2.0-only
//! Blend Curve Add Points: a click in the view inserts, adds, or removes a point of a curve that
//! goes through its points (#4405). The part does the geometry; this file finds what the click hits.

use super::{
    DesktopRuntime, blend_curve_tools::CurveTool, freeform_specs::choice,
    model_selection::ClickMode,
};
use oblikovati_api::wire::METHOD_FEATURES_EDIT;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};
use oblikovati_foundation::{Diagnostic, DocumentId, Severity, Vec3};
use oblikovati_workspace::DocumentFiles;
use serde_json::{Value, json};
use std::collections::BTreeSet;

const COMMAND: &str = "Surface.BlendCurveAddPoints";
const TITLE: &str = "Blend Curve Add Points";
const ACTION: &str = "action";
const INSERT: &str = "Insert blend points inside a blend curve";
const EXTEND: &str = "Add blend points to the end of a blend curve";
const REMOVE: &str = "Remove the picked blend point";
const HIDE: &str = "Hide or show the blend points of a curve";
/// How far from a point or a curve a click still takes it.
pub(super) const PICK_RADIUS_PIXELS: f64 = 8.0;
pub(super) const NO_PART: &str = "expected an open part";

/// A blend point and its place (cm).
pub(super) type PlacedPoint = (ActivePoint, [f64; 3]);

/// A blend point that a click selected.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ActivePoint {
    document: DocumentId,
    feature: u64,
    index: usize,
}

impl ActivePoint {
    /// The feature and the number of the point.
    pub(super) fn place(self) -> (u64, usize) {
        (self.feature, self.index)
    }
}

/// The state of the tool. The overlay depends on it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct BlendPointTool {
    active: Option<ActivePoint>,
}

fn panel() -> PropertyPanelSpec {
    let mut panel = PropertyPanelSpec::new(COMMAND, TITLE);
    panel.sections.push(PanelSection {
        id: "main".into(),
        title: "Blend Points".into(),
        collapsed: false,
        controls: vec![choice(ACTION, "Click", &[INSERT, EXTEND, REMOVE, HIDE])],
    });
    panel
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_blend_point_command(&mut self, command: &str) -> Result<bool, String> {
        let (panel, title) = match CurveTool::of(command) {
            Some(tool) => (tool.panel(), tool.title()),
            None if command == COMMAND => (panel(), TITLE),
            None => return Ok(false),
        };
        if !self.is_active_part() {
            return Err(format!("{title}: expected an active part"));
        }
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.blend_points = BlendPointTool::default();
        self.shell.open_property_panel(panel);
        self.status_message = "Click a blend curve".into();
        Ok(true)
    }

    pub(super) fn blend_point_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        spec.is_some_and(|spec| spec.command_id == COMMAND) || self.open_curve_tool().is_some()
    }

    /// Each click is complete, thus OK only closes the panel; only a lock comes with OK. `false`
    /// when another panel is open.
    pub(super) fn commit_blend_point_panel(&mut self, keep_open: bool) -> bool {
        let is_open = self.blend_point_panel_is_open();
        let is_done = match self.open_curve_tool() {
            Some(tool @ CurveTool::Planarize) => {
                let done = self.commit_curve_lock();
                self.report_blend_action(tool.title(), done)
            }
            _ => true,
        };
        if is_open && is_done && !keep_open {
            self.shell.close_property_panel();
        }
        is_open
    }

    /// Do the action of the panel at the pixel. The panel shows why an action is refused.
    pub(super) fn click_blend_point(
        &mut self,
        pixel: [i32; 2],
        mode: ClickMode,
    ) -> Result<(), String> {
        if let Some(tool) = self.open_curve_tool() {
            let done = self.click_with_curve_tool(tool, pixel, mode);
            self.report_blend_action(tool.title(), done);
            return Ok(());
        }
        let action = self.blend_point_action();
        let done = match action.as_str() {
            INSERT => self.insert_blend_point(pixel),
            EXTEND => self.extend_blend_curve(pixel),
            HIDE => self.toggle_blend_points(pixel),
            _ => self.remove_blend_point(pixel),
        };
        self.report_blend_action(&action, done);
        Ok(())
    }

    /// Show the result as the status, and a refusal also in the panel. `true` without a refusal.
    pub(super) fn report_blend_action(
        &mut self,
        action: &str,
        done: Result<String, String>,
    ) -> bool {
        self.shell.property_panel_mut().clear_diagnostics();
        let is_done = done.is_ok();
        self.status_message = done.unwrap_or_else(|cause| {
            let refusal = format!("{action}: refused: {cause}");
            let shown = Diagnostic::new(Severity::Error, COMMAND, &refusal);
            self.shell.property_panel_mut().push_diagnostic(shown);
            refusal
        });
        is_done
    }

    pub(super) fn blend_point_action(&self) -> String {
        let spec = self.shell.property_panel().active_spec();
        let mut controls = spec.into_iter().flat_map(|spec| &spec.sections);
        let chosen = controls.find_map(|section| match section.controls.first() {
            Some(PanelControlSpec::EnumChoice { selected, .. }) => Some(selected.clone()),
            _ => None,
        });
        chosen.unwrap_or_else(|| INSERT.into())
    }

    fn insert_blend_point(&mut self, pixel: [i32; 2]) -> Result<String, String> {
        let (ray, _) = self.view_line_at(pixel)?;
        let shown = self.visible_features()?;
        let part = self.workspace.active_document();
        let part = part.and_then(|it| it.as_part()).ok_or(NO_PART)?;
        let curves = part.document().blend_curves(&shown);
        let curves = curves.map_err(|cause| cause.to_string())?;
        let gap = |at| self.pixels_to(at, pixel);
        let line = [ray.origin, ray.direction];
        let (feature, args) = curves.inserted(line, gap, PICK_RADIUS_PIXELS)?;
        self.edit_blend_curve(feature, args)
    }

    fn toggle_blend_points(&mut self, pixel: [i32; 2]) -> Result<String, String> {
        let (ray, _) = self.view_line_at(pixel)?;
        let shown = self.visible_features()?;
        let front = self.workspace.active_document().ok_or(NO_PART)?;
        let (document, part) = (front.id(), front.as_part().ok_or(NO_PART)?);
        let curves = part.document().blend_curves(&shown);
        let curves = curves.map_err(|cause| cause.to_string())?;
        let gap = |at| self.pixels_to(at, pixel);
        let feature = curves.curve_at([ray.origin, ray.direction], gap, PICK_RADIUS_PIXELS)?;
        let toggled = self
            .workspace
            .edit_part(document, "Blend Point Visibility", |part| {
                part.toggle_blend_points(feature)
            });
        let (is_shown, _) = toggled.map_err(|cause| cause.to_string())?;
        let word = if is_shown { "shown" } else { "hidden" };
        Ok(format!("The blend points of the curve are {word}"))
    }

    /// The first click selects an end, and each subsequent click makes the curve longer there.
    fn extend_blend_curve(&mut self, pixel: [i32; 2]) -> Result<String, String> {
        let points = self.blend_points()?;
        if let Some(point) = self.blend_point_at(&points, pixel) {
            self.frame.blend_points.active = Some(point);
            return Ok("Click the place of the new end".into());
        }
        let (end, from) = self.active_end(&points)?;
        let at = self.place_beside(from, pixel)?;
        let part = self.workspace.active_document();
        let part = part.and_then(|it| it.as_part()).ok_or(NO_PART)?;
        let curves = part.document().blend_curves(&[end.feature].into());
        let curves = curves.map_err(|cause| cause.to_string())?;
        let args = curves.extended((end.feature, end.index), at)?;
        let done = self.edit_blend_curve(end.feature, args)?;
        let index = if end.index == 0 { 0 } else { end.index + 1 };
        self.frame.blend_points.active = Some(ActivePoint { index, ..end });
        Ok(done)
    }

    fn active_end(&self, points: &[PlacedPoint]) -> Result<PlacedPoint, String> {
        let active = self.active_blend_point();
        let end = points.iter().find(|(point, _)| Some(*point) == active);
        let end = end.ok_or("expected a click on an end of a blend curve first")?;
        Ok(*end)
    }

    fn remove_blend_point(&mut self, pixel: [i32; 2]) -> Result<String, String> {
        let points = self.blend_points()?;
        let point = self.blend_point_at(&points, pixel);
        let point = point.ok_or("expected a click on a blend point")?;
        let part = self.workspace.active_document();
        let part = part.and_then(|it| it.as_part()).ok_or(NO_PART)?;
        let curves = part.document().blend_curves(&[point.feature].into());
        let curves = curves.map_err(|cause| cause.to_string())?;
        let args = curves.without(point.feature, &[point.index])?;
        self.edit_blend_curve(point.feature, args)
    }

    fn edit_blend_curve(&mut self, feature: u64, args: Value) -> Result<String, String> {
        let count = args["points"].as_array().map_or(0, Vec::len);
        let edit = json!({ "id": feature, "args": args });
        self.call_freeform_wire(METHOD_FEATURES_EDIT, &edit)?;
        self.frame.blend_points.active = None;
        Ok(format!("The blend curve has {count} blend points"))
    }

    /// The place at the pixel in the plane through `from` that is parallel to the screen.
    pub(in crate::runtime) fn place_beside(
        &self,
        from: [f64; 3],
        pixel: [i32; 2],
    ) -> Result<[f64; 3], String> {
        let (ray, _) = self.view_line_at(pixel)?;
        let mirror = self.view_mirror();
        let camera = [self.current_camera.eye, self.current_camera.target];
        let [eye, target] = camera.map(|at| mirror.shown_point(at));
        let view = Vec3::sub(target, eye);
        let depth = Vec3::dot(Vec3::sub(from, ray.origin), view);
        let along = depth / Vec3::dot(ray.direction, view);
        Ok(Vec3::add(ray.origin, Vec3::scale(ray.direction, along)))
    }

    pub(super) fn pixels_to(&self, at: [f64; 3], pixel: [i32; 2]) -> f64 {
        let shown = self.view_pixel(self.view_mirror().shown_point(at));
        shown.map_or(f64::INFINITY, |[x, y]| {
            f64::from(x - pixel[0]).hypot(f64::from(y - pixel[1]))
        })
    }

    /// The blend point that is nearest to the pixel.
    pub(super) fn blend_point_at(
        &self,
        points: &[PlacedPoint],
        pixel: [i32; 2],
    ) -> Option<ActivePoint> {
        let gaps = points.iter();
        let gaps = gaps.map(|(point, at)| (self.pixels_to(*at, pixel), *point));
        let nearest = gaps.min_by(|a, b| a.0.total_cmp(&b.0));
        let hit = nearest.filter(|(gap, _)| *gap <= PICK_RADIUS_PIXELS);
        hit.map(|(_, point)| point)
    }

    /// The points of the visible blend curves. A tool that picks points also shows the hidden ones.
    pub(super) fn blend_points(&mut self) -> Result<Vec<PlacedPoint>, String> {
        let shown = self.visible_features()?;
        let front = self.workspace.active_document().ok_or(NO_PART)?;
        let (document, part) = (front.id(), front.as_part().ok_or(NO_PART)?);
        let curves = match self.open_curve_tool() {
            Some(_) => part.document().blend_curves(&shown),
            None => part.document().shown_blend_curves(&shown),
        };
        let curves = curves.map_err(|cause| cause.to_string())?;
        let point = |(feature, index, at)| {
            let point = ActivePoint {
                document,
                feature,
                index,
            };
            (point, at)
        };
        Ok(curves.points().map(point).collect())
    }

    /// The features with a visible body. A hidden curve does not take a click.
    pub(super) fn visible_features(&mut self) -> Result<BTreeSet<u64>, String> {
        let bodies = self.listed_bodies()?.into_iter();
        let shown = bodies.filter(|body| body.visible);
        Ok(shown.map(|body| body.feature_id).collect())
    }

    /// The end that a click selected, when its document is in front.
    fn active_blend_point(&self) -> Option<ActivePoint> {
        let front = self.workspace.active_document_id();
        let active = self.frame.blend_points.active;
        active.filter(|point| Some(point.document) == front)
    }

    /// What the overlay shows of the tool; `None` while its panel is closed.
    pub(super) fn shown_blend_tool(&self) -> Option<BlendPointTool> {
        let is_open = self.blend_point_panel_is_open();
        is_open.then(|| self.frame.blend_points.clone())
    }

    /// The places of the free blend points, and the places of the active and the picked ones.
    pub(super) fn blend_point_marks(&mut self) -> Result<[Vec<[f64; 3]>; 2], String> {
        let active = self.active_blend_point();
        let picked = self.picked_blend_points();
        let is_picked = |point: &ActivePoint| {
            let picked = picked.get(&point.feature);
            picked.is_some_and(|points| points.contains(&point.index))
        };
        let points = self.blend_points()?.into_iter();
        let (active, free): (Vec<_>, Vec<_>) =
            points.partition(|(point, _)| Some(*point) == active || is_picked(point));
        Ok([free, active].map(|found| found.into_iter().map(|it| it.1).collect()))
    }
}

#[cfg(test)]
#[path = "blend_points_tests.rs"]
mod tests;
