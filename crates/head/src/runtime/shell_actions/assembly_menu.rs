// SPDX-License-Identifier: GPL-2.0-only
//! The menus at the right mouse button in the view of an assembly, and Select Other (#4433).

use crate::runtime::{DesktopRuntime, marking_menu::OpenMenu, model_selection::ClickMode};
use oblikovati_api::types::BASE_ENVIRONMENT;
use oblikovati_gui::{
    GuiBrowserChoice, GuiCommandState, GuiMarkingSector, GuiPartSelectOther, GuiPlacementAction,
    GuiShellAction, GuiViewportMenuRow,
};
use oblikovati_workspace::DocumentFiles;

/// The marking menu, from the top in the direction of the clock.
const COMMANDS: [(&str, &str); 8] = [
    ("Place Component", "Assembly.Place"),
    ("Measure", "Inspect.Measure"),
    ("Constraint", "Assembly.Constraint"),
    ("Undo", "edit.undo"),
    ("Pattern Component", "Assembly.Pattern"),
    ("Free Rotate", "Assembly.FreeRotate"),
    ("Free Move", "Assembly.FreeMove"),
    ("Create Component", "Assembly.CreateInPlace"),
];

/// The components on the line of sight of the last right click, from the front to the back.
#[derive(Default)]
pub(in crate::runtime) struct SelectOther {
    document: u64,
    /// The item and the name of each component.
    candidates: Vec<(String, String)>,
    /// The candidate in the control; without one, the control is closed.
    active: Option<usize>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The right button in the view of an assembly. In a placement, a click near the middle opens
    /// the controls of the component, and a click near the border ends the command.
    pub(in crate::runtime) fn open_assembly_menu(
        &mut self,
        document: u64,
        pixel: [i32; 2],
    ) -> Result<(), String> {
        if self.try_open_placement_menu(pixel) {
            return Ok(());
        }
        if self.shell.property_panel().is_open() || self.frame.free_move.is_some() {
            return Ok(());
        }
        self.frame.select_other = SelectOther {
            document,
            candidates: self.components_at(pixel)?,
            active: None,
        };
        self.frame.viewport_menu.show(OpenMenu::Assembly, None);
        Ok(())
    }

    fn try_open_placement_menu(&mut self, pixel: [i32; 2]) -> bool {
        if !self.places_component() {
            return false;
        }
        if self.is_in_middle_of_view(pixel) {
            self.frame.viewport_menu.show(OpenMenu::Placement, None);
            return true;
        }
        self.escape_placement();
        false
    }

    fn is_in_middle_of_view(&self, pixel: [i32; 2]) -> bool {
        let extent = self.frame.pick.extent.unwrap_or_default();
        pixel.into_iter().zip(extent).all(|(at, size)| {
            let (at, size) = (i64::from(at), i64::from(size));
            (size..=3 * size).contains(&(4 * at))
        })
    }

    fn components_at(&mut self, pixel: [i32; 2]) -> Result<Vec<(String, String)>, String> {
        let (ray, spans) = self.view_line_at(pixel)?;
        let line = [ray.origin, ray.direction];
        let found = self.workspace.components_on_line(line, &spans);
        let found = found.map_err(|cause| cause.to_string())?;
        let named = found.into_iter().map(|(id, _)| {
            let placed = self.placed_component(id)?;
            Ok((format!("occurrence/{id}"), placed.name))
        });
        named.collect()
    }

    pub(in crate::runtime) fn assembly_sectors(&self) -> Vec<GuiMarkingSector> {
        let rows = COMMANDS.map(|(label, command)| self.assembly_row(label, command));
        sectors(rows)
    }

    fn assembly_row(&self, label: &str, command: &str) -> GuiViewportMenuRow {
        GuiViewportMenuRow {
            label: label.into(),
            ..self.command_row(BASE_ENVIRONMENT, command)
        }
    }

    pub(in crate::runtime) fn assembly_rows(&self) -> Vec<GuiViewportMenuRow> {
        let mut rows: Vec<_> = self.select_other_row().into_iter().collect();
        rows.extend(self.view_rows());
        rows.push(help_row("Help Topics"));
        rows
    }

