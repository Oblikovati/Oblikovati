// SPDX-License-Identifier: GPL-2.0-only
//! Apply a signed extrusion taper with exact history from the native draft builder.
use super::*;
use martensite_tkbrep::{topods, topods::Shape};
use martensite_tkernel::standard::Failure;
use martensite_tkmath::gp::{Direction3, Plane3, Point3, Vector3};
use martensite_tkoffset::brep_offset_api::BRepOffsetAPIDraftAngle;

#[derive(Clone, Copy)]
pub(crate) struct PrismTaper {
    plane: SketchPlane,
    vector: Vector3,
    radians: f64,
}

pub(super) struct TaperedPrism {
    pub(super) shape: Shape,
    pub(super) faces: Vec<(PrismFaceRole, Shape)>,
    pub(super) subentities: Vec<Shape>,
}

impl PrismTaper {
    pub(crate) fn new(plane: SketchPlane, vector: Vector3, radians: f64) -> Option<Self> {
        (radians != 0.).then_some(Self {
            plane,
            vector,
            radians,
        })
    }

    pub(super) fn apply(
        self,
        shape: &Shape,
        faces: &[(PrismFaceRole, Shape)],
        subentities: &[Shape],
        subentity_history: Option<&mut PrismSubentityHistory>,
    ) -> Result<TaperedPrism, EvaluationFailure> {
        let apex = super::taper_apex::try_build_apex_clamped(
            self.plane,
            self.vector,
            self.radians,
            faces,
            subentity_history,
        )?;
        if let Some(clamped) = apex {
            return Ok(clamped);
        }
        self.apply_draft(shape, faces, subentities)
    }

    fn apply_draft(
        self,
        shape: &Shape,
        faces: &[(PrismFaceRole, Shape)],
        subentities: &[Shape],
    ) -> Result<TaperedPrism, EvaluationFailure> {
        let ctx = format!(
            "distance {:.4} mm, taper {:.4} deg",
            self.vector.magnitude() * 10.0,
            self.radians.to_degrees()
        );
        let (dir, neutral) = self.neutral_plane()?;
        let mut draft = self.build_draft(shape, faces, dir, &neutral, &ctx)?;
        let out = extract_verified_taper_shape(&mut draft, &ctx)?;
        map_taper_history(&mut draft, out, faces, subentities)
    }

    fn neutral_plane(self) -> Result<(Direction3, Plane3), EvaluationFailure> {
        let [x, y, z] = self.plane.recipe().origin;
        let dir = Direction3::new(self.vector.x(), self.vector.y(), self.vector.z())
            .map_err(|c| native(Phase::Placement, Entity::Body, "taper direction", c))?;
        let neutral = Plane3::new(Point3::new(x, y, z), dir)
            .map_err(|c| native(Phase::Placement, Entity::Body, "taper neutral plane", c))?;
        Ok((dir, neutral))
    }

    fn build_draft(
        self,
        shape: &Shape,
        faces: &[(PrismFaceRole, Shape)],
        dir: Direction3,
        neutral: &Plane3,
        ctx: &str,
    ) -> Result<BRepOffsetAPIDraftAngle, EvaluationFailure> {
        let mut draft = BRepOffsetAPIDraftAngle::with_shape(shape)
            .map_err(|c| native(Phase::Prism, Entity::Body, "initialize taper", c))?;
        add_all_taper_sides(&mut draft, faces, (dir, -self.radians), neutral, ctx)?;
        finish_draft_build(&mut draft, ctx)?;
        Ok(draft)
    }
}

fn add_all_taper_sides(
    draft: &mut BRepOffsetAPIDraftAngle,
    faces: &[(PrismFaceRole, Shape)],
    dir_angle: (Direction3, f64),
    neutral: &Plane3,
    ctx: &str,
) -> Result<(), EvaluationFailure> {
    for (role, side) in faces {
        if matches!(role, PrismFaceRole::ProfileEdge(_)) {
            add_taper_side(draft, (*role, side), dir_angle, neutral, ctx)?;
        }
    }
    Ok(())
}

