// SPDX-License-Identifier: GPL-2.0-only
//! The sizes of a new sketch entity that keep their parameter (#4426).
//!
//! The API contract wants a driving dimension for each size that uses a parameter. A shape of
//! several curves then also gets the relations that keep its form, because one dimension measures
//! only one of its curves. A shape with literal sizes stays free, as the contract says.

use super::{sketch::sketch_err, sketch_entity_input::refers_to_parameter};
use oblikovati_api::{
    types::*,
    wire::{AddConstraintArgs, AddDimensionArgs, AddSketchEntityArgs, AddSketchEntityResult},
};
use oblikovati_foundation::{Document, DomainError};
use oblikovati_part::PartDocument;
use oblikovati_sketch::{DocumentSketchId, Sketch2D, SketchConstraintSlice};

/// What the dimension of a size measures in the new shape.
#[derive(Clone, Copy)]
enum Measured {
    Curve(usize),
    LastCurve,
    CenterToFirstEdge,
}

/// A size that uses a parameter, and the dimension that keeps it.
pub(super) struct KeptSize {
    kind: DimensionConstraintKind,
    measured: Measured,
    expression: String,
}

/// Find the sizes that use a parameter. A size that the entity cannot keep is refused.
pub(super) fn kept_sizes(
    doc: &PartDocument,
    args: &AddSketchEntityArgs,
) -> Result<Vec<KeptSize>, DomainError> {
    let sizes = [
        ("radius", &args.radius),
        ("width", &args.width),
        ("majorRadius", &args.major_radius),
        ("minorRadius", &args.minor_radius),
        ("distance2", &args.distance2),
    ];
    let linked = sizes.into_iter();
    let linked = linked.filter(|(_, source)| refers_to_parameter(doc, source));
    linked
        .map(|(field, source)| kept_size(args, field, source))
        .collect()
}

fn kept_size(
    args: &AddSketchEntityArgs,
    field: &str,
    source: &str,
) -> Result<KeptSize, DomainError> {
    let (kind, measured) = dimension_of(args, field).ok_or_else(|| {
        let subject = format!("{} {:?}", args.kind, args.variant);
        sketch_err(format!(
            "{subject} {field} {source:?}: expected a length without a parameter, because this entity cannot keep the parameter"
        ))
    })?;
    Ok(KeptSize {
        kind,
        measured,
        expression: source.trim().to_owned(),
    })
}

fn has_single_point(args: &AddSketchEntityArgs) -> bool {
    let pts = args.points.as_ref().map_or(0, Vec::len);
    let exprs = args.point_exprs.as_ref().map_or(0, Vec::len);
    pts.max(exprs) < 2
}

fn dimension_of(
    args: &AddSketchEntityArgs,
    field: &str,
) -> Option<(DimensionConstraintKind, Measured)> {
    let one = has_single_point(args);
    Some(match (args.kind.as_str(), args.variant.as_str(), field) {
        ("circle", "threePoint", _) => return None,
        ("circle" | "fillet", _, "radius") => (DIM_CONSTRAINT_RADIUS, Measured::Curve(0)),
        ("polygon", "circumscribed", "radius") if one => {
            (DIM_CONSTRAINT_OFFSET, Measured::CenterToFirstEdge)
        }
        ("polygon", _, "radius") if one => (DIM_CONSTRAINT_RADIUS, Measured::LastCurve),
        ("slot", _, "width") => (DIM_CONSTRAINT_DIAMETER, Measured::Curve(3)),
        ("ellipse", _, "majorRadius") => (DIM_CONSTRAINT_ELLIPSE_RADIUS, Measured::Curve(0)),
        ("ellipse", _, "minorRadius") => (DIM_CONSTRAINT_ELLIPSE_MINOR_RADIUS, Measured::Curve(0)),
        _ => return None,
    })
}

