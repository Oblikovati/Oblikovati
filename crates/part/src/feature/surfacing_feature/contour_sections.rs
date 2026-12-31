// SPDX-License-Identifier: GPL-2.0-only
//! Section curves of surfaces at parallel planes, as one feature (#4405).
use super::{
    CurveParents, SurfacingGeometryRef, SurfacingInputRefs, SurfacingOperation,
    eval_ext::eval_curves_body,
    faceted_mesh,
    inputs_resolve::{resolve_surface_body_ref_before, resolve_work_plane_ref},
    resolve_offset::surface_and_trim,
};
use crate::{
    feature::{FeatureId, non_parametric_base::BrepBodyModel},
    history::DocumentSnapshot,
    kernel::{
        body_queries::sheet_sections::sheet_section_curves,
        transient_brep::build_model_definition_shape,
    },
    surfacing::{NurbsCurve3D, mesh::TriangleMesh, primary_surfaces::NurbsSurfacePatch},
    tolerances::{PLANARITY_SEW_TOL, SINGULARITY_TOL},
    vec3,
};
use martensite_tkbrep::topods::Shape;
use serde::{Deserialize, Serialize};

/// More planes than this in one feature are a wrong step, not a request (contract 0.173.0).
const MOST_PLANES: usize = 10_000;
/// The part of one step by which the end of a range can miss the last plane.
const STEP_ROUNDING: f64 = 1.0e-9; // tol:unitless — a count of steps, not a length

type Vec3 = [f64; 3];

/// Parallel planes at equal distances along `normal`, in cm.
///
/// # Example
/// `SectionPlanes { origin: [0.0; 3], normal: [1.0, 0.0, 0.0], step: 1.0, count: 5, range: None }`
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SectionPlanes {
    pub origin: Vec3,
    pub normal: Vec3,
    pub step: f64,
    /// The number of planes from the origin. A range has its own number.
    pub count: usize,
    /// The places of the first and the last plane, which replace the count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<[f64; 2]>,
}

/// One curve of a section, and the plane and the surface that it comes from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SectionCurve {
    pub plane: usize,
    pub surface: usize,
    pub curve: NurbsCurve3D,
    /// What gives the key of the curve. A file from before #4405 has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parents: Option<CurveParents>,
}

impl SectionPlanes {
    /// The place of each plane along the normal, from the origin.
    pub(crate) fn offsets(&self) -> Result<Vec<f64>, String> {
        if !(self.step.is_finite() && self.step > 0.0) {
            return Err(format!(
                "stepSize {} cm: expected more than zero",
                self.step
            ));
        }
        let (start, count) = self.first_and_count()?;
        if !(1..=MOST_PLANES).contains(&count) {
            return Err(format!("planeCount {count}: expected 1 to {MOST_PLANES}"));
        }
        Ok((0..count)
            .map(|place| start + place as f64 * self.step)
            .collect())
    }

    fn first_and_count(&self) -> Result<(f64, usize), String> {
        match self.range {
            None => Ok((0.0, self.count)),
            Some([start, end]) if end > start => {
                let steps = ((end - start) / self.step + STEP_ROUNDING).floor();
                Ok((start, (steps as usize).saturating_add(1)))
            }
            Some(range) => Err(format!(
                "range {range:?} cm: expected an end after the start"
            )),
        }
    }

    /// The number of the first plane, counted in steps from the origin. It does not depend on the
    /// range, thus a plane keeps its number when the range gets another start.
    fn first_number(&self) -> i64 {
        let start = self.range.map_or(0.0, |[start, _]| start);
        (start / self.step + STEP_ROUNDING).floor() as i64
    }

    fn unit_normal(&self) -> Result<Vec3, String> {
        vec3::normalize(self.normal, SINGULARITY_TOL)
            .ok_or_else(|| format!("normal {:?}: expected a direction", self.normal))
    }

    /// Give the size `key` of the contract a new value, or `false` when the planes do not have it.
    pub(super) fn set_size(&mut self, key: &str, cm: f64) -> bool {
        match (key, self.range.as_mut()) {
            ("stepSize", _) => self.step = cm,
            ("rangeStart", Some(range)) => range[0] = cm,
            ("rangeEnd", Some(range)) => range[1] = cm,
            _ => return false,
        }
        true
    }

    /// Cut each surface with each plane. The curves are in the order of the planes.
    pub(crate) fn cut(&self, surfaces: &[SectionedSurface]) -> Result<Vec<SectionCurve>, String> {
        let normal = self.unit_normal()?;
        let mut found = Vec::new();
        let first = self.first_number();
        for (plane, offset) in self.offsets()?.into_iter().enumerate() {
            let at = std::array::from_fn(|axis| self.origin[axis] + offset * normal[axis]);
            for (surface, source) in surfaces.iter().enumerate() {
                let curves = source.section([at, normal])?.into_iter();
                let parents = CurveParents::on_source(&source.reference, first + plane as i64);
                found.extend(curves.map(|curve| SectionCurve {
                    plane,
                    surface,
                    curve,
                    parents: Some(parents.clone()),
                }));
            }
        }
        Ok(found)
    }
}

