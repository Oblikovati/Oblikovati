// SPDX-License-Identifier: GPL-2.0-only
//! The preview of an auxiliary view before the user clicks its location (#4434).

use super::{
    base_view::preview_mark,
    view_panels::{AUXILIARY_VIEW, points_of},
};
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::{InteractiveTool, PanelValue};
use oblikovati_gui::GuiSheetMark;
use oblikovati_workspace::DocumentFiles;

/// The distance between the views before the pointer is on the sheet.
const START_GAP_MM: f64 = 20.0;

type Point = [f64; 2];

/// What the sheet shows of a view that has no location yet.
pub(super) struct AuxiliaryPreview {
    /// The line along which the view can go.
    pub(super) guide: Vec<Point>,
    pub(super) mark: GuiSheetMark,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn auxiliary_preview(&self) -> Option<AuxiliaryPreview> {
        let tool = self.workspace.repl().active_tool()?;
        let edge = waiting_edge(tool)?;
        let scene = self.active_sheet()?;
        let values = tool.commit_values();
        let Some(PanelValue::Selection(parents)) = values.get("parent") else {
            return None;
        };
        let parent = parents.first()?.strip_prefix("view:")?;
        let bounds = scene.views.iter().find(|(name, _)| name == parent)?.1;
        let from = [0, 1].map(|k| 0.5 * (bounds[0][k] + bounds[1][k]));
        let half = [0, 1].map(|k| 0.5 * (bounds[1][k] - bounds[0][k]));
        let to = beside_edge(edge, from, half, self.frame.sheet_tool.pointer)?;
        let corner = |side: f64| [0, 1].map(|k| to[k] + side * half[k]);
        let bounds = [corner(-1.0), corner(1.0)];
        Some(AuxiliaryPreview {
            guide: vec![from, to],
            mark: preview_mark(&("View Preview".into(), bounds)),
        })
    }
}

/// The edge of a new auxiliary view that has no location.
fn waiting_edge(tool: &dyn InteractiveTool) -> Option<[Point; 2]> {
    let values = tool.commit_values();
    if tool.command_id() != AUXILIARY_VIEW || !points_of(&values, "location").is_empty() {
        return None;
    }
    let Some(PanelValue::Selection(edges)) = values.get("edge") else {
        return None;
    };
    let (from, to) = edges.first()?.strip_prefix("line:")?.split_once(';')?;
    let point = |text: &str| {
        let (x, y) = text.split_once(',')?;
        Some([x.parse().ok()?, y.parse().ok()?])
    };
    Some([point(from)?, point(to)?])
}

/// The middle of the view: the point nearest to the pointer on the line that goes through the
/// parent and is square to the edge.
fn beside_edge(
    [a, b]: [Point; 2],
    from: Point,
    half: Point,
    pointer: Option<Point>,
) -> Option<Point> {
    let edge = [b[0] - a[0], b[1] - a[1]];
    let length = edge[0].hypot(edge[1]);
    if length <= f64::MIN_POSITIVE {
        return None;
    }
    let square = [-edge[1] / length, edge[0] / length];
    let start = 2.0 * half[0].hypot(half[1]) + START_GAP_MM;
    let along = pointer.map_or(start, |at| {
        (at[0] - from[0]) * square[0] + (at[1] - from[1]) * square[1]
    });
    Some([0, 1].map(|k| from[k] + along * square[k]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_preview_stays_square_to_the_edge() {
        let level = [[0.0, 0.0], [10.0, 0.0]];
        let from = [5.0, -5.0];
        let half = [3.0, 4.0];
        let place = |pointer| beside_edge(level, from, half, pointer);
        assert_eq!(place(Some([90.0, 40.0])), Some([5.0, 40.0]));
        assert_eq!(place(None), Some([5.0, 25.0]));
        let point = [[1.0, 1.0]; 2];
        assert_eq!(beside_edge(point, from, half, None), None);
    }
}
