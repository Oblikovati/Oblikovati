// SPDX-License-Identifier: GPL-2.0-only
//! Curve tools without options (#4405). Some work on all selected curves at once; without a
//! selection the user clicks the curves, and Enter starts the work. The others work on one curve.

mod add_points;
mod piece_names;
mod reverse;
mod sections;

use crate::runtime::{
    DesktopRuntime, model_selection::ClickMode, shell_actions::body_visibility::is_picked,
    shell_actions::requests::WireRequest,
};
use oblikovati_api::wire::{BodyInfo, FeatureInfo, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::DocumentId;
use oblikovati_gui::GuiCommandState;
use oblikovati_workspace::DocumentFiles;
use serde_json::{Value, json};

/// The contract has no name for this kind.
const KIND_DETACH: &str = "detach";

/// The evaluated part in front.
macro_rules! evaluated_front {
    ($runtime:expr) => {{
        let front = $runtime.workspace.active_document_id();
        let front = front.ok_or_else(|| $crate::runtime::blend_points::NO_PART.to_owned())?;
        let part = $runtime.workspace.evaluate_part(front);
        part.map_err(|cause| cause.to_string())
    }};
}
use evaluated_front;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CurveWork {
    BreakAtInflections,
    IntersectAndDetach,
    SortSections,
    AddPoints,
    Reverse,
}

/// The command, the name, and the prompt of each tool.
const TOOLS: [(CurveWork, [&str; 3]); 5] = [
    (
        CurveWork::BreakAtInflections,
        [
            "Surface.BreakAtInflections",
            "Break Curve at Inflections",
            "Pick curves to break at inflections, then press Enter",
        ],
    ),
    (
        CurveWork::IntersectAndDetach,
        [
            "Surface.IntersectAndDetach",
            "Intersect Curves and Detach",
            "Pick the curves that cross each other, then press Enter",
        ],
    ),
    (
        CurveWork::SortSections,
        [
            "Surface.SortSections",
            "Sort Sections",
            "Pick the section curves, then press Enter",
        ],
    ),
    (
        CurveWork::AddPoints,
        [
            "Surface.CurveAddPoints",
            "Add Points",
            "Click the places of the new points",
        ],
    ),
    (
        CurveWork::Reverse,
        [
            "Surface.ReverseCurve",
            "Reverse Curve",
            "Select an object to examine tangents (direction is shown before reversing)",
        ],
    ),
];

impl CurveWork {
    fn texts(self) -> [&'static str; 3] {
        let mut tools = TOOLS.iter();
        let own = tools.find(|(work, _)| *work == self);
        own.map_or(TOOLS[0].1, |(_, texts)| *texts)
    }

    fn name(self) -> &'static str {
        self.texts()[1]
    }

    fn request(self) -> String {
        format!("{}: {}", self.name(), self.texts()[2])
    }

    /// The tool works on all picked curves together.
    fn takes_many(self) -> bool {
        !matches!(self, Self::AddPoints | Self::Reverse)
    }
}

/// The running tool, its document, and the curve that it works on.
#[derive(Default)]
pub(in crate::runtime) struct CurveTools {
    running: Option<(CurveWork, DocumentId)>,
    extended: Option<add_points::ExtendedCurve>,
    shown: Option<reverse::ShownDirection>,
}

impl CurveTools {
    pub(in crate::runtime) fn stop(&mut self) {
        *self = Self::default();
    }
}

/// A curve of its own, and not an edge of a surface or of a solid.
fn is_curve(body: &BodyInfo) -> bool {
    let has = |keys: &Option<Vec<String>>| keys.as_ref().is_some_and(|keys| !keys.is_empty());
    !has(&body.face_keys) && has(&body.edge_keys)
}

fn edges_of(body: &BodyInfo) -> &[String] {
    body.edge_keys.as_deref().unwrap_or_default()
}

