// SPDX-License-Identifier: GPL-2.0-only
//! The dimensions that a drawing tool leaves in the sketch, and the sizes of a chamfer that follow
//! other ones (#4430).

use crate::workspace_sketch_commit::PanelValues;
use oblikovati_api::{types::OverConstrainedDimensionBehavior, wire::AddDimensionArgs};
use oblikovati_foundation::{DocumentSketchId, DomainError};
use oblikovati_part::PartDocument;
use oblikovati_sketch::{SketchToolSlice, SketchWireSession};

/// The text of each size, and the name of the parameter that it became.
pub(crate) type KeptSizes = Vec<(String, String)>;

/// The tool, its values, and the session of the document.
type ToolSource<'a> = (&'a SketchToolSlice, &'a PanelValues, &'a SketchWireSession);

/// Add the dimensions `sizes` of the tool; returns their parameters.
pub(crate) fn add_tool_sizes(
    part: &mut PartDocument,
    sketch: DocumentSketchId,
    source: ToolSource<'_>,
    (sizes, over_constrained): (&[AddDimensionArgs], OverConstrainedDimensionBehavior),
) -> Result<KeptSizes, DomainError> {
    let mut names: Vec<String> = Vec::with_capacity(sizes.len());
    for size in sizes {
        let mut size = size.clone();
        if let Some(followed) = followed_parameter(part, sketch, source, (&names, &size)) {
            size.expression = followed;
        }
        let made = part.add_tool_sketch_dimension(sketch, &size, over_constrained)?;
        names.push(made.parameter);
    }
    let texts = sizes.iter().map(|size| size.expression.clone());
    Ok(texts.zip(names).collect())
}

fn followed_parameter(
    part: &PartDocument,
    sketch: DocumentSketchId,
    (tool, values, session): ToolSource<'_>,
    (made, size): (&[String], &AddDimensionArgs),
) -> Option<String> {
    let source = tool.linked_size(values, (session, sketch.0), made, &size.expression);
    // Undo can remove the first corner while the tool is open.
    source.filter(|name| part.parameters().find(name).is_some())
}
