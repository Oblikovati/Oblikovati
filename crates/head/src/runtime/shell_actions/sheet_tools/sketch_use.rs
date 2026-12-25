// SPDX-License-Identifier: GPL-2.0-only
//! What the user does with a finished sketch of a view: a crop, or the boundary of a break-out
//! (#4399, #4434).

use super::{
    commands::CROP_VIEW,
    pick,
    view_panels::{BREAK_OUT, changed_view},
};
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolLaunchMode, ToolPick};
use oblikovati_foundation::SheetItemKind;
use oblikovati_gui::{DrawingPanelKind, GuiSheetNotice, GuiSheetPick};
use oblikovati_workspace::DocumentFiles;

const NO_PROFILE: &str = "The view does not contain a sketch with a closed profile.";
/// The panel fields that take a sketch.
const SKETCH_FIELDS: [&str; 3] = ["profile", "depth_sketch", "line_sketch"];

type Line = Vec<[f64; 2]>;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open the panel of a break-out with its boundary.
    pub(super) fn start_break_out(&mut self, view: &str, sketch: &str) {
        self.frame.sheet_tool.selected_item = Some((view.to_owned(), sketch.to_owned()));
        self.open_drawing_panel(DrawingPanelKind::BreakOutView, ToolLaunchMode::Create);
    }

    /// A break-out starts from the sketch, or from the view, that is selected. `false` when
    /// nothing is selected.
    pub(super) fn break_out_from_selection(&mut self) -> bool {
        if let Some((view, sketch)) = self.selected_sketch() {
            self.frame.sheet_tool.selected_item = None;
            self.give_boundary(&view, &sketch);
            return true;
        }
        let Some(view) = self.selected_sheet_view() else {
            return false;
        };
        self.drawing_canvas.select(None);
        self.draw_boundary(&view);
        true
    }

    /// The click that selects the view of a break-out can be on a sketch, which is its boundary.
    pub(super) fn start_boundary(&mut self, click: &GuiSheetPick, view: ToolPick) {
        if let Some((view, sketch)) = self.sketch_under(click) {
            self.give_boundary(&view, &sketch);
        } else if let ToolPick::Entity { id, .. } = view {
            self.draw_boundary(&id);
        }
    }

    fn give_boundary(&mut self, view: &str, sketch: &str) {
        if !self.sketch_is_closed(view, sketch) {
            self.dismiss_all_domain_panels(true);
            self.shell.close_property_panel();
            return self.show_sheet_notice(NO_PROFILE);
        }
        self.give_pick_to_panel(ToolPick::Entity {
            id: view.to_owned(),
            role: "view".into(),
        });
        self.give_pick_to_panel(sketch_pick(view, sketch));
    }

    fn draw_boundary(&mut self, view: &str) {
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        if let Err(reason) = self.sketch_on(view, true) {
            self.status_message = reason;
        }
    }

    /// Crop starts with the sketch or with the view that is selected; `true` when it is done.
    pub(super) fn crop_selected(&mut self) -> Result<bool, String> {
        if let Some((view, sketch)) = self.selected_sketch() {
            self.frame.sheet_tool.selected_item = None;
            self.crop_with(&view, &sketch)?;
            return Ok(true);
        }
        let selected = self.selected_sheet_view();
        let scene = self.active_sheet();
        let index = selected
            .zip(scene)
            .and_then(|(name, scene)| scene.views.iter().position(|(view, _)| *view == name));
        if let Some(index) = index {
            self.drawing_canvas.select(None);
            self.frame
                .sheet_tool
                .picks
                .push(pick::SheetPick::of_view(index));
        }
        Ok(false)
    }

    /// The first click of Crop can be on a sketch.
    pub(super) fn crop_with_clicked_sketch(&mut self, click: &GuiSheetPick) -> bool {
        let tool = &self.frame.sheet_tool;
        let is_first =
            tool.picks.is_empty() && tool.command.is_some_and(|command| command.id == CROP_VIEW);
        let sketch = is_first.then(|| self.sketch_under(click)).flatten();
        let Some((view, sketch)) = sketch else {
            return false;
        };
        if let Err(reason) = self.crop_with(&view, &sketch) {
            self.status_message = reason;
        }
        true
    }

    fn crop_with(&mut self, view: &str, sketch: &str) -> Result<(), String> {
        if !self.sketch_is_closed(view, sketch) {
            self.frame.sheet_tool.end();
            self.show_sheet_notice(NO_PROFILE);
            return Ok(());
        }
        let cropped = self.workspace.crop_with_view_sketch(view, sketch);
        cropped.map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace()?;
        // The command goes on with the next view.
        self.show_sheet_prompt();
        Ok(())
    }

    fn sketch_is_closed(&self, view: &str, sketch: &str) -> bool {
        self.sheet_item(view, sketch)
            .is_some_and(|item| item.is_closed)
    }

    pub(super) fn is_view_sketch(&self, view: &str, name: &str) -> bool {
        let item = self.sheet_item(view, name);
        item.is_some_and(|item| item.kind == SheetItemKind::Sketch)
    }

    fn sketch_under(&self, click: &GuiSheetPick) -> Option<(String, String)> {
        let reach = super::REACH_PX * click.mm_per_pixel;
        pick::sketch_at(&*self.active_sheet()?, click.sheet_mm, reach)
    }

    /// The sketch that is selected in the browser, as its view and its name.
    pub(super) fn selected_sketch(&self) -> Option<(String, String)> {
        let (view, name) = self.frame.sheet_tool.selected_item.as_ref()?;
        let item = self.sheet_item(view, name)?;
        (item.kind == SheetItemKind::Sketch).then_some((item.view, item.name))
    }

    /// A message that the user must confirm.
    fn show_sheet_notice(&mut self, text: &str) {
        self.status_message = text.to_owned();
        self.frame.sheet_notice = Some(GuiSheetNotice {
            title: "Drawing View",
            text: text.to_owned(),
            answer: "OK",
        });
    }

    /// The sketches, and the part, that the open panel uses, with the name of each mark.
    pub(super) fn used_lines(&self) -> Vec<(&'static str, Line)> {
        let Some(tool) = self.workspace.repl().active_tool() else {
            return Vec::new();
        };
        let values = tool.commit_values();
        let mut lines = Vec::new();
        for tag in SKETCH_FIELDS
            .iter()
            .filter_map(|field| tag_of(values.get(*field)?))
        {
            let names = tag
                .strip_prefix("sketch:")
                .and_then(|it| it.rsplit_once('/'));
            let item = names.and_then(|(view, name)| self.sheet_item(view, name));
            let marks = item.map(|item| item.marks).unwrap_or_default();
            lines.extend(marks.into_iter().map(|line| ("Selected Profile", line)));
        }
        lines.extend(self.part_frame(tool).map(|line| ("Selected Part", line)));
        lines
    }

    /// The frame around the part that a break-out goes through.
    fn part_frame(&self, tool: &dyn InteractiveTool) -> Option<Line> {
        let is_chosen = tool.command_id() == BREAK_OUT
            && tool.commit_values().get("part").and_then(tag_of).is_some();
        let view = is_chosen.then(|| changed_view(tool)).flatten()?;
        let scene = self.active_sheet()?;
        let (_, [low, high]) = scene.views.iter().find(|(name, _)| *name == view)?;
        let corners = [*low, [high[0], low[1]], *high, [low[0], high[1]], *low];
        Some(corners.to_vec())
    }
}

fn tag_of(value: &PanelValue) -> Option<&str> {
    match value {
        PanelValue::Selection(tags) => tags.first().map(String::as_str),
        _ => None,
    }
}

/// What a click on a sketch, or its row in the browser, gives to a panel.
pub(super) fn sketch_pick(view: &str, name: &str) -> ToolPick {
    ToolPick::Entity {
        id: format!("{view}/{name}"),
        role: "sketch".into(),
    }
}
