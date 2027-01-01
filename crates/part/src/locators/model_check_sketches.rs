// SPDX-License-Identifier: GPL-2.0-only
//! The curves of the sketches that Check Model examines (#4405).

use super::{LocatorOptions, list_field::OBJECTS, model_check_objects::CheckedObject};
use crate::{
    PartDocument,
    eval::EvaluatedPart,
    feature::surfacing_feature::{sketch2d_curves, spatial_sketch_curves},
    kernel::curve_projection::source_edge,
    sketch::{SketchEntityId, SketchPlane},
    surfacing::NurbsCurve3D,
};
use oblikovati_sketch::{PlacedSketch, Sketch3D};

/// A curve of a sketch belongs to no body.
const NO_BODY: usize = usize::MAX;

/// A sketch with its name.
struct SketchCurves {
    name: String,
    /// The text of the selection of the complete sketch.
    tag: String,
    curves: Vec<(String, SketchEntityId, NurbsCurve3D)>,
}

impl SketchCurves {
    /// "Active" keeps the `picked` curves, and all curves of a picked sketch.
    fn checked(&self, scope: usize, picked: &[String]) -> Result<Vec<CheckedObject>, String> {
        let is_full = scope != 1 || picked.contains(&self.tag);
        let curves = self.curves.iter();
        let curves = curves.filter(|(tag, ..)| is_full || picked.contains(tag));
        let object = |(tag, id, curve): &(String, SketchEntityId, NurbsCurve3D)| {
            let name = format!("{} Curve {}", self.name, id.0);
            let part = ((tag.clone(), source_edge(curve)?), true);
            Ok(CheckedObject::new(&name, NO_BODY, part))
        };
        curves.map(object).collect()
    }
}

impl EvaluatedPart {
    /// The curves of the 2D and the 3D sketches. Construction geometry does not go into a transfer.
    pub(super) fn checked_sketch_curves(
        &self,
        part: &PartDocument,
        options: &LocatorOptions,
        picked: &[String],
    ) -> Result<Vec<CheckedObject>, String> {
        let scope = OBJECTS.of(options);
        let mut sketches = self.planar_curves(part, scope == 0)?;
        sketches.extend(spatial_curves(part, scope == 0)?);
        let checked = sketches.iter().map(|it| it.checked(scope, picked));
        Ok(checked.collect::<Result<Vec<_>, _>>()?.concat())
    }

    fn planar_curves(
        &self,
        part: &PartDocument,
        only_shown: bool,
    ) -> Result<Vec<SketchCurves>, String> {
        let planes = self.sketch_planes(part);
        let all = part.sketches().sketches().iter();
        let shown = all.filter(|sketch| sketch.visible() || !only_shown);
        let placed = shown.filter_map(|sketch| Some((sketch, *planes.get(&sketch.id())?)));
        placed
            .map(|(sketch, plane)| curves_on(sketch, plane))
            .collect()
    }
}

fn curves_on(sketch: &PlacedSketch, plane: SketchPlane) -> Result<SketchCurves, String> {
    let (geometry, tag) = (sketch.geometry(), format!("sketch:{}", sketch.id().0));
    let curves = sketch2d_curves(geometry, plane)?.into_iter();
    let curves = curves.filter(|(id, _)| geometry.is_construction(*id) == Ok(false));
    let named = curves.map(|(id, curve)| (format!("{tag}/entity/{}", id.0), id, curve));
    Ok(SketchCurves {
        name: sketch.name().to_owned(),
        curves: named.collect(),
        tag,
    })
}

fn spatial_curves(part: &PartDocument, only_shown: bool) -> Result<Vec<SketchCurves>, String> {
    let sketches = part.sketches().spatial_sketches().iter();
    let sketches = sketches.filter(|sketch| sketch.visible() || !only_shown);
    let read = |sketch: &Sketch3D| {
        let id = sketch.id().0;
        let curves = spatial_sketch_curves(sketch)?.into_iter();
        let curves = curves.filter(|(id, _)| sketch.is_entity_construction(*id) != Some(true));
        let named = curves.map(|(id, curve)| (format!("entity:{}", id.0), id, curve));
        Ok(SketchCurves {
            name: sketch
                .name()
                .map_or_else(|| format!("3D Sketch{id}"), str::to_owned),
            tag: format!("sketch:{id}"),
            curves: named.collect(),
        })
    };
    sketches.map(read).collect()
}
