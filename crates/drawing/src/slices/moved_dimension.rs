// SPDX-License-Identifier: GPL-2.0-only
//! A dimension that goes to another view: its ends stay on the same edges of the model (#4434).

use super::{
    DrawingCommandSlice,
    baseline::NO_LENGTH_MM,
    followed_dimensions::{edges_of, follow, followed_dimension},
    wire::{find_view, wire_err},
    wire_dimensions_fmt::wire_kind_str,
};
use crate::{
    model::{DrawingDimensionDefinition, DrawingDocument},
    models::DrawingModels,
    presentation::ModelEdges,
};
use oblikovati_foundation::DomainError;

impl DrawingCommandSlice {
    /// Attach a dimension to the same edges in another view of the sheet. A view that does not
    /// show these edges is refused, and the dimension stays in its view.
    /// Example: `DrawingCommandSlice::move_dimension_to_view(&mut drawing, &models, &name, "VIEW2")?`.
    pub fn move_dimension_to_view(
        doc: &mut DrawingDocument,
        models: &DrawingModels<'_>,
        name: &str,
        view: &str,
    ) -> Result<(), DomainError> {
        let refused = |cause: String| wire_err("moveDimension", cause);
        let sheet = doc.active_sheet();
        let mut own = doc.dimensions_on_sheet(sheet).into_iter();
        let own = own.find(|dimension| dimension.name == name);
        let own = own.ok_or_else(|| refused(format!("a dimension, got {name:?}")))?;
        let own = followed_dimension(doc, sheet, models, own);
        require_same_model(doc, &own.view_name, view)?;
        let edges = edges_of(&doc.sheets()[sheet].views, view, models).map_err(refused)?;
        let moved = attached(&own, view, &edges).map_err(refused)?;
        doc.update_drawing_dimension(sheet, moved)
            .map_err(|cause| wire_err("moveDimension", cause))
    }
}

/// Two models can have equal edge keys, thus the keys alone do not prove a common edge.
fn require_same_model(doc: &DrawingDocument, from: &str, to: &str) -> Result<(), DomainError> {
    let sheet = doc.active_sheet();
    let views = &doc.sheets()[sheet].views;
    let model = |name| -> Result<_, DomainError> {
        Ok(find_view(doc, sheet, name)?.resolved_model_reference(views, ""))
    };
    let [from, to] = [model(from)?, model(to)?];
    if from == to {
        return Ok(());
    }
    let expected = format!("a view of the model {from:?}, got a view of {to:?}");
    Err(wire_err("moveDimension", expected))
}

/// The number of points that the dimension needs; all of them must be in `view`.
fn require_points(
    own: &DrawingDimensionDefinition,
    view: &str,
    edges: &ModelEdges<'_>,
) -> Result<usize, String> {
    let is_round = matches!(wire_kind_str(own), "radius" | "diameter");
    let end = own.end_on.as_ref().filter(|_| !is_round);
    let needed = if is_round { 1 } else { 2 };
    let points = own.start_on.iter().chain(end);
    let points = points.filter_map(|on| edges.place(edges.point_of(on)?));
    let shown = points.count();
    if shown < needed {
        return Err(format!(
            "{needed} attachment points in the view {view:?}, got {shown}"
        ));
    }
    Ok(needed)
}

fn attached(
    own: &DrawingDimensionDefinition,
    view: &str,
    edges: &ModelEdges<'_>,
) -> Result<DrawingDimensionDefinition, String> {
    let needed = require_points(own, view, edges)?;
    let mut asked = own.clone();
    view.clone_into(&mut asked.view_name);
    asked.baseline_set_id = None;
    let moved = follow(&asked, edges);
    match moved.lost {
        Some(cause) => Err(cause),
        None if needed == 2 && has_no_size(&moved.dimension) => Err(format!(
            "attachment points with a distance in the view {view:?}, got one point"
        )),
        None => Ok(moved.dimension),
    }
}

fn has_no_size(dimension: &DrawingDimensionDefinition) -> bool {
    wire_kind_str(dimension) != "angular" && dimension.model_value_mm <= NO_LENGTH_MM
}

#[cfg(test)]
#[path = "moved_dimension_tests.rs"]
mod tests;
