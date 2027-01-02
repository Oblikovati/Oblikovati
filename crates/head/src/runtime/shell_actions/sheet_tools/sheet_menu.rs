// SPDX-License-Identifier: GPL-2.0-only
//! The menu of the right mouse button on a sheet: the commands of a view, or the end of the
//! command that runs (#4434).

use super::{
    commands::{ALIGN_HORIZONTAL, ALIGN_IN_POSITION, ALIGN_VERTICAL},
    pick::{self, Need, SheetPick},
    section, text_editor,
    view_panels::{self, is_view_panel},
};
use crate::runtime::{DesktopRuntime, shell_actions::WireRequest};
use oblikovati_api::wire::{
    AlignViewArgs, DrawingViewInfo, ListDrawingViewsResult, METHOD_DRAWING_VIEWS_ALIGN,
    METHOD_DRAWING_VIEWS_LIST, METHOD_DRAWING_VIEWS_ROTATE, METHOD_DRAWING_VIEWS_SET_LABEL,
    RotateViewArgs, SetViewLabelArgs,
};
use oblikovati_command_core::InteractiveTool;
use oblikovati_gui::{
    GuiDrawingSheetAction as Sheet, GuiMarkingSector, GuiSheetPick, GuiShellAction,
    GuiViewAlignment, GuiViewportMenuRow as Row,
};
use oblikovati_workspace::DocumentFiles;

/// The directions of the marking menu; 0 is north, and the numbers go clockwise.
const EAST: u8 = 2;
const WEST: u8 = 6;
/// The commands that start from the view under the pointer.
const VIEW_COMMANDS: [(u8, &str, &str); 4] = [
    (0, "Projected View", "Drawing.ProjectedView"),
    (1, "Section View", "Drawing.SectionView"),
    (2, "Detail View", "Drawing.DetailView"),
    (3, "Auxiliary View", "Drawing.AuxiliaryView"),
];
const EDIT_VIEW: u8 = 4;
const TURNS: [(&str, f64); 3] = [
    ("Rotate 90 CW", -90.0),
    ("Rotate 90 CCW", 90.0),
    ("Rotate 180", 180.0),
];
const ALIGNMENTS: [(&str, GuiViewAlignment); 3] = [
    ("Horizontal", GuiViewAlignment::Horizontal),
    ("Vertical", GuiViewAlignment::Vertical),
    ("In Position", GuiViewAlignment::InPosition),
];

/// The commands that the user can start while another command waits for clicks on the sheet.
const SHEET_COMMANDS: [(&str, &str); 5] = [
    ("Zoom All", "View.ZoomAll"),
    ("Zoom", "View.Zoom"),
    ("Pan", "View.Pan"),
    ("Previous View", "View.Previous"),
    ("How To", "Help.CommandManual"),
];
const LATER_NOTE_COMMANDS: [&str; 1] = ["Edit Text Style"];
const LATER_LEADER_COMMANDS: [&str; 5] = [
    "Add Vertex / Leader",
    "Delete Leader",
    "Attach Text to Leader",
    "Copy",
    "Edit Dimension Style",
];

