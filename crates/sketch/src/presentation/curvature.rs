// SPDX-License-Identifier: GPL-2.0-only
//! Disposable stroke geometry for the sketch curvature inspection comb (#4308).

use super::types::{
    SketchLineStyle, SketchRenderBatch, SketchRenderDecline, SketchRenderItem,
    SketchRenderPrimitive, ViewportSketchCurvature, ViewportSketchDisplay,
};
use crate::kernel::planar_curve::{
    PlanarCurvatureStation, sample_planar_curvature, sketch::resolve_sketch_curve,
};
use crate::sketch::{OwnedSketchGeometry, Sketch2D, SketchEntityId};
use oblikovati_api::types::Rgba;
use oblikovati_command_core::CurvatureCombLook;
use std::collections::BTreeSet;

impl Sketch2D {
    /// True for a curve that can show a curvature comb. A line has no curvature.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId};
    /// assert!(!Sketch2D::default().has_curvature(SketchEntityId(1)));
    /// ```
    pub fn has_curvature(&self, id: SketchEntityId) -> bool {
        let index = self.read_index();
        index.entity(id).is_ok_and(|entity| {
            !matches!(
                entity,
                OwnedSketchGeometry::Point(_)
                    | OwnedSketchGeometry::Line(_)
                    | OwnedSketchGeometry::Text(_)
            )
        })
    }

    /// True for an open curve that can participate in Close Loop (e.g. an arc or line) (#4430).
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId};
    /// assert!(!Sketch2D::default().is_open_curve(SketchEntityId(1)));
    /// ```
    pub fn is_open_curve(&self, id: SketchEntityId) -> bool {
        let index = self.read_index();
        index.entity(id).is_ok_and(|entity| {
            matches!(
                entity,
                OwnedSketchGeometry::Line(_)
                    | OwnedSketchGeometry::Arc(_)
                    | OwnedSketchGeometry::Spline(_)
                    | OwnedSketchGeometry::OffsetSpline(_)
                    | OwnedSketchGeometry::EquationCurve(_)
            )
        })
    }
}

/// The combs of the curves that this sketch still has.
pub(super) fn comb_requests(
    sketch: &Sketch2D,
    (combs, look): (&BTreeSet<SketchEntityId>, CurvatureCombLook),
) -> Vec<ViewportSketchCurvature> {
    let curves = combs.iter().filter(|id| sketch.has_curvature(**id));
    let request = |entity: &SketchEntityId| ViewportSketchCurvature {
        entity: *entity,
        intervals: look.teeth(),
        envelope_ratio: look.reach(),
    };
    curves.map(request).collect()
}

pub(super) fn append_curvature(
    batch: &mut SketchRenderBatch,
    sketch: &ViewportSketchDisplay,
    color: &Rgba,
) {
    for &request in &sketch.curvature {
        append_curvature_item(batch, sketch, request, color);
    }
}

fn append_curvature_item(
    batch: &mut SketchRenderBatch,
    sketch: &ViewportSketchDisplay,
    request: ViewportSketchCurvature,
    color: &Rgba,
) {
    let key = (sketch.sketch.0, request.entity.0);
    push_curvature_result(batch, key, build_comb(sketch, request, color));
}

fn push_curvature_result(
    batch: &mut SketchRenderBatch,
    key: (u64, u64),
    result: Result<Option<SketchRenderPrimitive>, String>,
) {
    match result {
        Ok(Some(primitive)) => batch.items.push(SketchRenderItem {
            entity_key: Some(key),
            is_text: false,
            primitive,
        }),
        Ok(None) => (),
        Err(cause) => batch.declines.push(SketchRenderDecline {
            sketch: key.0,
            entity: key.1,
            cause,
        }),
    }
}

fn build_comb(
    sketch: &ViewportSketchDisplay,
    request: ViewportSketchCurvature,
    color: &Rgba,
) -> Result<Option<SketchRenderPrimitive>, String> {
    let definition =
        resolve_sketch_curve(&sketch.geometry, request.entity).map_err(|e| e.to_string())?;
    let stations =
        sample_planar_curvature(&definition, request.intervals).map_err(|e| e.to_string())?;
    let paths = comb_paths(&stations, request.envelope_ratio)?;
    if paths.is_empty() {
        return Ok(None);
    }
    Ok(Some(comb_primitive(sketch, paths, color)))
}

fn comb_primitive(
    sketch: &ViewportSketchDisplay,
    paths: Vec<Vec<[f64; 2]>>,
    color: &Rgba,
) -> SketchRenderPrimitive {
    SketchRenderPrimitive::Paths2D {
        plane: sketch.plane.into(),
        paths,
        color: color.clone(),
        line_style: SketchLineStyle::Solid,
        width: 1.0,
        transient: true,
    }
}

pub(super) fn comb_paths(
    stations: &[PlanarCurvatureStation],
    envelope_ratio: f64,
) -> Result<Vec<Vec<[f64; 2]>>, String> {
    if !(0. ..=1.).contains(&envelope_ratio) {
        return Err(format!(
            "curvature envelope ratio {envelope_ratio}: expected 0..=1"
        ));
    }
    let peak = stations
        .iter()
        .map(|p| p.curvature[0].hypot(p.curvature[1]))
        .fold(0., f64::max);
    if peak == 0. || envelope_ratio == 0. {
        return Ok(Vec::new());
    }
    let reach = curve_span(stations) * envelope_ratio;
    Ok(build_comb_teeth(stations, peak, reach))
}

fn build_comb_teeth(
    stations: &[PlanarCurvatureStation],
    peak: f64,
    reach: f64,
) -> Vec<Vec<[f64; 2]>> {
    let mut envelope = Vec::with_capacity(stations.len());
    let mut paths = Vec::with_capacity(stations.len() + 1);
    for station in stations {
        let tip = std::array::from_fn(|axis| {
            station.position[axis] - (station.curvature[axis] / peak) * reach
        });
        envelope.push(tip);
        paths.push(vec![station.position, tip]);
    }
    paths.push(envelope);
    paths
}

fn curve_span(stations: &[PlanarCurvatureStation]) -> f64 {
    let mut minimum = [f64::INFINITY; 2];
    let mut maximum = [f64::NEG_INFINITY; 2];
    for point in stations {
        for (axis, coordinate) in point.position.into_iter().enumerate() {
            minimum[axis] = minimum[axis].min(coordinate);
            maximum[axis] = maximum[axis].max(coordinate);
        }
    }
    (maximum[0] - minimum[0]).max(maximum[1] - minimum[1])
}
