// SPDX-License-Identifier: GPL-2.0-only
use super::scalars::OwnedDatumScalar;
use super::*;
use oblikovati_model::feature::work_geometry::WorkPlaneDisplaySettings;
use oblikovati_model::feature::{work_geometry::DatumLength, work_plane::WorkPlaneReference};
mod display;
mod line_angle;
mod request;
pub(super) use request::placed_plane;

struct PlaneRevision {
    owner: FeatureId,
    index: i64,
    geometry: Option<PlaneGeometryRevision>,
    display: WorkPlaneDisplaySettings,
}
enum PlaneGeometryRevision {
    Offset(OffsetRevision),
    LineAngle(line_angle::LineAngleRevision),
    Definition(WorkGeometryDefinition),
}
struct OffsetRevision {
    base: WorkPlaneReference,
    distance: DatumLength,
    expression: Option<String>,
}

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: RedefineWorkPlaneArgs,
) -> Result<Vec<u8>, Error> {
    let (document, guid, snapshot) = datum_snapshot(files)?;
    let revision = request::prepare(guid, snapshot, args)?;
    if revision_unchanged(snapshot, &revision)? {
        return current_reply(guid, snapshot, revision.owner, revision.index);
    }
    files
        .commands(document)
        .map_err(api_error)?
        .run("Redefine WorkPlane", |snapshot, ids| {
            install(guid, snapshot, ids, revision)
        })
        .map_err(api_error)
}
fn revision_unchanged(
    snapshot: &DocumentSnapshot,
    revision: &PlaneRevision,
) -> Result<bool, Error> {
    let feature = snapshot
        .work_geometry
        .get(revision.owner)
        .map_err(api_error)?;
    let definition = feature.definition();
    let geometry_unchanged = match &revision.geometry {
        Some(geometry) => same_geometry(snapshot, revision.owner, definition.clone(), geometry)?,
        None => true,
    };
    Ok(geometry_unchanged
        && feature
            .plane_display_settings()
            .same_recipe(&revision.display))
}

fn install(
    guid: DocumentGuid,
    snapshot: &mut DocumentSnapshot,
    ids: &mut RecipeReservations<'_>,
    revision: PlaneRevision,
) -> Result<Vec<u8>, Error> {
    if let Some(geometry) = &revision.geometry {
        install_geometry(snapshot, ids, revision.owner, geometry)?;
    }
    snapshot
        .work_geometry
        .set_plane_display(revision.owner, revision.display)
        .map_err(api_error)?;
    current_reply(guid, snapshot, revision.owner, revision.index)
}
fn install_offset(
    snapshot: &mut DocumentSnapshot,
    ids: &mut RecipeReservations<'_>,
    owner: FeatureId,
    revision: &OffsetRevision,
) -> Result<(), Error> {
    let (distance, added) = revise_distance(snapshot, ids, owner, revision)?;
    let definition = WorkGeometryDefinition::Offset {
        base: revision.base.clone(),
        distance,
    };
    snapshot
        .work_geometry
        .replace(owner, definition.clone(), definition.reads())
        .map_err(api_error)?;
    if let Some(parameter) = added {
        assign_scalar_owner(snapshot, owner, OwnedDatumScalar::Offset, parameter)?;
    }
    Ok(())
}
fn assign_scalar_owner(
    snapshot: &mut DocumentSnapshot,
    owner: FeatureId,
    kind: OwnedDatumScalar,
    parameter: u64,
) -> Result<(), Error> {
    snapshot
        .work_geometry
        .assign_scalar_owner(owner, kind.role(), parameter)
        .map(|_| ())
        .map_err(api_error)
}

fn revise_distance(
    snapshot: &mut DocumentSnapshot,
    ids: &mut RecipeReservations<'_>,
    owner: FeatureId,
    revision: &OffsetRevision,
) -> Result<(DatumLength, Option<u64>), Error> {
    let Some(source) = &revision.expression else {
        return Ok((revision.distance, None));
    };
    let (parameter, added) = OwnedDatumScalar::Offset.revise(snapshot, ids, owner, source)?;
    Ok((
        DatumLength::Parameter(parameter),
        added.then_some(parameter),
    ))
}

fn current_reply(
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
    owner: FeatureId,
    index: i64,
) -> Result<Vec<u8>, Error> {
    let plane = planes::current_info(guid, snapshot, owner, index)?;
    encode(&RedefineWorkPlaneResult { plane })
}

fn install_geometry(
    snapshot: &mut DocumentSnapshot,
    ids: &mut RecipeReservations<'_>,
    owner: FeatureId,
    revision: &PlaneGeometryRevision,
) -> Result<(), Error> {
    match revision {
        PlaneGeometryRevision::LineAngle(angle) => line_angle::install(snapshot, ids, owner, angle),
        PlaneGeometryRevision::Offset(offset) => install_offset(snapshot, ids, owner, offset),
        PlaneGeometryRevision::Definition(definition) => snapshot
            .work_geometry
            .replace(owner, definition.clone(), definition.reads())
            .map(|_| ())
            .map_err(api_error),
    }
}

fn same_geometry(
    snapshot: &DocumentSnapshot,
    owner: FeatureId,
    definition: WorkGeometryDefinition,
    revision: &PlaneGeometryRevision,
) -> Result<bool, Error> {
    use OwnedDatumScalar as Scalar;
    use PlaneGeometryRevision::*;
    Ok(match revision {
        LineAngle(geometry) => {
            same_scalar(snapshot, owner, Scalar::Angle, &geometry.expression)?
                && definition.same_recipe(&WorkGeometryDefinition::AtAngleAboutAxis(
                    geometry.source.clone(),
                ))
        }
        Offset(geometry) => {
            same_scalar(snapshot, owner, Scalar::Offset, &geometry.expression)?
                && matches!(definition, WorkGeometryDefinition::Offset {base,..} if base == geometry.base)
        }
        Definition(next) => definition.same_recipe(next),
    })
}
fn same_scalar(
    snapshot: &DocumentSnapshot,
    owner: FeatureId,
    kind: OwnedDatumScalar,
    expression: &Option<String>,
) -> Result<bool, Error> {
    match expression {
        Some(expression) => kind.source_unchanged(snapshot, owner, expression),
        None => Ok(true),
    }
}