fn finish_draft_build(
    draft: &mut BRepOffsetAPIDraftAngle,
    ctx: &str,
) -> Result<(), EvaluationFailure> {
    let msg = format!("Extrude Taper A cannot be built for {ctx}");
    draft
        .build(&Default::default())
        .map_err(|c| native(Phase::Prism, Entity::Body, &msg, c))?;
    if !draft.is_done() {
        return Err(draft_decline(draft, Entity::Body, ctx));
    }
    Ok(())
}

fn add_taper_side(
    draft: &mut BRepOffsetAPIDraftAngle,
    (role, side): (PrismFaceRole, &Shape),
    (direction, angle): (Direction3, f64),
    neutral: &Plane3,
    ctx: &str,
) -> Result<(), EvaluationFailure> {
    let ent = Entity::Face(role);
    let face =
        topods::face(side).map_err(|c| native(Phase::Prism, ent.clone(), "taper side face", c))?;
    let add_msg = format!("add taper face ({ctx})");
    draft
        .add(&face, direction, angle, neutral, true)
        .map_err(|c| native(Phase::Prism, ent.clone(), &add_msg, c))?;
    let done = draft
        .add_done()
        .map_err(|c| native(Phase::Prism, ent.clone(), "check taper face", c))?;
    done.then_some(())
        .ok_or_else(|| draft_decline(draft, ent, ctx))
}

fn extract_verified_taper_shape(
    draft: &mut BRepOffsetAPIDraftAngle,
    ctx: &str,
) -> Result<Shape, EvaluationFailure> {
    let shape = draft
        .shape()
        .cloned()
        .map_err(|c| native(Phase::Prism, Entity::Body, "tapered prism", c))?;
    let label = format!("tapered extrusion ({ctx})");
    crate::kernel::checked_shape::require_geometry(&shape, &label)?;
    let props = crate::kernel::checked_shape::analytic_properties(&shape, &label)?;
    if !props.volume.is_finite() || props.volume <= 0.0 {
        let msg = format!(
            "Extrude Taper A collapsed the profile for {ctx} (volume {:.6} cm^3).",
            props.volume
        );
        return Err(Phase::Prism.refused(Kind::InvalidGeometry, Entity::Body, msg));
    }
    Ok(shape)
}

fn map_taper_history(
    draft: &mut BRepOffsetAPIDraftAngle,
    shape: Shape,
    faces: &[(PrismFaceRole, Shape)],
    subentities: &[Shape],
) -> Result<TaperedPrism, EvaluationFailure> {
    let faces = faces
        .iter()
        .map(|(role, src)| Ok((*role, map_taper_shape(draft, src, Entity::Face(*role))?)))
        .collect::<Result<_, EvaluationFailure>>()?;
    let subentities = subentities
        .iter()
        .map(|src| map_taper_shape(draft, src, Entity::Body))
        .collect::<Result<_, _>>()?;
    Ok(TaperedPrism {
        shape,
        faces,
        subentities,
    })
}

fn map_taper_shape(
    draft: &mut BRepOffsetAPIDraftAngle,
    src: &Shape,
    entity: Entity,
) -> Result<Shape, EvaluationFailure> {
    draft
        .modified_shape(src)
        .map_err(|c| native(Phase::History, entity, "taper topology history", c))
}

fn draft_decline(
    draft: &BRepOffsetAPIDraftAngle,
    entity: Entity,
    context: &str,
) -> EvaluationFailure {
    match draft.status() {
        Ok(status) => Phase::Prism.refused(
            Kind::InvalidGeometry,
            entity,
            format!("Extrude Taper A failed for {context} with native draft status {status:?}."),
        ),
        Err(cause) => native(
            Phase::Prism,
            entity,
            &format!("taper status ({context})"),
            cause,
        ),
    }
}

fn native(phase: Phase, entity: Entity, message: &str, cause: Failure) -> EvaluationFailure {
    phase.native(entity, message.to_owned(), cause)
}
