// SPDX-License-Identifier: GPL-2.0-only
//! Built-in fully constrained parametric rectangular prism sample Part (`#4308`).

use super::{PartDocument, validation_err};
use crate::feature::{
    part::PartFeatureDefinition,
    sketch_prism::{SketchDirectedCurve, SketchPrismDefinition, SketchPrismSelection},
    work_geometry::DatumLength,
};
use oblikovati_foundation::{DocumentId, DomainError};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};

impl PartDocument {
    /// Build a fully constrained (`DOF = 0`) 6×4×2.5 cm parametric prism Part driven by
    /// `width`, `height`, and `depth`; example: `PartDocument::sample_prism(id, "SampleBlock")?`.
    pub fn sample_prism(
        id: DocumentId,
        display_name: impl Into<String>,
    ) -> Result<Self, DomainError> {
        let mut doc = Self::new(id, display_name);
        let width_id = doc.add_user_parameter("width", "6 cm")?.raw();
        let height_id = doc.add_user_parameter("height", "4 cm")?.raw();
        let depth_id = doc.add_user_parameter("depth", "2.5 cm")?.raw();
        let sketch = sample_rectangle_sketch(width_id, height_id)?;
        let sketch_id = doc.add_sketch("BaseProfile", SketchPlane::xy(), sketch)?;
        let prism = sample_prism_definition(sketch_id, depth_id)?;
        doc.append_feature(
            "Extrusion1",
            PartFeatureDefinition::SketchPrism(Box::new(prism)),
        )?;
        Ok(doc)
    }
}

fn sample_prism_definition(
    sketch_id: oblikovati_sketch::DocumentSketchId,
    depth_id: u64,
) -> Result<SketchPrismDefinition, DomainError> {
    let outer = (101..=104).map(forward_curve).collect();
    let selection = SketchPrismSelection {
        outer,
        holes: vec![],
    };
    let zero = DatumLength::Constant(0.0);
    let vector = [zero, zero, DatumLength::Parameter(depth_id)];
    SketchPrismDefinition::new(sketch_id, selection, vector)
        .map_err(|e| validation_err("sample prism", e))
}

fn forward_curve(id: u64) -> SketchDirectedCurve {
    SketchDirectedCurve {
        curve: SketchEntityId(id),
        reversed: false,
    }
}

fn sample_rectangle_sketch(width_id: u64, height_id: u64) -> Result<Sketch2D, DomainError> {
    let mut geom = Sketch2D::default();
    let corners = [[0.0, 0.0], [6.0, 0.0], [6.0, 4.0], [0.0, 4.0]];
    for (idx, pos) in corners.into_iter().enumerate() {
        geom.add_point(SketchEntityId(idx as u64 + 1), pos)
            .map_err(|e| validation_err("sample point", e))?;
    }
    for idx in 0..4u64 {
        let endpoints = [idx + 1, (idx + 1) % 4 + 1].map(SketchEntityId);
        geom.add_line(SketchEntityId(101 + idx), endpoints)
            .map_err(|e| validation_err("sample line", e))?;
    }
    add_sample_constraints(&mut geom, width_id, height_id)?;
    Ok(geom)
}

fn add_sample_constraints(
    geom: &mut Sketch2D,
    width_id: u64,
    height_id: u64,
) -> Result<(), DomainError> {
    let ids = [1, 2, 3, 4].map(SketchEntityId);
    let err = |e| validation_err("sample constraint", e);
    geom.add_ground_point(1, ids[0]).map_err(err)?;
    for (id, pair) in [(2, [ids[0], ids[1]]), (5, [ids[2], ids[3]])] {
        geom.add_horizontal_constraint(id, pair).map_err(err)?;
    }
    for (id, pair) in [(3, [ids[1], ids[2]]), (4, [ids[0], ids[3]])] {
        geom.add_vertical_constraint(id, pair).map_err(err)?;
    }
    geom.add_axis_distance_constraint(6, [ids[0], ids[1]], width_id, true)
        .map_err(err)?;
    geom.add_axis_distance_constraint(7, [ids[1], ids[2]], height_id, false)
        .map_err(err)?;
    Ok(())
}