/// A surface of the part with its trims, or a mesh, ready for the sections.
pub(crate) struct SectionedSurface {
    source: SectionSource,
    reference: SurfacingGeometryRef,
}

enum SectionSource {
    Surface(NurbsSurfacePatch, Shape),
    Mesh(TriangleMesh),
}

impl SectionedSurface {
    fn read(
        snapshot: &DocumentSnapshot,
        source: &SurfacingGeometryRef,
        before: Option<FeatureId>,
    ) -> Result<Self, String> {
        let read = match faceted_mesh(snapshot, source, before) {
            Some(mesh) => SectionSource::Mesh(mesh),
            None => {
                let (patch, trimmed) = surface_and_trim(snapshot, source, before)?;
                let body = trimmed.map_or_else(|| patch.to_brep_body_model(), |sheet| *sheet);
                let (shape, ..) = build_model_definition_shape(&body)?;
                SectionSource::Surface(patch, shape)
            }
        };
        Ok(Self {
            source: read,
            reference: source.clone(),
        })
    }

    fn section(&self, plane: [Vec3; 2]) -> Result<Vec<NurbsCurve3D>, String> {
        match &self.source {
            SectionSource::Mesh(mesh) => mesh.section_curves(plane),
            SectionSource::Surface(patch, shape) if reaches(patch, plane) => {
                sheet_section_curves(shape, plane)
            }
            SectionSource::Surface(..) => Ok(Vec::new()),
        }
    }
}

/// A surface stays in the hull of its poles. Most planes of a long range are outside it, and the
/// kernel needs much more time to find that they have no section.
fn reaches(patch: &NurbsSurfacePatch, [origin, normal]: [Vec3; 2]) -> bool {
    let side = |pole: &Vec3| vec3::dot(vec3::sub(*pole, origin), normal);
    let sides = patch.cv_grid.iter().flatten().map(side);
    let (low, high) = sides.fold((f64::MAX, f64::MIN), |(low, high), at| {
        (low.min(at), high.max(at))
    });
    low <= PLANARITY_SEW_TOL && high >= -PLANARITY_SEW_TOL
}

/// Make the sections again from the current surfaces, plane, and sizes.
pub(super) fn refresh_sections(
    op: &mut SurfacingOperation,
    refs: &SurfacingInputRefs,
    snapshot: &DocumentSnapshot,
    before: Option<FeatureId>,
) -> Result<(), String> {
    let has_parents = op.curve_parents().is_some();
    let SurfacingOperation::ContourSections { planes, curves } = op else {
        return Ok(());
    };
    let surfaces = sectioned_surfaces(planes, refs, snapshot, before)?;
    *curves = planes.cut(&surfaces)?;
    if !has_parents {
        op.drop_curve_parents();
    }
    Ok(())
}

/// Read the surfaces, and move the planes to the plane that they follow.
pub(crate) fn sectioned_surfaces(
    planes: &mut SectionPlanes,
    refs: &SurfacingInputRefs,
    snapshot: &DocumentSnapshot,
    before: Option<FeatureId>,
) -> Result<Vec<SectionedSurface>, String> {
    if let Some(plane) = refs.face_refs.first() {
        (planes.origin, planes.normal) = section_plane(snapshot, plane, before)?;
    }
    let read = |source| SectionedSurface::read(snapshot, source, before);
    refs.body_refs.iter().map(read).collect()
}

/// The origin and the normal of a work plane or of a flat face.
pub(crate) fn section_plane(
    snapshot: &DocumentSnapshot,
    plane: &SurfacingGeometryRef,
    before: Option<FeatureId>,
) -> Result<(Vec3, Vec3), String> {
    if matches!(plane, SurfacingGeometryRef::WorkPlane { .. }) {
        return resolve_work_plane_ref(snapshot, plane);
    }
    let (patch, _) = resolve_surface_body_ref_before(snapshot, plane, before)?;
    flat_frame(&patch).ok_or_else(|| "planeRef: expected a work plane or a flat face".into())
}

fn flat_frame(patch: &NurbsSurfacePatch) -> Option<(Vec3, Vec3)> {
    let ((u0, u1), (v0, v1)) = (patch.u_domain(), patch.v_domain());
    let origin = patch.eval(u0, v0);
    let [along, across] = [patch.eval(u1, v0), patch.eval(u0, v1)].map(|at| vec3::sub(at, origin));
    let normal = vec3::normalize(vec3::cross(along, across), SINGULARITY_TOL)?;
    let height = |pole: &Vec3| vec3::dot(vec3::sub(*pole, origin), normal).abs();
    let mut poles = patch.cv_grid.iter().flatten();
    poles
        .all(|pole| height(pole) <= PLANARITY_SEW_TOL)
        .then_some((origin, normal))
}

/// One body with one wire for each curve.
pub(super) fn eval_sections_body(curves: &[SectionCurve]) -> Result<BrepBodyModel, String> {
    if curves.is_empty() {
        return Err("no plane cuts a surface: expected one section or more".into());
    }
    eval_curves_body(curves.iter().map(|section| &section.curve))
}

#[cfg(test)]
#[path = "contour_sections_tests.rs"]
mod tests;