/// The commands around the pointer, and the rows below them.
pub(in crate::runtime) type SheetMenu = (Vec<GuiMarkingSector>, Vec<Row>);

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(in crate::runtime) fn open_sheet_menu(
        &mut self,
        click: &GuiSheetPick,
    ) -> Result<(), String> {
        self.require_active(click.drawing)?;
        self.frame.viewport_menu.close();
        let menu = self
            .running_command_menu(click.drawing)
            .or_else(|| self.text_menu(click))
            .or_else(|| self.callout_menu(click))
            .or_else(|| self.dimension_menu(click));
        let menu = match menu {
            Some(menu) => Some(menu),
            None => self.view_menu(click)?,
        };
        if let Some(menu) = menu {
            self.frame.viewport_menu.show_on_sheet(menu);
        }
        Ok(())
    }

    /// A command that runs can end from the menu, thus the pointer stays near its clicks.
    fn running_command_menu(&self, drawing: u64) -> Option<SheetMenu> {
        let (label, enabled) = self.finish_step()?;
        let finish = GuiShellAction::DrawingSheet(Sheet::FinishCommand { drawing });
        let finish = Row {
            enabled,
            ..Row::new(label, finish)
        };
        let cancel = Row::new("Cancel", GuiShellAction::RunCommand("Tool.Cancel".into()));
        let mut rows = self.leader_rows(drawing);
        rows.extend(self.dimension_command_rows(drawing));
        rows.extend(self.new_ordinate_rows(drawing));
        rows.extend(
            SHEET_COMMANDS.map(|(label, command)| {
                Row::new(label, GuiShellAction::RunCommand(command.into()))
            }),
        );
        Some((vec![sector(EAST, finish), sector(WEST, cancel)], rows))
    }

    /// The name of the step that ends the running command, and if the command is ready for it.
    fn finish_step(&self) -> Option<(&'static str, bool)> {
        if let Some(tool) = self.workspace.repl().active_tool() {
            return self.finish_panel_step(tool);
        }
        // The dimensions that the user placed stay on the sheet.
        if self.runs_general_dimension() {
            return Some(("OK", true));
        }
        let tool = &self.frame.sheet_tool;
        match &tool.baseline {
            Some(run) => Some(run.finish_row(tool.picks.len())),
            None => Some(("Continue", tool.can_finish()?)),
        }
    }

    fn finish_panel_step(&self, tool: &dyn InteractiveTool) -> Option<(&'static str, bool)> {
        match tool.command_id() {
            _ if self.draws_section_line() => {
                let ends = section::ends_of(&tool.commit_values());
                Some(("Continue", ends.is_some()))
            }
            id if is_view_panel(id) => Some(("Create", tool.panel_spec().is_valid())),
            text_editor::LEADER => {
                let points = view_panels::points_of(&tool.commit_values(), "points");
                Some(("Continue", points.len() > 1))
            }
            id if id.starts_with("Drawing.") => Some(("OK", tool.panel_spec().is_valid())),
            _ => None,
        }
    }

    /// The rows below the menu of a leader that has some of its points.
    fn leader_rows(&self, drawing: u64) -> Vec<Row> {
        let tool = self.workspace.repl().active_tool();
        let Some(tool) = tool.filter(|tool| tool.command_id() == text_editor::LEADER) else {
            return Vec::new();
        };
        let points = view_panels::points_of(&tool.commit_values(), "points");
        let back = GuiShellAction::DrawingSheet(Sheet::RemoveLastPoint { drawing });
        let row = |label: &str, enabled| Row {
            enabled,
            ..Row::new(label, back.clone())
        };
        // A leader with one line is the usual result here, thus the option has no use yet.
        vec![
            row("Back", !points.is_empty()),
            row("Single-segment Leader", false),
        ]
    }

    /// The menu of the note or of the leader text under the pointer; it becomes the selected one.
    fn text_menu(&mut self, click: &GuiSheetPick) -> Option<SheetMenu> {
        let name = self.text_under(click)?;
        self.frame.sheet_tool.selected_text.clone_from(&name);
        let is_note = !self.workspace.is_leader_text(&name);
        Some((Vec::new(), text_rows(click.drawing, &name, is_note)))
    }

    /// The menu of the view under the pointer; the view becomes the selected one.
    fn view_menu(&mut self, click: &GuiSheetPick) -> Result<Option<SheetMenu>, String> {
        let scene = self.active_sheet();
        let found = scene.as_ref().and_then(|scene| {
            let reach = super::REACH_PX * click.mm_per_pixel;
            let view = pick::find(scene, Need::View, click.sheet_mm, reach)?.view?;
            Some(scene.views[view].0.clone())
        });
        let Some(name) = found else {
            return Ok(None);
        };
        self.drawing_canvas.select(Some(name.clone()));
        let info = self.listed_view(&name)?;
        Ok(Some((
            view_sectors(click.drawing, &name),
            view_rows(click.drawing, &info),
        )))
    }

    /// The ribbon command for a selected view offers its alignments; `false` without one.
    pub(super) fn open_alignment_menu(&mut self) -> Result<bool, String> {
        let Some((view, drawing)) = self.selected_sheet_view().zip(self.active_drawing()) else {
            return Ok(false);
        };
        let info = self.listed_view(&view)?;
        let rows = alignment_rows(drawing, &info);
        self.frame.viewport_menu.show_on_sheet((Vec::new(), rows));
        Ok(true)
    }

    fn listed_view(&mut self, name: &str) -> Result<DrawingViewInfo, String> {
        let request = WireRequest::without_arguments(METHOD_DRAWING_VIEWS_LIST);
        let reply = self.request_reply(&request)?;
        let listed: ListDrawingViewsResult = serde_json::from_slice(&reply)
            .map_err(|cause| format!("{}: expected views: {cause}", request.method))?;
        let mut views = listed.views.unwrap_or_default().into_iter();
        let view = views.find(|view| view.name == name);
        view.ok_or_else(|| format!("view {name:?}: expected a view of the active sheet"))
    }

    pub(in crate::runtime::shell_actions) fn show_view_label(
        &mut self,
        view: &str,
        show: bool,
    ) -> Result<(), String> {
        let show = Some(Box::new(show));
        let args = SetViewLabelArgs {
            name: view.into(),
            show_label: show.clone(),
            show_name: show.clone(),
            show_scale: show,
            ..Default::default()
        };
        self.run_wire_change(METHOD_DRAWING_VIEWS_SET_LABEL, &args)
    }

    pub(in crate::runtime::shell_actions) fn rotate_view(
        &mut self,
        view: &str,
        by_deg: f64,
    ) -> Result<(), String> {
        let turned = self.listed_view(view)?.rotation_deg + by_deg;
        let args = RotateViewArgs {
            name: view.into(),
            angle_deg: turned.rem_euclid(360.0),
        };
        self.run_wire_change(METHOD_DRAWING_VIEWS_ROTATE, &args)
    }

    /// The menu gives the first view of the command, and the next click gives the second one.
    pub(in crate::runtime::shell_actions) fn start_alignment(
        &mut self,
        view: &str,
        alignment: GuiViewAlignment,
    ) -> Result<(), String> {
        let scene = self.active_sheet();
        let mut names = scene.iter().flat_map(|scene| &scene.views);
        let index = names.position(|(name, _)| name == view);
        let index = index.ok_or_else(|| format!("view {view:?}: expected a view of the sheet"))?;
        let command = match alignment {
            GuiViewAlignment::Horizontal => ALIGN_HORIZONTAL,
            GuiViewAlignment::Vertical => ALIGN_VERTICAL,
            GuiViewAlignment::InPosition => ALIGN_IN_POSITION,
        };
        self.start_sheet_command(command)?;
        self.frame.sheet_tool.picks.push(SheetPick::of_view(index));
        self.show_sheet_prompt();
        Ok(())
    }

    /// The API frees a view when it gets no anchor.
    pub(in crate::runtime::shell_actions) fn break_alignment(
        &mut self,
        view: &str,
    ) -> Result<(), String> {
        let args = AlignViewArgs {
            name: view.into(),
            alignment: "inPosition".into(),
            ..Default::default()
        };
        self.run_wire_change(METHOD_DRAWING_VIEWS_ALIGN, &args)
    }
}

