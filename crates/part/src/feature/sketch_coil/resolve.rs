// SPDX-License-Identifier: GPL-2.0-only
//! Resolve authored Coil inputs against current sketch geometry, datums, and parameters.
use super::*;
use crate::{
    feature::{
        FeatureReadFootprint, work_axis::WorkAxisReferenceExt,
        work_geometry::WorkGeometryEvaluation,
    },
    history::{DocumentSnapshot, ResolvedDocumentSketch},
};
use oblikovati_parameters::ParameterCollection;

const EPSILON: f64 = 1e-9;

type CoilEndAngles = Option<(f64, f64)>;
type CoilEnds = (CoilEndAngles, CoilEndAngles);
type CoilAxis = ([f64; 3], [f64; 3]);
type CoilSizing = (f64, f64, bool);

/// Current evaluated Coil inputs ready for certified Martensite construction.
#[derive(Debug)]
pub struct ResolvedSketchCoil<'a> {
    pub sketch: ResolvedDocumentSketch<'a>,
    pub selection: &'a SketchPrismSelection,
    pub axis_origin: [f64; 3],
    pub axis_direction: [f64; 3],
    pub pitch: f64,
    pub revolutions: f64,
    pub taper: f64,
    pub spiral: bool,
    pub handedness: CoilHandedness,
    pub start_end: Option<(f64, f64)>,
    pub end_end: Option<(f64, f64)>,
}

impl SketchCoilDefinition {
    /// Resolve current profile, axis, and sizing parameters using evaluated Part datums.
    pub fn resolve_with_datums<'a>(
        &'a self,
        snapshot: &'a DocumentSnapshot,
        datums: &WorkGeometryEvaluation,
    ) -> Result<ResolvedSketchCoil<'a>, String> {
        let sketch = snapshot
            .require_converged_resolved_sketch_with_datums(self.sketch, datums)
            .map_err(|cause| format!("coil sketch: {cause}"))?;
        self.resolve_on_sketch(snapshot, datums, sketch)
    }

    pub(in crate::feature) fn resolve_for_replay<'a>(
        &'a self,
        snapshot: &'a DocumentSnapshot,
        datums: &WorkGeometryEvaluation,
    ) -> Result<ResolvedSketchCoil<'a>, String> {
        let sketch = snapshot
            .require_converged_sketch_with_datums(self.sketch, datums)
            .map_err(|cause| format!("coil sketch: {cause}"))?;
        self.resolve_on_sketch(snapshot, datums, sketch)
    }

    fn resolve_on_sketch<'a>(
        &'a self,
        snapshot: &'a DocumentSnapshot,
        datums: &WorkGeometryEvaluation,
        sketch: ResolvedDocumentSketch<'a>,
    ) -> Result<ResolvedSketchCoil<'a>, String> {
        let axis = self.resolve_coil_axis(&sketch, datums)?;
        let sizing = self.resolve_coil_sizing(&snapshot.parameters)?;
        let taper = resolve_coil_taper(self.taper, sizing.2, &snapshot.parameters)?;
        let ends = self.resolve_coil_ends(&snapshot.parameters)?;
        Ok(self.build_resolved_coil(sketch, axis, sizing, (taper, ends)))
    }

    fn build_resolved_coil<'a>(
        &'a self,
        sketch: ResolvedDocumentSketch<'a>,
        (axis_origin, axis_direction): CoilAxis,
        (pitch, revolutions, spiral): CoilSizing,
        (taper, (start_end, end_end)): (f64, CoilEnds),
    ) -> ResolvedSketchCoil<'a> {
        ResolvedSketchCoil {
            sketch,
            selection: &self.selection,
            axis_origin,
            axis_direction,
            pitch,
            revolutions,
            taper,
            spiral,
            handedness: self.handedness,
            start_end,
            end_end,
        }
    }

    fn resolve_coil_axis(
        &self,
        sketch: &ResolvedDocumentSketch<'_>,
        datums: &WorkGeometryEvaluation,
    ) -> Result<([f64; 3], [f64; 3]), String> {
        let (origin, mut direction) = resolve_axis(self.axis, sketch, datums)?;
        if self.axis_reversed {
            direction = direction.map(|v| -v);
        }
        Ok((origin, direction))
    }

    fn resolve_coil_ends(&self, params: &ParameterCollection<u64>) -> Result<CoilEnds, String> {
        let start = resolve_coil_end(self.start_end, "start", params)?;
        let end = resolve_coil_end(self.end_end, "end", params)?;
        Ok((start, end))
    }

    fn resolve_coil_sizing(
        &self,
        params: &ParameterCollection<u64>,
    ) -> Result<(f64, f64, bool), String> {
        match self.method {
            CoilMethod::PitchAndRevolution => self.resolve_pitch_revs(params, false),
            CoilMethod::RevolutionAndHeight => self.resolve_rev_height(params),
            CoilMethod::PitchAndHeight => self.resolve_pitch_height(params),
            CoilMethod::Spiral => self.resolve_pitch_revs(params, true),
        }
    }

    fn resolve_pitch_revs(
        &self,
        params: &ParameterCollection<u64>,
        spiral: bool,
    ) -> Result<(f64, f64, bool), String> {
        let pitch = resolve_coil_len(self.pitch, "pitch", params)?;
        let revs = resolve_coil_revs(self.revolutions)?;
        Ok((pitch, revs, spiral))
    }

    fn resolve_rev_height(
        &self,
        params: &ParameterCollection<u64>,
    ) -> Result<(f64, f64, bool), String> {
        let revs = resolve_coil_revs(self.revolutions)?;
        let height = resolve_coil_len(self.height, "height", params)?;
        Ok((height / revs, revs, false))
    }

    fn resolve_pitch_height(
        &self,
        params: &ParameterCollection<u64>,
    ) -> Result<(f64, f64, bool), String> {
        let pitch = resolve_coil_len(self.pitch, "pitch", params)?;
        let height = resolve_coil_len(self.height, "height", params)?;
        Ok((pitch, height / pitch, false))
    }

    /// Attribute sketch, axis, Boolean target, and parameter dependencies.
    pub fn reads<S: crate::eval_source::PartEvalSource + ?Sized>(
        &self,
        snapshot: &S,
    ) -> Result<FeatureReadFootprint, String> {
        let part = snapshot.to_part_eval_snapshot();
        let snapshot = &part;
        let sketch = snapshot
            .sketches
            .get(self.sketch)
            .map_err(|cause| format!("coil sketch: {cause}"))?;
        let mut keys = sketch.read_footprint().keys().clone();
        keys.extend(self.source_reads().keys().iter().copied());
        Ok(FeatureReadFootprint::new(
            keys,
            sketch.read_footprint().has_unattributed_reads(),
        ))
    }
}

