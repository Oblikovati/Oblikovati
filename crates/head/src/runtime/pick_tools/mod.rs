// SPDX-License-Identifier: GPL-2.0-only
//! The tools that select in the view: one table, one way to hit, and one way to change the
//! selection (#4405).
//!
//! Each tool is a row of [`TOOLS`]. The row tells what the tool takes; the pointer, the selection,
//! and the status line are the same for all of them.

mod bodies;
mod chain;
mod cv_net;
mod groups;
mod kinds;
mod layers;
mod locators;
mod loops;
mod members;
mod nets;
mod options;
mod panel;
mod pixel_window;
mod press;
mod references;
mod sets;
mod shaders;
mod spline_points;
mod steps;
mod surface_curves;
mod trims;

pub(super) use bodies::LIGHT;
pub(super) use cv_net::is_cv;

use super::DesktopRuntime;
use oblikovati_workspace::DocumentFiles;
use options::{PanelKind, PickOptions};

/// The items that a click or a box can take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Takes {
    Bodies(BodyKind),
    Vertices(CvGroup),
    /// All faces of a subdivision body that follow the clicked one.
    FaceLoop,
    /// All edges of a subdivision body that follow the clicked one.
    EdgeLoop,
    /// A measurement or a check in the view.
    Locators,
    /// The objects that follow the clicked one.
    Chain,
    /// A curve on a surface, or a segment of a trim.
    SurfaceCurves,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BodyKind {
    /// Each body that is not a template.
    Normal,
    /// A face of the body is in front of all other faces.
    Seen,
    Templates,
    Subdivision,
    /// A body with faces, and with it all bodies on its layer.
    Layer,
    /// A body with faces, and with it all bodies with the same appearance.
    Shader,
    /// Each body that is not a template, and with it all bodies of its selection set.
    Set,
    /// A body that the filters of Pick Component let through, also in a group.
    Component,
    /// A body from another file.
    Reference,
    /// A body that the mask of Pick Chain lets through.
    Chain,
}

/// The control vertices that one hit takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CvGroup {
    One,
    /// A place of a curve at a knot, and not a CV.
    EditPoint,
    /// The two ends of a hull segment, or an edge of a subdivision body.
    Segment,
    /// The four corners of a hull face, or a face of a subdivision body.
    Face,
    /// All CVs of a hull line.
    Row,
}

/// A selection tool.
#[derive(Debug, PartialEq, Eq)]
struct PickTool {
    command: &'static str,
    name: &'static str,
    takes: Takes,
}

impl PickTool {
    /// The controls of the panel of the tool; `None` for a tool that starts directly.
    const fn panel_kind(&self) -> Option<PanelKind> {
        match self.takes {
            Takes::Bodies(BodyKind::Normal) => Some(PanelKind::Objects),
            Takes::Bodies(BodyKind::Component) => Some(PanelKind::Components),
            Takes::Bodies(BodyKind::Reference) => Some(PanelKind::References),
            Takes::Vertices(CvGroup::One | CvGroup::EditPoint) => Some(PanelKind::Points),
            Takes::SurfaceCurves => Some(PanelKind::CurvesOnSurface),
            Takes::Chain => Some(PanelKind::Chain),
            _ => None,
        }
    }
}

const fn tool(command: &'static str, name: &'static str, takes: Takes) -> PickTool {
    PickTool {
        command,
        name,
        takes,
    }
}

const TOOLS: [PickTool; 19] = [
    tool("Select.PickChain", "Pick Chain", Takes::Chain),
    tool(
        "Select.PickComponent",
        "Pick Component",
        Takes::Bodies(BodyKind::Component),
    ),
    tool(
        "Select.PickReference",
        "Pick Reference",
        Takes::Bodies(BodyKind::Reference),
    ),
    tool(
        "Select.PickCurveOnSurface",
        "Pick Curve on Surface",
        Takes::SurfaceCurves,
    ),
    tool(
        "Select.PickEditPoint",
        "Pick Edit Point",
        Takes::Vertices(CvGroup::EditPoint),
    ),
    tool(
        "Select.PickObject",
        "Pick Object",
        Takes::Bodies(BodyKind::Normal),
    ),
    tool(
        "Select.PickVisible",
        "Pick Visible",
        Takes::Bodies(BodyKind::Seen),
    ),
    tool(
        "Select.PickTemplate",
        "Pick Template",
        Takes::Bodies(BodyKind::Templates),
    ),
    tool(
        "Select.PickSubdiv",
        "Pick Subdiv",
        Takes::Bodies(BodyKind::Subdivision),
    ),
    tool(
        "Select.PickByLayer",
        "Pick by Layer",
        Takes::Bodies(BodyKind::Layer),
    ),
    tool(
        "Select.PickByShader",
        "Pick by Shader",
        Takes::Bodies(BodyKind::Shader),
    ),
    tool(
        "Select.PickSet",
        "Pick Selection Set",
        Takes::Bodies(BodyKind::Set),
    ),
    tool("Select.PickCv", "Pick CV", Takes::Vertices(CvGroup::One)),
    tool(
        "Select.PickEdge",
        "Pick Edge",
        Takes::Vertices(CvGroup::Segment),
    ),
    tool(
        "Select.PickFace",
        "Pick Face",
        Takes::Vertices(CvGroup::Face),
    ),
    tool(
        "Select.PickHull",
        "Pick Hull",
        Takes::Vertices(CvGroup::Row),
    ),
    tool("Select.PickFaceLoop", "Pick Face Loop", Takes::FaceLoop),
    tool(
        "Select.PickSubdivEdgeLoop",
        "Pick Subdiv Edge Loop",
        Takes::EdgeLoop,
    ),
    // Its panel comes before the picks.
    tool("Select.PickLocator", "Pick Locator", Takes::Locators),
];