fn sector(quadrant: u8, row: Row) -> GuiMarkingSector {
    GuiMarkingSector { quadrant, row }
}

fn view_sectors(drawing: u64, view: &str) -> Vec<GuiMarkingSector> {
    let commands = VIEW_COMMANDS.iter().map(|(quadrant, label, command)| {
        let action = GuiShellAction::RunCommand((*command).to_owned());
        sector(*quadrant, Row::new(label, action))
    });
    let edit = Sheet::EditView {
        drawing,
        view: view.to_owned(),
    };
    let edit = Row::new("Edit View", GuiShellAction::DrawingSheet(edit));
    commands.chain([sector(EDIT_VIEW, edit)]).collect()
}

/// A row without an action names a command that the application does not have yet.
fn text_rows(drawing: u64, name: &str, is_note: bool) -> Vec<Row> {
    let mut rows = primary_text_rows(drawing, name, is_note);
    let note = name.to_owned();
    let unit = Sheet::EditUnitAttributes {
        drawing,
        note: note.clone(),
    };
    rows.push(sheet_row("Edit Unit Attributes", unit));
    rows.extend(later_text_rows(drawing, &note, is_note));
    rows.push(sheet_row("Delete", Sheet::DeleteNote { drawing, note }));
    rows
}

fn later_text_rows(drawing: u64, note: &str, is_note: bool) -> Vec<Row> {
    later_text_commands(is_note)
        .iter()
        .map(|label| {
            let action = Sheet::EditNote {
                drawing,
                note: note.to_owned(),
            };
            Row {
                enabled: false,
                ..sheet_row(label, action)
            }
        })
        .collect()
}