fn counted(count: usize, what: &str) -> String {
    let end = if count == 1 { "" } else { "s" };
    format!("{count} {what}{end}")
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run a command of this module; `false` when `command` is another command, or when the front
    /// document is no part.
    pub(in crate::runtime) fn try_curve_tool_command(
        &mut self,
        command: &str,
    ) -> Result<bool, String> {
        let tool = TOOLS.iter().find(|(_, texts)| texts[0] == command);
        let front = self.workspace.active_document();
        let part = front.filter(|document| document.as_part().is_some());
        let (Some((work, _)), Some(document)) = (tool, part.map(|it| it.id())) else {
            return Ok(false);
        };
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.curve_tools = CurveTools {
            running: Some((*work, document)),
            ..CurveTools::default()
        };
        self.status_message = work.request();
        self.start_curve_work(*work)?;
        Ok(true)
    }

    /// Use the curves that are selected already.
    fn start_curve_work(&mut self, work: CurveWork) -> Result<(), String> {
        let picked = self.picked_curves()?;
        if work == CurveWork::AddPoints {
            return self.start_add_points(picked.first());
        }
        if picked.is_empty() {
            return Ok(());
        }
        self.frame.curve_tools.stop();
        self.change_curves(work, &picked)
    }

    fn change_curves(&mut self, work: CurveWork, picked: &[BodyInfo]) -> Result<(), String> {
        let done = match work {
            CurveWork::SortSections => self.sort_sections(picked),
            CurveWork::Reverse => self.reverse_curves(picked),
            _ => self.divide_curves(work, picked),
        };
        self.status_message = format!("{}: {}", work.name(), done?);
        self.clear_picked_items()
    }

    fn picked_curves(&mut self) -> Result<Vec<BodyInfo>, String> {
        let mut picked = self.picked_bodies()?;
        picked.retain(is_curve);
        Ok(picked)
    }

    /// Divide each curve at its inflections, or where the curves cross.
    fn divide_curves(&mut self, work: CurveWork, picked: &[BodyInfo]) -> Result<String, String> {
        let edges: Vec<String> = picked.iter().flat_map(edges_of).cloned().collect();
        let part = evaluated_front!(self)?;
        let (divisions, none) = match work {
            CurveWork::BreakAtInflections => {
                (part.inflection_divisions(&edges)?, "no inflections found")
            }
            _ => (part.crossing_divisions(&edges)?, "no intersections"),
        };
        let count: usize = divisions.iter().map(Vec::len).sum();
        if count == 0 {
            return Ok(none.into());
        }
        self.in_one_step(work.name(), |rt| rt.make_divisions(picked, &divisions))?;
        Ok(counted(count, "division"))
    }

    /// Divide the curves at the places of `divisions`, one list for each edge of each curve.
    fn make_divisions(
        &mut self,
        picked: &[BodyInfo],
        divisions: &[Vec<f64>],
    ) -> Result<(), String> {
        let mut divisions = divisions.iter();
        let mut made = Vec::new();
        for curve in picked {
            let cuts = edges_of(curve).iter().zip(&mut divisions);
            made.push((curve.name.clone(), self.divide_edges(cuts)?));
        }
        self.name_pieces(&made)
    }

    /// Divide the edges of one curve, and give the features that did it.
    fn divide_edges<'a>(
        &mut self,
        cuts: impl Iterator<Item = (&'a String, &'a Vec<f64>)>,
    ) -> Result<Vec<u64>, String> {
        let mut made = Vec::new();
        for (edge, places) in cuts {
            made.extend(self.divide_curve(edge, places)?);
        }
        Ok(made)
    }

    /// Each division leaves a first piece, which is the source of the next division. The features
    /// are in the order of the divisions.
    fn divide_curve(&mut self, edge: &str, places: &[f64]) -> Result<Vec<u64>, String> {
        let mut curve = json!({ "referenceKey": edge });
        let mut features = Vec::new();
        for at in places {
            let args = json!({ "curve": curve, "at": at });
            let made = self.add_curve_feature(KIND_DETACH, &args)?;
            curve = json!({ "featureId": made });
            features.push(made);
        }
        Ok(features)
    }

    /// Add a feature, and give its number.
    fn add_curve_feature(&mut self, kind: &str, args: &Value) -> Result<u64, String> {
        let request = json!({ "kind": kind, "args": args });
        let reply = self.request_reply(&WireRequest::new(METHOD_FEATURES_ADD, &request)?)?;
        let made: FeatureInfo = serde_json::from_slice(&reply).map_err(|cause| {
            format!("{METHOD_FEATURES_ADD} {kind}: expected a feature: {cause}")
        })?;
        Ok(made.id)
    }

    fn edit_curve_feature(&mut self, id: u64, args: &Value) -> Result<(), String> {
        let edit = json!({ "id": id, "args": args });
        self.run_request(&WireRequest::new(METHOD_FEATURES_EDIT, &edit)?)
    }

    /// Give a click to the tool; `false` when no tool runs here or a panel is at the cursor.
    pub(in crate::runtime) fn try_route_curve_tool_click(&mut self, position: [i32; 2]) -> bool {
        let front = self.workspace.active_document_id();
        let Some((work, document)) = self.frame.curve_tools.running else {
            return false;
        };
        if Some(document) != front || self.view_is_covered(position) {
            return false;
        }
        let done = match work {
            CurveWork::AddPoints => self.add_point_at(position),
            CurveWork::Reverse => self.reverse_at(position),
            _ => self.toggle_curve_at(position),
        };
        if let Err(reason) = done {
            self.status_message = format!("{}: {reason}", work.name());
        }
        true
    }

    fn toggle_curve_at(&mut self, position: [i32; 2]) -> Result<(), String> {
        let Some((item, _)) = self
            .edge_item_at(position)?
            .filter(|(_, body)| is_curve(body))
        else {
            return Err("expected a click on a curve".into());
        };
        self.click_model_item(item, ClickMode::Toggle);
        Ok(())
    }

    /// The edge at the pixel as an item of the selection, and its body.
    fn edge_item_at(&mut self, position: [i32; 2]) -> Result<Option<(String, BodyInfo)>, String> {
        let Some(item) = self.item_at(SelectorKind::Edge, position)? else {
            return Ok(None);
        };
        let items = [item];
        let mut bodies = self.listed_bodies()?.into_iter();
        let body = bodies.find(|body| is_picked(body, &items));
        let [item] = items;
        Ok(body.map(|body| (item, body)))
    }

    /// Enter starts the work on the picked curves; `false` when no such tool waits for it.
    pub(in crate::runtime) fn confirm_curve_tool(&mut self) -> bool {
        let running = self.frame.curve_tools.running;
        let Some((work, _)) = running.filter(|(work, _)| work.takes_many()) else {
            return false;
        };
        let done = self.picked_curves().and_then(|picked| {
            if picked.is_empty() {
                self.status_message = work.request();
                return Ok(());
            }
            self.change_curves(work, &picked)?;
            self.frame.curve_tools.stop();
            Ok(())
        });
        if let Err(reason) = done {
            self.status_message = format!("{}: {reason}", work.name());
        }
        true
    }

    pub(in crate::runtime) fn end_curve_tool(&mut self) -> bool {
        let runs = self.frame.curve_tools.running.is_some();
        if runs {
            self.frame.curve_tools.stop();
            self.status_message = "Ready".into();
        }
        runs
    }

    pub(in crate::runtime) fn apply_curve_tool(&self, commands: &mut GuiCommandState) {
        self.show_curve_direction(commands);
    }
}

#[cfg(test)]
#[path = "curve_tools_tests.rs"]
mod tests;
