// SPDX-License-Identifier: GPL-2.0-only
//! The clicks of ordinate dimensions that baseline dimensions do not have, their preview, and
//! their menu (#4434).

use super::{baseline::BaselineRun, pick::SheetPick, sheet_menu::SheetMenu, view_panels::fence};
use crate::runtime::DesktopRuntime;
use oblikovati_gui::{
    GuiDrawingSheetAction as Sheet, GuiSheetDimensionChange, GuiSheetMark, GuiSheetMarkShape,
    GuiSheetPick, GuiShellAction, GuiViewportMenuRow as Row,
};
use oblikovati_workspace::{DocumentFiles, Workspace};

/// The radius of the origin indicator of the sheet; a click in it selects the origin.
const INDICATOR_MM: f64 = 3.0;
/// The area of the text of a label in the preview.
const LABEL_MM: [f64; 2] = [12.0, 4.0];
/// Rows of the menu below Options; the other options are rows of the menu.
const OPTIONS: [&str; 3] = [
    "Allow Broken Leaders",
    "Positive Both Directions",
    "Hide Origin Indicator",
];
/// Options that the drawing cannot do yet.
const LATER_OPTIONS: [&str; 2] = ["Show Direction", "Use Origin Indicator"];

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn name_of_view(&self, pick: &SheetPick) -> Option<String> {
        let scene = self.active_sheet()?;
        Some(scene.views.get(pick.view?)?.0.clone())
    }

    pub(super) fn select_ordinate_view(&mut self, pick: SheetPick) -> Result<(), String> {
        let view = self.name_of_view(&pick).ok_or("expected a view")?;
        self.start_ordinates_at(view, None);
        Ok(())
    }

    /// The origin is an indicator that is on the sheet, or a point of the geometry of the view.
    pub(super) fn select_ordinate_origin(
        &mut self,
        run: &BaselineRun,
        pick: SheetPick,
    ) -> Result<(), String> {
        let own = |view: &String| run.view.as_ref().is_none_or(|own| own == view);
        let placed = self.workspace.ordinate_origin_near(pick.at, INDICATOR_MM);
        let picked = self.name_of_view(&pick).map(|view| (view, pick.point()));
        let found = placed.or(picked).filter(|(view, _)| own(view));
        let expected = "Select origin point: expected an origin indicator or geometry of the view";
        let (view, origin) = found.ok_or(expected)?;
        self.start_ordinates_at(view, Some(origin));
        Ok(())
    }

    /// The indicator at the pointer or at the selected origin, and the labels at the pointer.
    pub(super) fn ordinate_ghosts(&self) -> Vec<(&'static str, Vec<[f64; 2]>)> {
        let tool = &self.frame.sheet_tool;
        let Some(run) = tool.baseline.as_ref().filter(|run| run.is_ordinate()) else {
            return Vec::new();
        };
        let pointer = tool.pointer.filter(|_| run.waits_for_origin());
        let mut lines = Vec::new();
        if let Some([x, y]) = run.origin.or(pointer) {
            let r = INDICATOR_MM;
            lines.push(("Origin Indicator", fence([x, y], [x + r, y], false)));
            lines.push(("Origin Axis", vec![[x - r, y], [x + r, y]]));
            lines.push(("Origin Axis", vec![[x, y - r], [x, y + r]]));
        }
        let labels = self.ordinate_labels().into_iter();
        lines.extend(labels.map(|(leader, _)| ("Ordinate Leader", leader)));
        lines
    }

    /// The text of each label at the pointer.
    pub(super) fn ordinate_label_marks(&self) -> Vec<GuiSheetMark> {
        let labels = self.ordinate_labels().into_iter();
        let mark = |(leader, name): (Vec<[f64; 2]>, String)| {
            let [x, y] = *leader.last()?;
            Some(GuiSheetMark {
                name,
                bounds_mm: [[x, y], [x + LABEL_MM[0], y + LABEL_MM[1]]],
                shape: GuiSheetMarkShape::Text,
            })
        };
        labels.filter_map(mark).collect()
    }

    fn ordinate_labels(&self) -> Vec<(Vec<[f64; 2]>, String)> {
        let tool = &self.frame.sheet_tool;
        let run = tool.baseline.as_ref();
        let run = run.filter(|run| run.is_ordinate() && run.waits_for_place());
        let planned = run.zip(tool.pointer);
        let Some(Ok((layout, origin, points))) =
            planned.map(|(run, at)| self.plan_baseline(run, at))
        else {
            return Vec::new();
        };
        self.workspace.ordinate_preview(&layout, origin, &points)
    }

    pub(super) fn ordinate_menu_at(&mut self, click: &GuiSheetPick) -> Option<SheetMenu> {
        let name = self.dimension_at(click.sheet_mm)?;
        let (options, precisions) = self.workspace.ordinate_menu(&name)?;
        let mut rows = option_rows(click.drawing, &name, &options);
        let precisions = precisions.iter();
        let precisions = precisions.map(|it| choice_row(click.drawing, &name, it));
        rows.push(Row::group("Precision", precisions.collect()));
        rows.extend(edit_rows(click.drawing, &name));
        if self.workspace.ordinate_layout(&name).is_some() {
            let action = Sheet::ChangeDimension {
                drawing: click.drawing,
                dimension: name.clone(),
                change: GuiSheetDimensionChange::AddMember,
            };
            rows.push(Row::new("Add Member", GuiShellAction::DrawingSheet(action)));
        }
        self.frame.sheet_tool.select_dimension(Some(name));
        Some((Vec::new(), rows))
    }

    /// The rows of the menu while the user places a set of ordinates.
    pub(super) fn new_ordinate_rows(&self, drawing: u64) -> Vec<Row> {
        let run = self.frame.sheet_tool.baseline.as_ref();
        let Some(run) = run.filter(|run| run.chooses_options()) else {
            return Vec::new();
        };
        let options = Workspace::<F>::new_ordinate_options(&run.turned);
        option_rows(drawing, "", &options)
    }

    fn turn_new_ordinates(&mut self, row: &str) -> Result<(), String> {
        let run = self.frame.sheet_tool.baseline.as_mut();
        let expected = "Options: expected a set of ordinates that is not on the sheet yet";
        let turned = &mut run
            .filter(|run| run.chooses_options())
            .ok_or(expected)?
            .turned;
        match turned.iter().position(|own| own == row) {
            Some(index) => drop(turned.remove(index)),
            None => turned.push(row.to_owned()),
        }
        self.show_sheet_prompt();
        Ok(())
    }

    pub(in crate::runtime::shell_actions) fn choose_for_ordinates(
        &mut self,
        name: &str,
        row: &str,
    ) -> Result<(), String> {
        if name.is_empty() {
            return self.turn_new_ordinates(row);
        }
        self.dismiss_all_domain_panels(true);
        let changed = self.workspace.choose_for_ordinates(name, row);
        changed.map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace().map(drop)
    }
}