fn resolve_coil_len(
    value: Option<DatumLength>,
    name: &str,
    params: &ParameterCollection<u64>,
) -> Result<f64, String> {
    let len = value
        .ok_or_else(|| format!("coil {name}: expected a positive length"))?
        .resolve(params)
        .map_err(|cause| format!("coil {name}: {cause}"))?;
    if !len.is_finite() || len <= EPSILON {
        return Err(format!("coil {name} {len}: expected a positive length"));
    }
    Ok(len)
}

fn resolve_coil_revs(revolutions: Option<f64>) -> Result<f64, String> {
    let revs =
        revolutions.ok_or_else(|| "coil revolutions: expected a positive turn count".to_owned())?;
    if !revs.is_finite() || revs <= EPSILON {
        return Err(format!(
            "coil revolutions {revs}: expected a positive turn count"
        ));
    }
    Ok(revs)
}

fn resolve_coil_taper(
    taper_src: crate::feature::work_geometry::DatumAngle,
    spiral: bool,
    params: &ParameterCollection<u64>,
) -> Result<f64, String> {
    let taper = taper_src
        .resolve(params)
        .map_err(|cause| format!("coil taper: {cause}"))?;
    if !taper.is_finite() || taper.abs() >= std::f64::consts::FRAC_PI_2 - 1e-4 {
        return Err(format!(
            "coil taper {taper}: expected an angle within (-90 deg, 90 deg)"
        ));
    }
    if spiral && taper.abs() > EPSILON {
        return Err("coil: spiral method does not support taper".into());
    }
    Ok(if spiral { 0.0 } else { taper })
}

fn resolve_coil_end(
    end: Option<CoilEndTreatment>,
    label: &str,
    params: &ParameterCollection<u64>,
) -> Result<Option<(f64, f64)>, String> {
    let Some(end) = end else {
        return Ok(None);
    };
    let flat = resolve_end_angle(end.flat_angle, label, "flat", params)?;
    let trans = resolve_end_angle(end.transition_angle, label, "transition", params)?;
    if flat < 0.0 || trans < 0.0 {
        return Err(format!(
            "coil {label} end angles: expected non-negative finite angles"
        ));
    }
    Ok(Some((flat, trans)))
}

fn resolve_end_angle(
    angle: DatumAngle,
    label: &str,
    role: &str,
    params: &ParameterCollection<u64>,
) -> Result<f64, String> {
    let value = angle
        .resolve(params)
        .map_err(|c| format!("coil {label} {role} angle: {c}"))?;
    if !value.is_finite() {
        return Err(format!(
            "coil {label} end angles: expected non-negative finite angles"
        ));
    }
    Ok(value)
}

fn resolve_axis(
    axis: CoilAxisSource,
    sketch: &ResolvedDocumentSketch<'_>,
    datums: &WorkGeometryEvaluation,
) -> Result<([f64; 3], [f64; 3]), String> {
    match axis {
        CoilAxisSource::WorkAxis(reference) => {
            let line = reference
                .line(datums)
                .map_err(|c| format!("coil axis: {c}"))?;
            Ok((line.origin(), line.direction()))
        }
        CoilAxisSource::SketchLine(entity) => resolve_sketch_line_axis(sketch, entity),
    }
}

fn sketch_point_in_model(
    sketch: &ResolvedDocumentSketch<'_>,
    id: crate::sketch::SketchEntityId,
    role: &str,
) -> Result<[f64; 3], String> {
    let p = sketch
        .sketch
        .geometry()
        .point(id)
        .map_err(|c| format!("coil axis {role}: {c}"))?
        .position;
    sketch
        .plane
        .to_model(p)
        .map_err(|c| format!("coil axis {role}: {c}"))
}

fn resolve_sketch_line_axis(
    sketch: &ResolvedDocumentSketch<'_>,
    entity: crate::sketch::SketchEntityId,
) -> Result<([f64; 3], [f64; 3]), String> {
    let line = sketch
        .sketch
        .geometry()
        .line(entity)
        .map_err(|c| format!("coil axis line: {c}"))?;
    let start = sketch_point_in_model(sketch, line.endpoints[0], "start")?;
    let end = sketch_point_in_model(sketch, line.endpoints[1], "end")?;
    let delta = [end[0] - start[0], end[1] - start[1], end[2] - start[2]];
    let len = (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt();
    if !len.is_finite() || len <= EPSILON {
        return Err("coil axis line: expected a nonzero length line".into());
    }
    Ok((start, [delta[0] / len, delta[1] / len, delta[2] / len]))
}
