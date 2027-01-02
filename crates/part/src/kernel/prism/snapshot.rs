// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkbrep::topods::Shape;
use martensite_tkmath::gp::{Direction3, Line3, Point3};
use martensite_tktopalgo::int_curves_face::IntCurvesFaceShapeIntersector;
use std::{marker::PhantomData, rc::Rc};
/// How near a face's boundary a line of sight still lands on the face.
pub(super) const PICK_TOLERANCE: f64 = 1e-7; // tol:pick
pub(super) fn sight_line([x, y, z]: [f64; 3], [dx, dy, dz]: [f64; 3]) -> Result<Line3, String> {
    let direction = Direction3::new(dx, dy, dz).map_err(|cause| {
        format!(
            "line direction {:?}: expected a nonzero vector: {cause}",
            [dx, dy, dz]
        )
    })?;
    Ok(Line3::new(Point3::new(x, y, z), direction))
}
/// Retained diagnostic prism with immutable native geometry and copied construction roles.
/// ```compile_fail
/// fn require_send<T: Send>() {}
/// require_send::<crate::kernel::PrismProbeSnapshot>();
/// ```ignore
#[derive(Clone)]
pub struct PrismProbeSnapshot {
    pub(super) shape: Shape,
    pub(super) faces: Vec<(PrismFaceRole, Shape)>,
    report: PrismProbeReport,
    cached_body_properties:
        std::sync::Arc<std::sync::OnceLock<crate::kernel::AnalyticBodyProperties>>,
    owner: PhantomData<Rc<()>>,
}
/// Construct and retain the same checked prism path; example: `retain_planar_prism(&definition)?`.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "an entry point of the kernel tests against the OCCT oracle"
    )
)]
pub fn retain_planar_prism(
    definition: &PrismProbeDefinition,
) -> Result<PrismProbeSnapshot, String> {
    retain_prism_on_plane(definition, SketchPlane::xy())
}
/// Retain a prism on a validated model plane; displacement components follow its X, Y and normal axes.
/// Example: `retain_prism_on_plane(&definition, SketchPlane::xz())?`.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "an entry point of the kernel tests against the OCCT oracle"
    )
)]
pub fn retain_prism_on_plane(
    definition: &PrismProbeDefinition,
    plane: SketchPlane,
) -> Result<PrismProbeSnapshot, String> {
    build_prism(definition, plane, 0.).map_err(|cause| cause.to_string())
}
pub(super) fn copied_prism(
    shape: &Shape,
    lineage: &[(PrismFaceRole, Shape)],
) -> Result<(Shape, Vec<(PrismFaceRole, Shape)>), EvaluationFailure> {
    let (shape, faces, _, _) = copied_prism_entities(shape, lineage, &[])?;
    Ok((shape, faces))
}
type PrismCopy = (
    Shape,
    Vec<(PrismFaceRole, Shape)>,
    Vec<Shape>,
    PrismProbeReport,
);
fn copied_prism_entities(
    shape: &Shape,
    lineage: &[(PrismFaceRole, Shape)],
    subentities: &[Shape],
) -> Result<PrismCopy, EvaluationFailure> {
    let (mut copier, copied) = copy_prism_root(shape)?;
    let faces = lineage
        .iter()
        .map(|(role, source)| Ok((*role, copied_role(&mut copier, *role, source)?)))
        .collect::<Result<Vec<_>, EvaluationFailure>>()?;
    let subentities = subentities
        .iter()
        .enumerate()
        .map(|(index, source)| copied_subentity(&mut copier, index, source))
        .collect::<Result<Vec<_>, _>>()?;
    crate::kernel::checked_shape::require_geometry(&copied, "copied prism")?;
    let report = report::checked_report(&copied, &faces)?;
    Ok((copied, faces, subentities, report))
}

fn copy_prism_root(
    shape: &Shape,
) -> Result<
    (
        martensite_tktopalgo::brep_builder_api::BRepBuilderAPICopy,
        Shape,
    ),
    EvaluationFailure,
> {
    let mut copier = crate::kernel::checked_shape::copy_shape(shape, "prism copy")?;
    let copied = copier
        .shape()
        .map_err(|error| Phase::Copy.native(Entity::Body, String::new(), error))?
        .clone();
    Ok((copier, copied))
}