/// A row for the ordinate `name`; an empty name is the set that the user places now.
fn choice_row(drawing: u64, name: &str, (label, checked): &(&'static str, bool)) -> Row {
    let action = Sheet::ChooseForOrdinates {
        drawing,
        dimension: name.to_owned(),
        row: label,
    };
    Row {
        checked: *checked,
        ..Row::new(label, GuiShellAction::DrawingSheet(action))
    }
}

fn option_rows(drawing: u64, name: &str, options: &[(&'static str, bool)]) -> Vec<Row> {
    let row = |option: &(&'static str, bool)| choice_row(drawing, name, option);
    let is_option = |(label, _): &&(&'static str, bool)| OPTIONS.contains(label);
    let mut below: Vec<Row> = options.iter().filter(is_option).map(row).collect();
    below.extend(later_options());
    let above = options.iter().filter(|it| !is_option(it));
    let mut rows: Vec<Row> = above.map(row).collect();
    rows.push(Row::group("Options", below));
    rows
}

fn edit_rows(drawing: u64, name: &str) -> [Row; 2] {
    let edit = Sheet::EditDimension {
        drawing,
        dimension: name.to_owned(),
    };
    let text = Sheet::ChangeDimension {
        drawing,
        dimension: name.to_owned(),
        change: GuiSheetDimensionChange::Text,
    };
    [("Edit", edit), ("Text", text)]
        .map(|(label, action)| Row::new(label, GuiShellAction::DrawingSheet(action)))
}

fn later_options() -> impl Iterator<Item = Row> {
    let none = || GuiShellAction::RunCommand(String::new());
    LATER_OPTIONS.into_iter().map(move |label| Row {
        enabled: false,
        ..Row::new(label, none())
    })
}

#[cfg(test)]
#[path = "ordinate_tests.rs"]
mod tests;
