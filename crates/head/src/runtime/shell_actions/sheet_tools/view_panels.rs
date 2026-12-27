// SPDX-License-Identifier: GPL-2.0-only
//! Clicks on the sheet for the panels of the view commands, for example Base View (#4399).
//!
//! The first selection field of the panel that is empty tells what a click selects. After all
//! fields are full, a click moves the last one, and OK makes the view.

use super::{
    base_view::BASE_VIEW,
    items,
    pick::{self, Need, Shape, distance},
    section,
    sketch_use::sketch_pick,
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::CommandLineResult;
use oblikovati_command_core::{
    InteractiveTool, PanelControlSpec, PanelValue, PropertyPanelSpec, ToolLaunchMode, ToolPick,
};
use oblikovati_foundation::SheetScene;
use oblikovati_gui::GuiSheetPick;
use oblikovati_workspace::DocumentFiles;
use std::{collections::BTreeMap, f64::consts::TAU};

const VIEW_PANELS: &[&str] = &[
    "Drawing.BaseView",
    "Drawing.ProjectedView",
    "Drawing.SectionView",
    "Drawing.DetailView",
    "Drawing.AuxiliaryView",
    "Drawing.BreakView",
    BREAK_OUT,
    SLICE,
    "Drawing.OverlayView",
    "Drawing.AddCenterline",
];
/// The commands that end with their last click, and the field that this click fills.
const LAST_CLICKS: &[(&str, &str)] = &[
    ("Drawing.SectionView", "location"),
    ("Drawing.DetailView", "location"),
    ("Drawing.AuxiliaryView", "location"),
    (items::BREAK_VIEW, "end"),
];
/// The commands whose panel opens after the user selected the view that they change.
const VIEW_FIRST: &[&str] = &[items::BREAK_VIEW, BREAK_OUT, SLICE, "Drawing.OverlayView"];
const FIRST_VIEW: &str = "Select a view or view sketch";
pub(super) const AUXILIARY_VIEW: &str = "Drawing.AuxiliaryView";
/// The guide for each click of a command: the command, the field, and the text.
const PROMPTS: &[(&str, &str, &str)] = &[
    (AUXILIARY_VIEW, "parent", "Select a parent view"),
    (
        AUXILIARY_VIEW,
        "edge",
        "Select a linear model edge for view orientation",
    ),
    (AUXILIARY_VIEW, "location", "Select the view location"),
    (items::BREAK_VIEW, "view", FIRST_VIEW),
    (
        items::BREAK_VIEW,
        "start",
        "Select the start point of material to be removed",
    ),
    (
        items::BREAK_VIEW,
        "end",
        "Select the end point of material to be removed",
    ),
    (BREAK_OUT, "view", FIRST_VIEW),
    (BREAK_OUT, "profile", "Select a closed view sketch"),
    (BREAK_OUT, "depth_point", "Select the depth point"),
    (
        BREAK_OUT,
        "depth_sketch",
        "Select a view sketch in a related view",
    ),
    (BREAK_OUT, "depth_hole", "Select a hole in a related view"),
    (BREAK_OUT, "part", "Select a part to break through"),
    (SLICE, "view", "Select the view to slice"),
    (
        SLICE,
        "line_sketch",
        "Select a view sketch in a related view",
    ),
    ("Drawing.OverlayView", "view", "Select a view"),
    (DETAIL_VIEW, "parent", "Select a view"),
    (DETAIL_VIEW, "center", "Select the fence center"),
    (DETAIL_VIEW, "rim", "Select the end point of the fence"),
    (DETAIL_VIEW, "location", "Select the view location"),
];
pub(super) const BREAK_OUT: &str = "Drawing.BreakOutView";
const SLICE: &str = "Drawing.SliceView";
const DETAIL_VIEW: &str = "Drawing.DetailView";
const PROJECTED_VIEW: &str = "Drawing.ProjectedView";
const ANOTHER_LOCATION: &str = "Select another view location or right-click and choose Create";
/// The fields that take a view of the sheet.
const VIEW_FIELDS: &[&str] = &["parent", "view", "source"];
/// Half the length of the mark at a selected location.
const MARK_MM: f64 = 3.0;
const FENCE_SEGMENTS: u32 = 48;

/// A selection field of a panel, and whether it waits for a click.
struct SheetField {
    id: String,
    label: String,
    is_empty: bool,
}

pub(super) fn is_view_panel(command: &str) -> bool {
    VIEW_PANELS.contains(&command)
}

/// The first empty selection field, or the last field when all are full.
fn next_field(panel: &PropertyPanelSpec) -> Option<SheetField> {
    let mut fields: Vec<_> = panel
        .sections
        .iter()
        .flat_map(|section| &section.controls)
        .filter_map(selector_sheet_field)
        .collect();
    let first = fields.iter().position(|field| field.is_empty);
    let index = first.or(fields.len().checked_sub(1))?;
    Some(fields.swap_remove(index))
}

fn selector_sheet_field(control: &PanelControlSpec) -> Option<SheetField> {
    let PanelControlSpec::Selector {
        id,
        label,
        min_count,
        selected_count,
        ..
    } = control
    else {
        return None;
    };
    Some(SheetField {
        id: id.clone(),
        label: label.clone(),
        is_empty: selected_count < min_count,
    })
}

/// What the click selects for a field; `Err` names what the field needs.
fn picked(
    scene: &SheetScene,
    field: &SheetField,
    at: [f64; 2],
    reach: f64,
) -> Result<ToolPick, String> {
    if let Some((found, wanted)) = picked_named_field(scene, &field.id, at, reach) {
        return found.ok_or_else(|| format!("{}: click {wanted}", field.label));
    }
    match field.id.as_str() {
        "placement" | "location" => Ok(ToolPick::Point2D(at)),
        _ => Ok(ToolPick::Point2D(snapped(scene, at, reach))),
    }
}

fn picked_named_field(
    scene: &SheetScene,
    id: &str,
    at: [f64; 2],
    reach: f64,
) -> Option<(Option<ToolPick>, &'static str)> {
    Some(match id {
        id if VIEW_FIELDS.contains(&id) => (view_at(scene, Need::View, at, reach), "a view"),
        "part" => (
            view_at(scene, Need::Geometry, at, reach),
            "an edge of the part",
        ),
        "edge" => (
            straight_edge_at(scene, at, reach),
            "the middle of a straight edge",
        ),
        "depth_hole" => (hole_at(scene, at, reach), "the circle of a hole"),
        _ => return picked_sketch_field(scene, id, at, reach),
    })
}

fn picked_sketch_field(
    scene: &SheetScene,
    id: &str,
    at: [f64; 2],
    reach: f64,
) -> Option<(Option<ToolPick>, &'static str)> {
    matches!(id, "profile" | "line_sketch" | "depth_sketch")
        .then(|| (view_sketch_pick(scene, at, reach), "a view sketch"))
}

fn view_sketch_pick(scene: &SheetScene, at: [f64; 2], reach: f64) -> Option<ToolPick> {
    pick::sketch_at(scene, at, reach).map(|(view, name)| sketch_pick(&view, &name))
}

/// A cutting line or a fence usually goes through the centre of a hole or through a corner.
fn snapped(scene: &SheetScene, at: [f64; 2], reach: f64) -> [f64; 2] {
    let point = pick::find(scene, Need::Point, at, reach);
    point.map_or(at, |pick| pick.at)
}

fn entity(role: &str, id: String) -> ToolPick {
    ToolPick::Entity {
        id,
        role: role.to_owned(),
    }
}

fn view_at(scene: &SheetScene, need: Need, at: [f64; 2], reach: f64) -> Option<ToolPick> {
    let view = pick::find(scene, need, at, reach)?.view?;
    Some(entity("view", scene.views[view].0.clone()))
}

fn straight_edge_at(scene: &SheetScene, at: [f64; 2], reach: f64) -> Option<ToolPick> {
    let Shape::Line([a, b]) = pick::find(scene, Need::Geometry, at, reach)?.shape else {
        return None;
    };
    Some(entity(
        "line",
        format!("{},{};{},{}", a[0], a[1], b[0], b[1]),
    ))
}

fn hole_at(scene: &SheetScene, at: [f64; 2], reach: f64) -> Option<ToolPick> {
    let found = pick::find(scene, Need::Geometry, at, reach)?;
    let Shape::Round {
        center: [x, y],
        closed: true,
    } = found.shape
    else {
        return None;
    };
    let view = &scene.views[found.view?].0;
    Some(entity("hole", format!("{view}/{x},{y}")))
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn give_view_panel_click(&mut self, click: &GuiSheetPick) {
        // The first press of a double-click was a click, and the same place is not a second value.
        if click.double_click {
            return;
        }
        let tool = self.workspace.repl().active_tool();
        if tool.is_some_and(|tool| tool.command_id() == BASE_VIEW) {
            return self.give_base_view_click(click.sheet_mm);
        }
        if self.bend_section_line(click) {
            self.status_message = self.view_tool_prompt();
            return;
        }
        self.apply_view_panel_pick(click);
    }

    fn apply_view_panel_pick(&mut self, click: &GuiSheetPick) {
        let tool = self.workspace.repl().active_tool();
        let field = tool.and_then(|tool| next_field(&tool.panel_spec()));
        let (Some(field), Some(scene)) = (field, self.active_sheet()) else {
            self.status_message = "expected a sheet in the window".into();
            return;
        };
        let reach = super::REACH_PX * click.mm_per_pixel;
        match picked(&scene, &field, click.sheet_mm, reach) {
            Ok(pick) if self.needs_boundary(&field) => self.start_boundary(click, pick),
            Ok(pick) => {
                self.give_pick_to_panel(pick);
                self.commit_after_last_click(&field);
            }
            Err(reason) => self.status_message = reason,
        }
    }

    pub(super) fn give_pick_to_panel(&mut self, pick: ToolPick) {
        let step = self.workspace.pick_on_drawing(pick);
        self.show_panel_after(step);
    }

    pub(in crate::runtime) fn show_panel_after(&mut self, step: CommandLineResult) {
        let refused = !step.error.is_empty();
        self.record_field_edit_feedback(step.error, step.prompt);
        let tool = self.workspace.repl().active_tool();
        if let Some(spec) = tool.map(|tool| tool.panel_spec()) {
            if !refused {
                self.status_message = self.view_tool_prompt();
            }
            if !self.keeps_panel_closed() {
                self.shell.update_property_panel(spec);
            }
        }
    }

    /// A new value of a panel can need a different click on the sheet.
    pub(in crate::runtime) fn show_missing_click(&mut self) {
        let tool = self.workspace.repl().active_tool();
        let waits = tool.is_some_and(|tool| {
            is_view_panel(tool.command_id()) && waits_for_click(&tool.panel_spec())
        });
        if waits {
            self.status_message = self.view_tool_prompt();
        }
    }

    /// What the open command needs next.
    fn view_tool_prompt(&self) -> String {
        let tool = self.workspace.repl().active_tool();
        tool.map_or_else(String::new, missing_click)
    }

    /// The panel of a section stays closed until its line is complete, and that of a change of a
    /// view until the user selected the view. The panel of a table is closed while the table waits for
    /// its place.
    pub(super) fn keeps_panel_closed(&self) -> bool {
        let tool = self.workspace.repl().active_tool();
        let waits = tool.is_some_and(|tool| {
            VIEW_FIRST.contains(&tool.command_id())
                && next_field(&tool.panel_spec()).is_some_and(|it| it.is_empty && it.id == "view")
        });
        waits || self.draws_section_line() || self.waits_for_table_place()
    }

    /// The last click of a command that makes one thing also closes its panel.
    fn commit_after_last_click(&mut self, field: &SheetField) {
        let tool = self.workspace.repl().active_tool();
        let ends = tool.is_some_and(|tool| {
            tool.launch_mode() == ToolLaunchMode::Create
                && LAST_CLICKS.contains(&(tool.command_id(), field.id.as_str()))
                && tool.panel_spec().is_valid()
        });
        if ends {
            self.commit_panel_tool(false);
        }
    }

    /// The view that is selected on the sheet is the parent of a new view. The command takes the
    /// selection, thus the next command asks for its own view.
    pub(in crate::runtime) fn start_from_selected_view(&mut self) {
        let tool = self.workspace.repl().active_tool();
        let tool = tool.filter(|tool| is_view_panel(tool.command_id()));
        let Some(panel) = tool.map(|tool| tool.panel_spec()) else {
            return;
        };
        self.status_message = self.view_tool_prompt();
        if panel.command_id == BREAK_OUT && self.break_out_from_selection() {
            return;
        }
        let field = next_field(&panel).filter(|field| field.is_empty);
        let takes_view = field.is_some_and(|field| VIEW_FIELDS.contains(&field.id.as_str()));
        if takes_view && let Some(id) = self.selected_sheet_view() {
            let role = "view".to_owned();
            self.drawing_canvas.select(None);
            self.give_pick_to_panel(ToolPick::Entity { id, role });
        }
    }

    /// A new break-out needs the sketch of its boundary with its view.
    fn needs_boundary(&self, field: &SheetField) -> bool {
        let tool = self.workspace.repl().active_tool();
        let tool = tool.filter(|tool| tool.command_id() == BREAK_OUT);
        tool.is_some_and(|tool| tool.launch_mode() == ToolLaunchMode::Create) && field.id == "view"
    }

    /// The lines that show the selections of the open panel on the sheet.
    pub(super) fn panel_marks(&self) -> Vec<Vec<[f64; 2]>> {
        let tool = self.workspace.repl().active_tool();
        // The lines of a break show its ends already.
        let tool = tool.filter(|tool| {
            is_view_panel(tool.command_id()) && tool.command_id() != items::BREAK_VIEW
        });
        tool.map_or_else(Vec::new, |tool| marks(&tool.commit_values()))
    }
}

/// A selection field is empty. A different fault of the panel is for the panel to report.
pub(super) fn waits_for_click(panel: &PropertyPanelSpec) -> bool {
    next_field(panel).is_some_and(|field| field.is_empty)
}

/// What the user must click before OK can do its work.
pub(super) fn missing_click(tool: &dyn InteractiveTool) -> String {
    if tool.command_id() == section::SECTION_VIEW && tool.launch_mode() == ToolLaunchMode::Create {
        return section::prompt(tool).to_owned();
    }
    if is_view_panel(tool.command_id()) {
        return panel_prompt(&tool.panel_spec());
    }
    tool.prompt().to_owned()
}

fn panel_prompt(panel: &PropertyPanelSpec) -> String {
    match next_field(panel) {
        Some(field) if panel.command_id == PROJECTED_VIEW && field.id == "location" => {
            let next = ["Select view location", ANOTHER_LOCATION];
            next[usize::from(!field.is_empty)].to_owned()
        }
        Some(field) if field.is_empty => {
            let is_known = |(command, id, _): &&(&str, &str, &str)| {
                *command == panel.command_id && *id == field.id
            };
            let guide = PROMPTS.iter().find(is_known);
            guide.map_or_else(
                || format!("{}: click the {}", panel.title, field.label),
                |(_, _, prompt)| (*prompt).to_owned(),
            )
        }
        _ => format!("{}: press OK, or click a different location", panel.title),
    }
}

fn marks(values: &BTreeMap<String, PanelValue>) -> Vec<Vec<[f64; 2]>> {
    let point = |id: &str| match values.get(id) {
        Some(PanelValue::Selection(tags)) => location(tags.first()?),
        _ => None,
    };
    let place = point("placement").or_else(|| point("location"));
    let line = [point("start"), point("end")].into_iter().flatten();
    let line: Vec<_> = line.chain(section::bends_of(values)).collect();
    let mut marks = Vec::new();
    marks.extend(line.iter().chain(&place).flat_map(|at| cross(*at)));
    if line.len() > 1 {
        marks.push(line);
    }
    if let Some((center, rim)) = point("center").zip(point("rim")) {
        let is_box = matches!(values.get("fence"), Some(PanelValue::Choice(shape)) if shape == "Rectangular");
        marks.push(fence(center, rim, is_box));
    }
    marks
}

/// The view that a new view comes from.
pub(super) fn parent_name(values: &BTreeMap<String, PanelValue>) -> Option<&str> {
    match values.get("parent") {
        Some(PanelValue::Selection(tags)) => tags.first()?.strip_prefix("view:"),
        _ => None,
    }
}

pub(super) fn parent_bounds(
    values: &BTreeMap<String, PanelValue>,
    scene: &SheetScene,
) -> Option<[[f64; 2]; 2]> {
    let parent = parent_name(values)?;
    let mut views = scene.views.iter();
    views
        .find(|(name, _)| name == parent)
        .map(|(_, box_mm)| *box_mm)
}

/// The points of a selection field.
pub(super) fn points_of(values: &BTreeMap<String, PanelValue>, field: &str) -> Vec<[f64; 2]> {
    match values.get(field) {
        Some(PanelValue::Selection(tags)) => tags.iter().filter_map(|tag| location(tag)).collect(),
        _ => Vec::new(),
    }
}

fn location(tag: &str) -> Option<[f64; 2]> {
    let (x, y) = tag.strip_prefix("pt2:")?.split_once(',')?;
    Some([x.parse().ok()?, y.parse().ok()?])
}

fn cross([x, y]: [f64; 2]) -> [Vec<[f64; 2]>; 2] {
    [
        vec![[x - MARK_MM, y], [x + MARK_MM, y]],
        vec![[x, y - MARK_MM], [x, y + MARK_MM]],
    ]
}

pub(super) fn fence(center: [f64; 2], rim: [f64; 2], is_box: bool) -> Vec<[f64; 2]> {
    if is_box {
        return box_fence(center, rim);
    }
    let radius = distance(center, rim);
    let angle = |step: u32| TAU * f64::from(step) / f64::from(FENCE_SEGMENTS);
    let on_circle = |a: f64| [center[0] + radius * a.cos(), center[1] + radius * a.sin()];
    (0..=FENCE_SEGMENTS)
        .map(|step| on_circle(angle(step)))
        .collect()
}

fn box_fence(center: [f64; 2], rim: [f64; 2]) -> Vec<[f64; 2]> {
    let [dx, dy] = [0, 1].map(|k| rim[k] - center[k]);
    const CORNERS: [[f64; 2]; 5] = [
        [1.0, 1.0],
        [-1.0, 1.0],
        [-1.0, -1.0],
        [1.0, -1.0],
        [1.0, 1.0],
    ];
    CORNERS
        .map(|[x, y]| [center[0] + x * dx, center[1] + y * dy])
        .to_vec()
}

/// The view that a change belongs to, for example the view of a new break.
pub(super) fn changed_view(tool: &dyn InteractiveTool) -> Option<String> {
    let Some(PanelValue::Selection(tags)) = tool.commit_values().remove("view") else {
        return None;
    };
    tags.first()?.strip_prefix("view:").map(str::to_owned)
}