fn copied_subentity(
    copier: &mut martensite_tktopalgo::brep_builder_api::BRepBuilderAPICopy,
    index: usize,
    source: &Shape,
) -> Result<Shape, EvaluationFailure> {
    copy_unique_mapped(
        copier,
        source,
        Entity::Body,
        format!("prism subentity {index} copy history"),
        |n| format!("prism subentity {index} copied {n} shapes: expected exactly one"),
    )
}

fn copied_role(
    copier: &mut martensite_tktopalgo::brep_builder_api::BRepBuilderAPICopy,
    role: PrismFaceRole,
    source: &Shape,
) -> Result<Shape, EvaluationFailure> {
    copy_unique_mapped(
        copier,
        source,
        Entity::Face(role),
        format!("prism {role:?}: expected copy history"),
        |n| format!("prism {role:?} copied {n} shapes: expected one preserved role"),
    )
}

fn copy_unique_mapped(
    copier: &mut martensite_tktopalgo::brep_builder_api::BRepBuilderAPICopy,
    source: &Shape,
    entity: Entity,
    history_msg: String,
    count_msg: impl FnOnce(usize) -> String,
) -> Result<Shape, EvaluationFailure> {
    let mapped = copier
        .modified(source)
        .map_err(|cause| Phase::Copy.native(entity.clone(), history_msg, cause))?;
    if mapped.len() != 1 {
        return Err(Phase::Copy.refused(Kind::IncompleteHistory, entity, count_msg(mapped.len())));
    }
    Ok(mapped.first().expect("one copy").clone())
}
pub(super) fn capture_prism(
    shape: &Shape,
    lineage: &[(PrismFaceRole, Shape)],
) -> Result<PrismProbeSnapshot, EvaluationFailure> {
    let (shape, faces, _, report) = copied_prism_entities(shape, lineage, &[])?;
    Ok(PrismProbeSnapshot {
        shape,
        faces,
        report,
        cached_body_properties: std::sync::Arc::new(std::sync::OnceLock::new()),
        owner: PhantomData,
    })
}
pub(super) fn capture_prism_with_subentities(
    shape: &Shape,
    lineage: &[(PrismFaceRole, Shape)],
    subentities: &[Shape],
) -> Result<(PrismProbeSnapshot, Vec<Shape>), EvaluationFailure> {
    let (shape, faces, copied, report) = copied_prism_entities(shape, lineage, subentities)?;
    verify_subentities(&shape, &copied)?;
    Ok((
        PrismProbeSnapshot {
            shape,
            faces,
            report,
            cached_body_properties: std::sync::Arc::new(std::sync::OnceLock::new()),
            owner: PhantomData,
        },
        copied,
    ))
}
/// Retain a freshly constructed, already-validated prism without deep-copying its BRep.
pub(super) fn capture_certified_prism_with_subentities(
    shape: Shape,
    faces: Vec<(PrismFaceRole, Shape)>,
    subentities: Vec<Shape>,
) -> Result<(PrismProbeSnapshot, Vec<Shape>), EvaluationFailure> {
    verify_subentities(&shape, &subentities)?;
    let report = report::checked_report(&shape, &faces)?;
    Ok((
        PrismProbeSnapshot {
            shape,
            faces,
            report,
            cached_body_properties: std::sync::Arc::new(std::sync::OnceLock::new()),
            owner: PhantomData,
        },
        subentities,
    ))
}
fn verify_subentities(shape: &Shape, subentities: &[Shape]) -> Result<(), EvaluationFailure> {
    use martensite_tkg3d::top_abs::ShapeEnum;
    let typed = subentities
        .iter()
        .map(subentity_kind)
        .collect::<Result<Vec<_>, _>>()?;
    verify_subentity_kind(shape, &typed, ShapeEnum::Edge)?;
    verify_subentity_kind(shape, &typed, ShapeEnum::Vertex)
}

fn subentity_kind(
    entity: &Shape,
) -> Result<(&Shape, martensite_tkg3d::top_abs::ShapeEnum), EvaluationFailure> {
    use martensite_tkg3d::top_abs::ShapeEnum;
    let kind = entity
        .shape_type()
        .map_err(|c| Phase::Copy.native(Entity::Body, "copied prism subentity kind".into(), c))?;
    if !matches!(kind, ShapeEnum::Edge | ShapeEnum::Vertex) {
        let msg = format!("copied prism subentity {kind:?}: expected edge or vertex");
        return Err(Phase::Copy.refused(Kind::IncompleteHistory, Entity::Body, msg));
    }
    Ok((entity, kind))
}