/// Add the relations that keep the form of a shape while its dimension changes it.
pub(super) fn keep_form(
    doc: &mut PartDocument,
    geometry: &mut Sketch2D,
    args: &AddSketchEntityArgs,
    created: &AddSketchEntityResult,
) -> Result<(), DomainError> {
    let relations = match args.kind.as_str() {
        "slot" => slot_relations(created),
        "polygon" => polygon_relations(created),
        _ => Vec::new(),
    };
    for (kind, entities) in relations {
        apply_form_relation(doc, geometry, kind, entities)?;
    }
    Ok(())
}

fn apply_form_relation(
    doc: &mut PartDocument,
    geometry: &mut Sketch2D,
    kind: GeometricConstraintKind,
    entities: Vec<u64>,
) -> Result<(), DomainError> {
    let req = AddConstraintArgs {
        kind: kind.0.into_owned(),
        entities: Some(entities),
        ..Default::default()
    };
    let id = doc.base_mut().reservations_mut().allocate()?;
    SketchConstraintSlice::add_constraint(geometry, &req, id, doc.parameters(), &[])
}

type Relation = (GeometricConstraintKind, Vec<u64>);

fn slot_relations(created: &AddSketchEntityResult) -> Vec<Relation> {
    let sides = curves(created);
    let &[first, end, second, start] = sides.as_slice() else {
        return Vec::new();
    };
    let tangent = [[first, end], [second, end], [second, start], [first, start]];
    let tangent = tangent.map(|pair| (GEO_CONSTRAINT_TANGENT, pair.to_vec()));
    // The two sides of a curved slot are arcs, and each arc has its own center point.
    let centers = created.point_i_ds.as_deref().and_then(|ids| ids.get(4..6));
    let curved = created
        .point_i_ds
        .as_ref()
        .is_some_and(|ids| ids.len() == 8);
    let sides = match centers.filter(|_| curved) {
        Some(centers) => (GEO_CONSTRAINT_COINCIDENT, centers.to_vec()),
        None => (GEO_CONSTRAINT_PARALLEL, vec![first, second]),
    };
    // The centers come first, because the tangencies of the arcs use them.
    std::iter::once(sides).chain(tangent).collect()
}

/// All corners are on the construction circle, and all edges have the same length.
fn polygon_relations(created: &AddSketchEntityResult) -> Vec<Relation> {
    let curves = curves(created);
    let Some((circle, edges)) = curves.split_last() else {
        return Vec::new();
    };
    let corners = created.point_i_ds.iter().flatten().skip(1);
    let radial = corners.map(|corner| (GEO_CONSTRAINT_POINT_ON_CIRCLE, vec![*corner, *circle]));
    let equal = edges.windows(2);
    let equal = equal.map(|pair| (GEO_CONSTRAINT_EQUAL_LENGTH, pair.to_vec()));
    radial.chain(equal).collect()
}

fn curves(created: &AddSketchEntityResult) -> Vec<u64> {
    let all = created.entity_i_ds.clone();
    all.unwrap_or_else(|| vec![created.entity_id])
}

/// Add the driving dimension of each kept size.
pub(super) fn keep_sizes(
    doc: &mut PartDocument,
    sketch: DocumentSketchId,
    sizes: Vec<KeptSize>,
    created: &AddSketchEntityResult,
) -> Result<(), DomainError> {
    for size in sizes {
        let request = size.dimension(created)?;
        doc.add_sketch_dimension(sketch, &request)?;
    }
    Ok(())
}

impl KeptSize {
    fn dimension(self, created: &AddSketchEntityResult) -> Result<AddDimensionArgs, DomainError> {
        let curves = curves(created);
        let points = created.point_i_ds.as_deref().unwrap_or_default();
        let measured = match self.measured {
            Measured::Curve(index) => curves.get(index).map(|curve| vec![*curve]),
            Measured::LastCurve => curves.last().map(|curve| vec![*curve]),
            Measured::CenterToFirstEdge => {
                let ends = points.first().zip(curves.first());
                ends.map(|(center, edge)| vec![*center, *edge])
            }
        };
        let missing = || sketch_err(format!("{} dimension: expected a curve", self.kind.0));
        Ok(AddDimensionArgs {
            entities: Some(measured.ok_or_else(missing)?),
            kind: self.kind.0.into_owned(),
            expression: self.expression,
            ..Default::default()
        })
    }
}
