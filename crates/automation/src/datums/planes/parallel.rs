// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_model::feature::work_geometry::WorkPlaneThroughPoint;

pub(in crate::datums) fn create(
    request: &CreateWorkPlaneArgs,
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
) -> Result<PreparedGeometry, Error> {
    let refs = request.refs.as_deref().unwrap_or_default();
    let [base, point] = refs else {
        return Err(Error(format!(
            "plane-point references {refs:?}: expected exactly two references: base plane, through point"
        )));
    };
    let source = WorkPlaneThroughPoint {
        base: plane_reference(guid, snapshot, base)?,
        point: input::point_reference(guid, snapshot, point)?,
    };
    Ok(PreparedGeometry::Definition(
        WorkGeometryDefinition::ParallelThroughPoint(source),
    ))
}
pub(in crate::datums) fn revise(
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
    mut source: WorkPlaneThroughPoint,
    args: &RedefineWorkPlaneArgs,
) -> Result<WorkGeometryDefinition, Error> {
    reference_only::validate(args, "plane-point", 2)?;
    let repicks = args.repick.as_deref().unwrap_or_default();
    for edit in repicks {
        if edit.slot == 0 {
            source.base = plane_reference(guid, snapshot, &edit.ref_)?;
        } else {
            source.point = input::point_reference(guid, snapshot, &edit.ref_)?;
        }
    }
    Ok(WorkGeometryDefinition::ParallelThroughPoint(source))
}
pub(super) fn slots() -> Vec<WorkPlaneRefSlot> {
    reference_only::slots(&[("Base plane", "plane"), ("Through point", "point")])
}