fn verify_subentity_kind(
    shape: &Shape,
    typed: &[(&Shape, martensite_tkg3d::top_abs::ShapeEnum)],
    kind: martensite_tkg3d::top_abs::ShapeEnum,
) -> Result<(), EvaluationFailure> {
    let census = map_subentity_census(shape, kind)?;
    let matching: Vec<_> = typed
        .iter()
        .filter_map(|&(e, k)| (k == kind).then_some(e))
        .collect();
    if matching.len() != census.extent() {
        return Err(subentity_count_mismatch(
            kind,
            matching.len(),
            census.extent(),
        ));
    }
    verify_unique_census_matches(&census, &matching, kind)
}

fn map_subentity_census(
    shape: &Shape,
    kind: martensite_tkg3d::top_abs::ShapeEnum,
) -> Result<martensite_tkbrep::toptools::IndexedMapOfShape, EvaluationFailure> {
    let mut census = martensite_tkbrep::toptools::IndexedMapOfShape::default();
    martensite_tkbrep::topexp::map_shapes_of_type(shape, kind, &mut census)
        .map_err(|c| Phase::Copy.native(Entity::Body, "copied prism topology".into(), c))?;
    Ok(census)
}

fn subentity_count_mismatch(
    kind: martensite_tkg3d::top_abs::ShapeEnum,
    names: usize,
    topology: usize,
) -> EvaluationFailure {
    let msg = format!(
        "copied prism {kind:?} names={names}, topology={topology}: expected complete coverage"
    );
    Phase::Copy.refused(Kind::IncompleteHistory, Entity::Body, msg)
}

fn verify_unique_census_matches(
    census: &martensite_tkbrep::toptools::IndexedMapOfShape,
    matching: &[&Shape],
    kind: martensite_tkg3d::top_abs::ShapeEnum,
) -> Result<(), EvaluationFailure> {
    for index in 1..=census.extent() {
        let entity = census.find_key(index).map_err(|c| {
            Phase::Copy.native(Entity::Body, "copied prism topology member".into(), c)
        })?;
        if matching.iter().filter(|c| c.is_same(entity)).count() != 1 {
            let msg = format!("copied prism {kind:?} {index}: expected exactly one mapped source");
            return Err(Phase::Copy.refused(Kind::IncompleteHistory, Entity::Body, msg));
        }
    }
    Ok(())
}
impl PrismProbeSnapshot {
    /// Read only the checked analytic report; example: `snapshot.report().properties.volume`.
    pub fn report(&self) -> &PrismProbeReport {
        &self.report
    }
    /// Copy geometry and role lineage together; example: `snapshot.detached()?`.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "an entry point of the kernel tests against the OCCT oracle"
        )
    )]
    pub fn detached(&self) -> Result<Self, String> {
        capture_prism(&self.shape, &self.faces).map_err(|cause| cause.to_string())
    }
    /// Derive presentation from a detached B-rep copy; example: `snapshot.presentation(options)?`.
    /// The nearest face a forward ray meets, and its distance: exact, from the kernel's
    /// faces, never from a display mesh. Example: `body.face_on_line([point, direction])?`.
    pub fn face_on_line(
        &self,
        [point, direction]: [[f64; 3]; 2],
    ) -> Result<Option<(PrismFaceRole, f64)>, String> {
        let line = sight_line(point, direction)?;
        let mut nearest: Option<(PrismFaceRole, f64)> = None;
        for (role, face) in &self.faces {
            let reach = nearest_face_distance(face, &line)
                .map_err(|cause| format!("face on line {point:?} {direction:?}: {cause}"))?;
            if let Some(reach) = reach
                && nearest.is_none_or(|(_, best)| reach < best)
            {
                nearest = Some((*role, reach));
            }
        }
        Ok(nearest)
    }
    /// Derive a display mesh presentation for this prism snapshot using `options`.
    pub fn presentation(&self, options: PrismMeshOptions) -> Result<PrismPresentation, String> {
        mesh::derive_presentation(self, options)
    }
}

pub(crate) fn nearest_face_distance(
    face: &Shape,
    line: &Line3,
) -> Result<Option<f64>, martensite_tkernel::standard::Failure> {
    if !ray_intersects_face_bounds(face, line)? {
        return Ok(None);
    }
    let mut intersector = IntCurvesFaceShapeIntersector::new();
    intersector.load(face, PICK_TOLERANCE)?;
    intersector.perform_nearest(line, 0., f64::MAX / 2.)?;
    if intersector.nb_pnt() == 0 {
        return Ok(None);
    }
    intersector.w_parameter(1).map(Some)
}

