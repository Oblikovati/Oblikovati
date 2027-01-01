// SPDX-License-Identifier: GPL-2.0-only
//! The tools of a blend curve that have a small panel and work with clicks: Pick Blend Point,
//! Blend Pt Make Master, Blend Curve Edit, and Blend Curve Planarize (#4405). The part does the
//! geometry; this file finds what the user means and sends the changes.

use super::{
    DesktopRuntime,
    blend_points::PICK_RADIUS_PIXELS,
    freeform_specs::{choice, note},
    model_selection::ClickMode,
};
use oblikovati_api::wire::{
    BodyInfo, METHOD_FEATURES_ADD, METHOD_FEATURES_DELETE, METHOD_FEATURES_EDIT,
    METHOD_FEATURES_REORDER,
};
use oblikovati_command_core::{ModelItem, PanelControlSpec, PanelSection, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;
use serde_json::json;
use std::collections::BTreeMap;

const LOCKED: &str = "The blend curve is locked to the plane";
const UNLOCKED: &str = "The blend curve is free from its plane";

/// The levels of Constraint Continuity. The names in small letters are the ones of the API.
const LEVELS: [&str; 4] = ["G0", "G1", "G2", "G3"];

/// A method of the API and its arguments.
type Request = (&'static str, serde_json::Value);

/// A tool with its command, its title, and the text of its panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CurveTool {
    Pick,
    MakeMaster,
    Edit,
    Planarize,
    Continuity,
    Detach,
}

const TOOLS: [(CurveTool, &str, &str, &str); 6] = [
    (
        CurveTool::Pick,
        "Surface.PickBlendPoint",
        "Pick Blend Point",
        "Click a blend point, or drag a box around blend points. Delete removes them.",
    ),
    (
        CurveTool::MakeMaster,
        "Surface.BlendPointMakeMaster",
        "Blend Pt Make Master",
        "Click a point that two blend curves share. The curve that follows becomes the master.",
    ),
    (
        CurveTool::Edit,
        "Surface.BlendCurveEdit",
        "Blend Curve Edit",
        "Drag a square to move an end along its curve. Drag the end of a tangent to change its length.",
    ),
    (
        CurveTool::Planarize,
        "Surface.BlendCurvePlanarize",
        "Blend Curve Planarize",
        "Select a blend curve and, with Ctrl, a plane to lock the curve to the plane. Select only a \
         locked curve to unlock it.",
    ),
    (
        CurveTool::Continuity,
        "Surface.BlendConstraintContinuity",
        "Constraint Continuity",
        "Choose the continuity, and click an attached blend point.",
    ),
    (
        CurveTool::Detach,
        "Surface.BlendConstraintDetach",
        "Detach Constraint",
        "Click an attached blend point. It keeps its place and does not follow the other curve.",
    ),
];

/// The document of the part in front. This crate does not depend on the crate of the part, thus a
/// function cannot name the type that it returns.
macro_rules! front_part {
    ($runtime:expr) => {{
        let front = $runtime.workspace.active_document();
        let part = front.and_then(|it| it.as_part());
        part.map(|part| part.document())
            .ok_or_else(|| $crate::runtime::blend_points::NO_PART.to_owned())
    }};
}
pub(super) use front_part;

impl CurveTool {
    pub(super) fn of(command: &str) -> Option<Self> {
        let mut tools = TOOLS.iter();
        tools.find(|(_, own, ..)| *own == command).map(|it| it.0)
    }

    pub(super) fn title(self) -> &'static str {
        let mut tools = TOOLS.iter();
        let own = tools.find(|(tool, ..)| *tool == self);
        own.map_or("", |(_, _, title, _)| title)
    }

    /// The setting that the next click applies.
    fn choice(self) -> Option<PanelControlSpec> {
        let is_continuity = self == Self::Continuity;
        is_continuity.then(|| choice("continuity", "Continuity", &LEVELS))
    }

    pub(super) fn panel(self) -> PropertyPanelSpec {
        let mut tools = TOOLS.iter();
        let own = tools.find(|(tool, ..)| *tool == self);
        let (_, command, title, text) = own.unwrap_or(&TOOLS[0]);
        let mut panel = PropertyPanelSpec::new(*command, *title);
        panel.sections.push(PanelSection {
            id: "main".into(),
            title: "Blend Curve".into(),
            collapsed: false,
            controls: self
                .choice()
                .into_iter()
                .chain([note("hint", text)])
                .collect(),
        });
        panel
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The tool whose panel is open.
    pub(super) fn open_curve_tool(&self) -> Option<CurveTool> {
        let spec = self.shell.property_panel().active_spec()?;
        CurveTool::of(&spec.command_id)
    }

    /// Do the action of the tool at the pixel; the text is the status.
    pub(super) fn click_with_curve_tool(
        &mut self,
        tool: CurveTool,
        pixel: [i32; 2],
        mode: ClickMode,
    ) -> Result<String, String> {
        match tool {
            CurveTool::Pick => self.pick_blend_point(pixel, mode),
            CurveTool::MakeMaster => self.make_blend_master(pixel),
            // The pointer events move the handles; a click beside them does nothing.
            CurveTool::Edit => Ok("Drag a handle of the blend curve".into()),
            CurveTool::Planarize => self.select_curve_to_lock(pixel, mode),
            CurveTool::Continuity | CurveTool::Detach => self.change_attachment(tool, pixel),
        }
    }

    /// Change the attached blend point that is nearest to the pixel. A free point has only G0.
    fn change_attachment(&mut self, tool: CurveTool, pixel: [i32; 2]) -> Result<String, String> {
        let (edit, done) = self.attachment_edit(tool, pixel)?;
        self.call_freeform_wire(edit.0, &edit.1)?;
        Ok(done)
    }

    fn attachment_edit(
        &mut self,
        tool: CurveTool,
        pixel: [i32; 2],
    ) -> Result<(Request, String), String> {
        let shown = self.visible_features()?;
        let gap = |at| self.pixels_to(at, pixel);
        let point = front_part!(self)?.nearest_attachment(&shown, gap, PICK_RADIUS_PIXELS);
        let point = point.map_err(|cause| cause.to_string())?;
        let level = self.blend_point_action();
        let (args, done) = match tool {
            CurveTool::Detach => (point.detached(), "The blend point is free".into()),
            _ => (
                point.with_continuity(&level.to_lowercase()),
                format!("The blend point has the continuity {level}"),
            ),
        };
        let args = args.map_err(|cause| cause.to_string())?;
        Ok((edit_request(&(point.feature(), args)), done))
    }

    fn select_curve_to_lock(&mut self, pixel: [i32; 2], mode: ClickMode) -> Result<String, String> {
        if let Some(item) = self.filtered_item_at(pixel)? {
            self.click_model_item(item, mode);
        }
        Ok("Press OK to lock or to unlock the blend curve".into())
    }

    fn pick_blend_point(&mut self, pixel: [i32; 2], mode: ClickMode) -> Result<String, String> {
        let items = self.pickable_blend_points()?.into_iter();
        let gaps = items.map(|(item, at)| (self.pixels_to(at, pixel), item));
        let nearest = gaps.min_by(|a, b| a.0.total_cmp(&b.0));
        match nearest.filter(|(gap, _)| *gap <= PICK_RADIUS_PIXELS) {
            Some((_, item)) => self.click_model_item(item, mode),
            None => return Err("expected a click on a blend point".into()),
        }
        Ok(self.picked_points_text())
    }

    fn picked_points_text(&self) -> String {
        let count = self
            .picked_blend_points()
            .values()
            .map(Vec::len)
            .sum::<usize>();
        format!("{count} blend point(s) picked")
    }

    fn pickable_blend_points(&mut self) -> Result<Vec<(String, [f64; 3])>, String> {
        let shown = self.visible_features()?;
        let curves = front_part!(self)?.blend_curves(&shown);
        curves
            .map(|curves| curves.pick_items())
            .map_err(|cause| cause.to_string())
    }

    /// Select all blend points in the box between two pixels.
    pub(super) fn box_blend_points(&mut self, corners: [[i32; 2]; 2]) -> Result<String, String> {
        let is_inside = |at: [i32; 2]| {
            [0, 1].iter().all(|axis| {
                let sides = corners.map(|corner| corner[*axis]);
                (sides[0].min(sides[1])..=sides[0].max(sides[1])).contains(&at[*axis])
            })
        };
        let items = self.pickable_blend_points()?.into_iter();
        let shown = items.filter(|(_, at)| {
            let at = self.view_mirror().shown_point(*at);
            self.view_pixel(at).is_some_and(is_inside)
        });
        let picked: Vec<String> = shown.map(|(item, _)| item).collect();
        self.clear_model_items();
        for item in picked {
            self.click_model_item(item, ClickMode::Toggle);
        }
        Ok(self.picked_points_text())
    }

    /// The numbers of the selected blend points of each curve.
    pub(super) fn picked_blend_points(&self) -> BTreeMap<u64, Vec<usize>> {
        let mut picked: BTreeMap<u64, Vec<usize>> = BTreeMap::new();
        let Ok(part) = front_part!(self) else {
            return picked;
        };
        let items = self.selected_model_items().iter();
        for (feature, index) in items.filter_map(|item| part.blend_point_of(item)) {
            picked.entry(feature).or_default().push(index);
        }
        picked
    }

    /// Remove the selected blend points from their curves, as one undo step.
    pub(super) fn delete_picked_blend_points(&mut self) -> Result<String, String> {
        let picked = self.picked_blend_points();
        let curves = front_part!(self)?.blend_curves(&picked.keys().copied().collect());
        let curves = curves.map_err(|cause| cause.to_string())?;
        let edits = picked.iter().map(|(feature, points)| {
            let args = curves.without(*feature, points)?;
            Ok(json!({ "id": feature, "args": args }))
        });
        let edits = edits.collect::<Result<Vec<_>, String>>()?;
        self.as_one_step("Delete Blend Points", |runtime| {
            edits.iter().try_for_each(|edit| {
                let done = runtime.call_freeform_wire(METHOD_FEATURES_EDIT, edit);
                done.map(|_| ())
            })
        })?;
        self.clear_model_items();
        Ok("The blend points are deleted".into())
    }

    fn make_blend_master(&mut self, pixel: [i32; 2]) -> Result<String, String> {
        let points = self.blend_points()?;
        let point = self.blend_point_at(&points, pixel);
        let point = point.ok_or("expected a click on a blend point")?.place();
        let shown = self.visible_features()?;
        let change = front_part!(self)?.master_change(&shown, point);
        let change = change.map_err(|cause| cause.to_string())?;
        let (moved, index) = change.moved;
        let requests = [
            edit_request(&change.freed),
            (
                METHOD_FEATURES_REORDER,
                json!({ "id": moved, "newIndex": index }),
            ),
            edit_request(&change.attached),
        ];
        self.send_as_one_step(CurveTool::MakeMaster.title(), &requests)?;
        Ok("The point of the other blend curve follows now".into())
    }

    fn send_as_one_step(
        &mut self,
        title: &str,
        requests: &[(&str, serde_json::Value)],
    ) -> Result<(), String> {
        self.as_one_step(title, |runtime| {
            requests
                .iter()
                .try_for_each(|(method, body)| runtime.call_freeform_wire(method, body).map(|_| ()))
        })
    }

    /// Lock the selected curve to the selected plane, or unlock a locked curve.
    pub(super) fn commit_curve_lock(&mut self) -> Result<String, String> {
        let (curves, planes) = self.selected_curves_and_planes()?;
        let ([curve], [] | [_]) = (curves.as_slice(), planes.as_slice()) else {
            return Err(format!(
                "expected one blend curve and at most one plane, got {} and {}",
                curves.len(),
                planes.len()
            ));
        };
        let (requests, done) = self.lock_requests(*curve, planes.first())?;
        self.send_as_one_step(CurveTool::Planarize.title(), &requests)?;
        self.clear_model_items();
        Ok(done.into())
    }

    fn lock_requests(
        &self,
        curve: u64,
        plane: Option<&String>,
    ) -> Result<(Vec<Request>, &'static str), String> {
        let unlock = front_part!(self)?.unlocked_curve(curve);
        match (unlock.map_err(|cause| cause.to_string())?, plane) {
            (Some(unlock), None) => {
                let edit = unlock.edit.iter().map(edit_request);
                let delete = (METHOD_FEATURES_DELETE, json!({ "id": unlock.removed }));
                Ok((edit.chain([delete]).collect(), UNLOCKED))
            }
            (None, Some(plane)) => {
                let lock = (METHOD_FEATURES_ADD, lock_request(curve, plane));
                Ok((vec![lock], LOCKED))
            }
            (Some(_), Some(_)) => Err("the curve is locked; unlock it first".into()),
            (None, None) => Err("expected also a plane for a curve without a lock".into()),
        }
    }

    fn selected_curves_and_planes(&mut self) -> Result<(Vec<u64>, Vec<String>), String> {
        let items = self.selected_model_items().to_vec();
        let bodies = self.listed_bodies()?;
        let (mut curves, mut planes) = (Vec::new(), Vec::new());
        for item in items {
            match ModelItem::of(&item) {
                ModelItem::FeatureRow(id) if self.is_plane(id) => {
                    planes.push(format!("plane/{id}"));
                }
                ModelItem::FeatureRow(id) => curves.push(id),
                read => match read.geometry() {
                    Some(edge) => curves.extend(owner_of_edge(&bodies, edge.key)),
                    None => planes.push(item),
                },
            }
        }
        Ok((curves, planes))
    }

    fn is_plane(&self, id: u64) -> bool {
        let part = front_part!(self);
        part.is_ok_and(|part| {
            let mut features = part.features().features().iter();
            let feature = features.find(|it| it.id().0 == id);
            feature.is_some_and(|it| it.definition().kind() == "work-plane")
        })
    }
}

fn owner_of_edge(bodies: &[BodyInfo], edge: &str) -> Option<u64> {
    let has_edge = |keys: &Vec<String>| keys.iter().any(|key| key == edge);
    let mut bodies = bodies.iter();
    let owner = bodies.find(|it| it.edge_keys.as_ref().is_some_and(has_edge));
    owner.map(|body| body.feature_id)
}

fn edit_request((id, args): &(u64, serde_json::Value)) -> Request {
    (METHOD_FEATURES_EDIT, json!({ "id": id, "args": args }))
}

/// The locked curve takes the place of its source.
fn lock_request(curve: u64, plane: &str) -> serde_json::Value {
    json!({ "kind": "planarizeCurve", "args": {
        "curve": { "featureId": curve },
        "projection": "plane",
        "plane": plane,
        "keepOriginals": false
    } })
}

#[cfg(test)]
#[path = "blend_curve_tools_tests.rs"]
mod tests;
