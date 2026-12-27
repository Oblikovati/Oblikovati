// SPDX-License-Identifier: GPL-2.0-only
//! The options of the menu while the dimension command runs: the type of the next dimension, its
//! arrowheads, and what a click snaps to (#4434).

use super::{
    dimension,
    pick::{Need, Shape, SheetPick, Snaps},
};
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiDrawingSheetAction as Sheet, GuiShellAction, GuiViewportMenuRow as Row};
use oblikovati_workspace::DocumentFiles;

const ARROWS_INSIDE: &str = "Arrowheads Inside";
const INTERSECTION: &str = "Intersection";
const SNAP_ENDS: &str = "Endpoints";
const SNAP_MIDDLES: &str = "Midpoints";
const LINEAR_PROMPT: &str = "Select linear geometry";
const SPACING_PROMPT: &str = "Select a spacing dimension";

/// The direction that the next dimension measures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum DimensionType {
    /// The dimension line is parallel to the side of the geometry that the location is at.
    #[default]
    Parallel,
    Horizontal,
    Vertical,
    Aligned,
    /// The first selection gives the direction, and the next one can give the second end.
    Rotated,
    /// The sum of the spaces of a dimension that repeats one distance.
    LinearSum,
}

const TYPES: [(&str, DimensionType); 6] = [
    ("Parallel", DimensionType::Parallel),
    ("Horizontal", DimensionType::Horizontal),
    ("Vertical", DimensionType::Vertical),
    ("Aligned", DimensionType::Aligned),
    ("Rotated", DimensionType::Rotated),
    ("Linear Sum", DimensionType::LinearSum),
];

/// What the user chose in the menu of the running command.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct DimensionOptions {
    kind: DimensionType,
    /// The new dimension gets its arrowheads outside the extension lines.
    arrows_outside: bool,
    pub(super) snaps: Snaps,
}

impl DimensionOptions {
    /// The next dimension gets its type from its location again.
    pub(super) fn forget_type(&mut self) {
        self.kind = DimensionType::Parallel;
    }

    /// The step of a type that starts with a selection of its own.
    pub(super) fn step(&self, picks: usize) -> Option<(Need, &'static str)> {
        match self.kind {
            DimensionType::Rotated if picks == 0 => Some((Need::Geometry, LINEAR_PROMPT)),
            DimensionType::LinearSum => Some((Need::Place, SPACING_PROMPT)),
            _ => None,
        }
    }

    /// The direction that the menu gives; `None` when the location gives it.
    pub(super) fn direction(&self, picks: &[SheetPick]) -> Option<&'static str> {
        match self.kind {
            DimensionType::Horizontal => Some("horizontal"),
            DimensionType::Vertical => Some("vertical"),
            DimensionType::Aligned => Some("aligned"),
            DimensionType::Rotated => dimension::direction_of(picks.first()?),
            DimensionType::Parallel | DimensionType::LinearSum => None,
        }
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The rows for the next dimension. A curve gives a radius, which has no types.
    pub(super) fn dimension_type_rows(&self, drawing: u64) -> Vec<Row> {
        let tool = &self.frame.sheet_tool;
        let options = &tool.dimension_options;
        let row = |label, checked| choice_row(drawing, label, checked);
        let snaps = vec![
            row(SNAP_ENDS, options.snaps.ends),
            row(SNAP_MIDDLES, options.snaps.middles),
        ];
        let snaps = Row::group("Snap Settings", snaps);
        let is_round = |pick: &SheetPick| matches!(pick.shape, Shape::Round { .. });
        if tool.picks.is_empty() || tool.picks.iter().any(is_round) {
            return vec![snaps];
        }
        let types = TYPES.map(|(label, kind)| row(label, kind == options.kind));
        let crossing = Row {
            enabled: dimension::intersection(&tool.picks).is_some(),
            ..row(INTERSECTION, false)
        };
        vec![
            row(ARROWS_INSIDE, !options.arrows_outside),
            Row::group("Dimension Type", types.to_vec()),
            crossing,
            snaps,
        ]
    }

    /// Do one row of [`Self::dimension_type_rows`].
    pub(in crate::runtime::shell_actions) fn choose_for_dimension(
        &mut self,
        row: &str,
    ) -> Result<(), String> {
        let tool = &mut self.frame.sheet_tool;
        let options = &mut tool.dimension_options;
        match row {
            ARROWS_INSIDE => options.arrows_outside = !options.arrows_outside,
            SNAP_ENDS => options.snaps.ends = !options.snaps.ends,
            SNAP_MIDDLES => options.snaps.middles = !options.snaps.middles,
            INTERSECTION => {
                let crossing = dimension::intersection(&tool.picks);
                let expected = "Intersection: expected two edges that are not parallel";
                tool.picks = vec![crossing.ok_or(expected)?];
            }
            label => {
                let mut types = TYPES.iter();
                let found = types.find(|(own, _)| *own == label);
                let missing = || format!("Dimension Type: expected a type, got {label:?}");
                let (_, kind) = found.ok_or_else(missing)?;
                options.kind = *kind;
                if matches!(kind, DimensionType::Rotated | DimensionType::LinearSum) {
                    tool.picks.clear();
                }
            }
        }
        self.show_sheet_prompt();
        Ok(())
    }

    /// Refuse a selection that the chosen type cannot use; `true` when it did.
    pub(super) fn refuses_dimension_pick(&mut self, pick: &SheetPick) -> bool {
        let tool = &self.frame.sheet_tool;
        if !self.runs_general_dimension() {
            return false;
        }
        let refusal = match tool.dimension_options.kind {
            DimensionType::LinearSum => {
                let got = self.dimension_at(pick.at);
                let got = got.map_or("no dimension".to_owned(), |name| format!("{name:?}"));
                format!("{SPACING_PROMPT}: expected a dimension with equal spaces, got {got}")
            }
            DimensionType::Rotated
                if tool.picks.is_empty() && dimension::direction_of(pick).is_none() =>
            {
                format!("{LINEAR_PROMPT}: expected an edge that is parallel to a side of the sheet")
            }
            _ => return false,
        };
        self.status_message = refusal;
        true
    }

    /// Give a new dimension the arrowheads that the menu selected.
    pub(super) fn turn_new_arrowheads(&mut self, name: &str) -> Result<(), String> {
        if !self.frame.sheet_tool.dimension_options.arrows_outside {
            return Ok(());
        }
        let outside = || PanelValue::Toggle(false);
        let fields = [("first_inside", outside()), ("second_inside", outside())];
        self.set_dimension(name, &fields)
    }
}

fn choice_row(drawing: u64, label: &'static str, checked: bool) -> Row {
    let action = Sheet::ChooseForDimension {
        drawing,
        row: label,
    };
    Row {
        checked,
        ..Row::new(label, GuiShellAction::DrawingSheet(action))
    }
}

#[cfg(test)]
#[path = "dimension_type_tests.rs"]
mod tests;