    fn view_rows(&self) -> [GuiViewportMenuRow; 2] {
        [
            ("Home View", "View.Home"),
            ("Previous View", "View.Previous"),
        ]
        .map(|(label, command)| self.assembly_row(label, command))
    }

    /// Offered when one component is selected and another one is on the same line of sight.
    fn select_other_row(&self) -> Option<GuiViewportMenuRow> {
        let other = &self.frame.select_other;
        let [selected] = self.selected_model_items() else {
            return None;
        };
        let mut items = other.candidates.iter();
        let here = items.position(|(item, _)| item == selected)?;
        let count = other.candidates.len();
        (count > 1).then(|| {
            let next = GuiBrowserChoice::PartSelectOtherChoose((here + 1) % count);
            let action = GuiShellAction::BrowserChoice {
                document: other.document,
                choice: next,
            };
            row("Select Other", action)
        })
    }

    pub(in crate::runtime) fn placement_sectors(&self) -> Vec<GuiMarkingSector> {
        let action = GuiShellAction::Placement;
        // This version does not read the iMates of the placed file.
        let imates = GuiViewportMenuRow {
            enabled: false,
            ..row("Use iMates", action(GuiPlacementAction::End))
        };
        sectors([
            row("OK", action(GuiPlacementAction::End)),
            row("Rotate X 90", action(GuiPlacementAction::Turn(0))),
            row("Rotate Y 90", action(GuiPlacementAction::Turn(1))),
            row("Rotate Z 90", action(GuiPlacementAction::Turn(2))),
            row("Cancel", action(GuiPlacementAction::End)),
            imates,
            row(
                "Place Grounded at Origin",
                action(GuiPlacementAction::GroundAtOrigin),
            ),
        ])
    }

    pub(in crate::runtime) fn view_and_help_rows(&self) -> Vec<GuiViewportMenuRow> {
        let mut rows = self.view_rows().to_vec();
        rows.push(help_row("How To"));
        rows
    }

    /// The menu opens the control with the next component; a choice in its list closes it.
    pub(super) fn choose_select_other(&mut self, index: usize) -> Result<(), String> {
        let other = &mut self.frame.select_other;
        let count = other.candidates.len();
        let chosen = other.candidates.get(index).cloned();
        let (item, _) = chosen
            .ok_or_else(|| format!("Select Other {index}: expected one of {count} components"))?;
        let was_open = other.active.is_some();
        let document = other.document;
        self.click_row(document, item, ClickMode::Replace)?;
        self.frame.select_other.active = (!was_open).then_some(index);
        Ok(())
    }

    /// Close the control; false when it was closed.
    pub(in crate::runtime) fn close_select_other(&mut self) -> bool {
        self.frame.select_other.active.take().is_some()
    }

    pub(in crate::runtime) fn apply_select_other(&self, commands: &mut GuiCommandState) {
        let other = &self.frame.select_other;
        let in_front = commands.document == Some(other.document);
        let active = other.active.filter(|_| in_front);
        commands.select_other = active.map(|active_index| GuiPartSelectOther {
            candidates: other.candidates.iter().map(|it| it.1.clone()).collect(),
            active_index,
        });
    }
}

fn row(label: &str, action: GuiShellAction) -> GuiViewportMenuRow {
    GuiViewportMenuRow::new(label, action)
}

/// This version has no help pages, thus the row is gray.
fn help_row(label: &str) -> GuiViewportMenuRow {
    let help = GuiShellAction::RunCommand("Help.CommandManual".into());
    GuiViewportMenuRow {
        enabled: false,
        ..row(label, help)
    }
}

fn sectors(rows: impl IntoIterator<Item = GuiViewportMenuRow>) -> Vec<GuiMarkingSector> {
    let rows = (0..).zip(rows);
    rows.map(|(quadrant, row)| GuiMarkingSector { quadrant, row })
        .collect()
}
