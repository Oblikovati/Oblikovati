// SPDX-License-Identifier: GPL-2.0-only
use super::{
    CopyIdentities, OwnedSketchGeometry, PreparedSelectionCopy, Sketch2D, SketchEntityId,
    SketchError, copy_selection_error, entity_geometry,
};
use crate::sketch::{SketchArc2D, SketchSpline2D, SketchText2D};
impl PreparedSelectionCopy {
    pub(super) fn append(
        &self,
        target: &mut Sketch2D,
        identities: &CopyIdentities,
    ) -> Result<(), SketchError> {
        let catalogue = entity_geometry::catalogue(&self.source);
        for source in &self.sources {
            let shape = catalogue
                .get(source)
                .ok_or_else(|| copy_selection_error(*source))?;
            self.append_shape(target, *shape, identities)?;
        }
        Ok(())
    }
    fn append_shape(
        &self,
        target: &mut Sketch2D,
        shape: OwnedSketchGeometry<'_>,
        ids: &CopyIdentities,
    ) -> Result<(), SketchError> {
        let id = ids.get(shape.id())?;
        if let OwnedSketchGeometry::Point(point) = shape {
            if self.selected.contains(&point.id) {
                target.add_point(id, point.position)?;
            } else {
                target.add_defining_point(id, point.position)?;
            }
            return target.copy_entity_roles(&self.source, point.id, id);
        }
        append_curve(target, shape, ids, id)?;
        target.copy_entity_roles(&self.source, shape.id(), id)
    }
}

fn append_curve(
    target: &mut Sketch2D,
    shape: OwnedSketchGeometry<'_>,
    ids: &CopyIdentities,
    id: SketchEntityId,
) -> Result<(), SketchError> {
    match shape {
        OwnedSketchGeometry::Line(line) => target.add_line(id, ids.pair(line.endpoints)?),
        OwnedSketchGeometry::Circle(c) => target.add_circle(id, ids.get(c.center)?, c.radius),
        OwnedSketchGeometry::Arc(arc) => append_arc(target, arc, ids, id),
        OwnedSketchGeometry::Ellipse(e) => {
            target.add_ellipse(e.copy_identity(id, ids.get(e.center())?)?)
        }
        OwnedSketchGeometry::Spline(spline) => append_spline(target, spline, ids, id),
        OwnedSketchGeometry::Text(text) => append_text(target, text, ids, id),
        OwnedSketchGeometry::EquationCurve(curve) => append_equation_curve(target, curve, ids, id),
        _ => Err(copy_selection_error(shape.id())),
    }
}

fn append_text(
    target: &mut Sketch2D,
    text: &SketchText2D,
    ids: &CopyIdentities,
    id: SketchEntityId,
) -> Result<(), SketchError> {
    let geometry_path = text.geometry_path.as_ref().and_then(|layout| {
        ids.get(layout.path).ok().map(|path| {
            let mut copy = layout.clone();
            copy.path = path;
            copy
        })
    });
    target.add_text(SketchText2D {
        id,
        anchor: ids.get(text.anchor)?,
        geometry_path,
        ..text.clone()
    })
}

fn append_equation_curve(
    target: &mut Sketch2D,
    curve: &crate::sketch::SketchEquationCurve2D,
    ids: &CopyIdentities,
    id: SketchEntityId,
) -> Result<(), SketchError> {
    let endpoints = curve.endpoints.map(|ends| ids.pair(ends)).transpose()?;
    target.add_equation_curve(crate::sketch::SketchEquationCurve2D {
        id,
        ordinal: target.next_equation_curve_ordinal(),
        endpoints,
        ..curve.clone()
    })
}
fn append_spline(
    target: &mut Sketch2D,
    spline: &SketchSpline2D,
    ids: &CopyIdentities,
    id: SketchEntityId,
) -> Result<(), SketchError> {
    let points = spline
        .points()
        .iter()
        .map(|point| ids.get(*point))
        .collect::<Result<_, _>>()?;
    target.add_spline(SketchSpline2D::new(
        id,
        points,
        spline.closed(),
        spline.kind(),
    )?)
}

fn append_arc(
    target: &mut Sketch2D,
    arc: SketchArc2D,
    ids: &CopyIdentities,
    id: SketchEntityId,
) -> Result<(), SketchError> {
    let center = ids.get(arc.center)?;
    let endpoints = ids.pair([arc.start, arc.end])?;
    target.add_arc(id, center, endpoints, arc.counter_clockwise)
}