fn ray_intersects_face_bounds(
    face: &Shape,
    line: &Line3,
) -> Result<bool, martensite_tkernel::standard::Failure> {
    let Some((min, max)) = padded_face_aabb(face)? else {
        return Ok(false);
    };
    let (l, d) = (line.location(), line.direction());
    Ok(ray_hits_aabb(
        [l.x(), l.y(), l.z()],
        [d.x(), d.y(), d.z()],
        min,
        max,
    ))
}

type FaceAabb = ([f64; 3], [f64; 3]);

fn padded_face_aabb(
    face: &Shape,
) -> Result<Option<FaceAabb>, martensite_tkernel::standard::Failure> {
    use martensite_tkmath::bnd::BoundingBox3;
    use martensite_tktopalgo::brep_bnd_lib::BRepBndLib;
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add_close(face, &mut bounds)?;
    if bounds.is_void() {
        return Ok(None);
    }
    let (lim, pad) = (bounds.limits(), (PICK_TOLERANCE * 100.0).max(1e-4));
    let min = [lim.x_min - pad, lim.y_min - pad, lim.z_min - pad];
    let max = [lim.x_max + pad, lim.y_max + pad, lim.z_max + pad];
    Ok(Some((min, max)))
}

fn ray_hits_aabb(origin: [f64; 3], d: [f64; 3], min: [f64; 3], max: [f64; 3]) -> bool {
    let (mut enter, mut exit) = (0.0_f64, f64::MAX / 2.0);
    for i in 0..3 {
        if d[i].abs() <= crate::tolerances::MACHINE_GUARD_TOL {
            if origin[i] < min[i] || origin[i] > max[i] {
                return false;
            }
            continue;
        }
        let (t0, t1) = ((min[i] - origin[i]) / d[i], (max[i] - origin[i]) / d[i]);
        enter = enter.max(t0.min(t1));
        exit = exit.min(t0.max(t1));
        if enter > exit {
            return false;
        }
    }
    true
}
impl PrismProbeSnapshot {
    /// Integrate this retained diagnostic solid; example: `snapshot.physical_properties()?` uses no display mesh.
    pub fn physical_properties(&self) -> Result<crate::kernel::AnalyticBodyProperties, String> {
        if let Some(cached) = self.cached_body_properties.get() {
            return Ok(cached.clone());
        }
        let properties = crate::kernel::analytic_body::integrate_body(&self.shape)?;
        let _ = self.cached_body_properties.set(properties.clone());
        Ok(properties)
    }
}

// Face history preserves identity, but its orientation is not necessarily body-relative.
pub(super) struct BodyFaceIndex(martensite_tkbrep::toptools::IndexedMapOfShape);

impl BodyFaceIndex {
    pub(super) fn new(body: &Shape) -> Result<Self, String> {
        use martensite_tkbrep::topexp::Explorer;
        use martensite_tkg3d::top_abs::ShapeEnum;
        let mut faces = Explorer::new(body, ShapeEnum::Face, ShapeEnum::Shape)
            .map_err(|cause| cause.to_string())?;
        let mut index = martensite_tkbrep::toptools::IndexedMapOfShape::default();
        while faces.more() {
            let face = faces.current();
            if index.contains(face) {
                return Err(format!(
                    "body face {} orientation {:?}: expected one occurrence",
                    index.find_index(face),
                    face.orientation()
                ));
            }
            index.add(face.clone());
            faces.next().map_err(|cause| cause.to_string())?;
        }
        Ok(Self(index))
    }

    pub(super) fn count(&self) -> usize {
        self.0.extent()
    }
    pub(super) fn index(&self, lineage: &Shape) -> usize {
        self.0.find_index(lineage)
    }

    pub(super) fn resolve(&self, lineage: &Shape) -> Result<Shape, String> {
        let index = self.0.find_index(lineage);
        if index == 0 {
            return Err(format!(
                "named face orientation {:?}: expected one match among {} body faces",
                lineage.orientation(),
                self.0.extent()
            ));
        }
        self.0
            .find_key(index)
            .cloned()
            .map_err(|cause| cause.to_string())
    }
}

pub(super) fn unique_body_face(body: &Shape, lineage: &Shape) -> Result<Shape, String> {
    BodyFaceIndex::new(body)?.resolve(lineage)
}