const PROMPT: &str = "Use mouse to pick / unpick: [Left Toggle] [Middle Add] [Right Unpick]";
const FACES_PROMPT: &str = "Use mouse to select surfaces, faces or shells to pick / unpick: [Left Toggle] [Middle Add] [Right Unpick]";
const NO_LOOP: &str = "Cannot select loop(s).";

/// How the items of a hit change the selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PickChange {
    Replace,
    /// Add the group, or remove it when all of it is selected.
    Toggle,
    Add,
    Unpick,
}

impl PickChange {
    fn apply(self, selected: &[String], hit: Vec<String>) -> Vec<String> {
        let is_complete = hit.iter().all(|item| selected.contains(item));
        let removes = self == Self::Unpick || (self == Self::Toggle && is_complete);
        let is_kept = |item: &&String| self != Self::Replace && !hit.contains(item);
        let mut items: Vec<_> = selected.iter().filter(is_kept).cloned().collect();
        if !removes {
            items.extend(hit);
        }
        items
    }
}

/// The running tool, the button that is down, and the CVs that the tools read.
#[derive(Default)]
pub(super) struct PickTools {
    tool: Option<&'static PickTool>,
    press: Option<press::BoxPress>,
    nets: nets::KnownNets,
    options: PickOptions,
    /// The pixels that the pointer went through while the lasso is on.
    lasso: Vec<pixel_window::Pixel>,
    /// The item from which Pick Chain started.
    chain_start: Option<String>,
    /// What the open question of Pick Selection Set does with the chosen set.
    set_change: Option<PickChange>,
}

impl PickTools {
    pub(super) fn stop(&mut self) {
        self.tool = None;
        self.press = None;
        self.options = PickOptions::default();
        self.chain_start = None;
    }

    fn takes(&self) -> Option<Takes> {
        self.tool.map(|tool| tool.takes)
    }

    pub(super) fn takes_templates(&self) -> bool {
        self.takes() == Some(Takes::Bodies(BodyKind::Templates))
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run a command of this module; `false` when `command` is another command.
    pub(super) fn try_pick_command(&mut self, command: &str) -> Result<bool, String> {
        if let Some(tool) = TOOLS.iter().find(|tool| tool.command == command) {
            self.start_pick_tool(tool);
            return Ok(true);
        }
        match command {
            "Select.PickAllObjects" => self.pick_all_objects()?,
            "Select.PickNothing" => self.show_picked(Vec::new()),
            "Select.Grow" => self.regroup_vertices(cv_net::CvNet::grown)?,
            "Select.Shrink" => self.regroup_vertices(cv_net::CvNet::shrunk)?,
            "Select.PickSubdivEdgeLoopFromEdge" => self.extend_picked_edges()?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn start_pick_tool(&mut self, tool: &'static PickTool) {
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.pick_tools.tool = Some(tool);
        self.open_pick_panel(tool);
        let has_faces = [BodyKind::Layer, BodyKind::Shader].map(Takes::Bodies);
        let prompt = if has_faces.contains(&tool.takes) {
            FACES_PROMPT
        } else {
            PROMPT
        };
        self.status_message = format!("{}: {prompt}", tool.name);
    }

    /// Let the clicks pick as the selection tool `command`, for a tool that has its own panel.
    pub(super) fn pick_as(&mut self, command: &str) {
        self.frame.pick_tools.stop();
        self.frame.pick_tools.tool = TOOLS.iter().find(|tool| tool.command == command);
    }

    /// Change the selection of the window by the items of one hit.
    fn change_picks(&mut self, hit: Vec<String>, change: PickChange) {
        let items = change.apply(self.selected_model_items(), hit);
        self.show_picked(items);
    }

    pub(in crate::runtime) fn show_picked(&mut self, items: Vec<String>) {
        let count = items.len();
        self.select_items(items);
        self.report_model_selection();
        if count > 0 && self.are_surfaces_picked() {
            let end = if count == 1 { "" } else { "s" };
            self.status_message = format!("{count} picked surface{end}");
        }
    }
}

#[cfg(test)]
mod tests;