fn primary_text_rows(drawing: u64, name: &str, is_note: bool) -> Vec<Row> {
    let label = if is_note {
        "Edit Text"
    } else {
        "Edit Leader Text"
    };
    let note = name.to_owned();
    let edit = sheet_row(
        label,
        Sheet::EditNote {
            drawing,
            note: note.clone(),
        },
    );
    if is_note {
        return note_turn_rows(edit, drawing, note);
    }
    let arrow = Sheet::EditLeaderArrow { drawing, note };
    vec![edit, sheet_row("Edit Arrowhead", arrow)]
}

fn note_turn_rows(edit: Row, drawing: u64, note: String) -> Vec<Row> {
    vec![
        edit,
        sheet_row("Rotate 90 CW", turn(drawing, note.clone(), true)),
        sheet_row("Rotate 90 CCW", turn(drawing, note, false)),
    ]
}

fn sheet_row(label: &str, action: Sheet) -> Row {
    Row::new(label, GuiShellAction::DrawingSheet(action))
}

/// The commands that the menu shows but that this version does not have.
const fn later_text_commands(is_note: bool) -> &'static [&'static str] {
    match is_note {
        true => &LATER_NOTE_COMMANDS,
        false => &LATER_LEADER_COMMANDS,
    }
}

fn turn(drawing: u64, note: String, clockwise: bool) -> Sheet {
    Sheet::TurnNote {
        drawing,
        note,
        clockwise,
    }
}

fn view_rows(drawing: u64, info: &DrawingViewInfo) -> Vec<Row> {
    let show_label = Sheet::ShowViewLabel {
        drawing,
        view: info.name.clone(),
        show: !info.show_label,
    };
    let edit_label = Sheet::EditViewLabel {
        drawing,
        view: info.name.clone(),
    };
    vec![
        Row::group("Alignment", alignment_rows(drawing, info)),
        Row::group("Rotate", rotation_rows(drawing, &info.name)),
        Row {
            checked: info.show_label,
            ..sheet_row("Show View Label", show_label)
        },
        sheet_row("Edit View Label", edit_label),
    ]
}

fn rotation_rows(drawing: u64, view: &str) -> Vec<Row> {
    let row = |(label, by_deg): (&str, f64)| {
        sheet_row(
            label,
            Sheet::RotateView {
                drawing,
                view: view.to_owned(),
                by_deg,
            },
        )
    };
    TURNS.map(row).into()
}

/// A view that is in line can only leave the line, and a free view can only come into one.
fn alignment_rows(drawing: u64, info: &DrawingViewInfo) -> Vec<Row> {
    let mut rows: Vec<_> = ALIGNMENTS
        .iter()
        .map(|(label, alignment)| align_row(label, !info.aligned, drawing, &info.name, *alignment))
        .collect();
    let break_action = Sheet::BreakAlignment {
        drawing,
        view: info.name.clone(),
    };
    rows.push(Row {
        enabled: info.aligned,
        ..sheet_row("Break Alignment", break_action)
    });
    rows
}

fn align_row(
    label: &str,
    enabled: bool,
    drawing: u64,
    view: &str,
    alignment: GuiViewAlignment,
) -> Row {
    let action = Sheet::AlignView {
        drawing,
        view: view.to_owned(),
        alignment,
    };
    Row {
        enabled,
        ..sheet_row(label, action)
    }
}
