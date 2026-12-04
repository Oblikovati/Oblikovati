// SPDX-License-Identifier: GPL-2.0-only
use crate::{decode, encode, part_owner::active_part};
use oblikovati_api::{Error, types::*, wire::*};
use oblikovati_model::{
    feature::{
        AuthoredFeature, FeatureEvaluationStatus, FeatureId,
        work_geometry::{WorkGeometryDefinition, WorkGeometryError, WorkGeometryEvaluation},
    },
    history::{DocumentSnapshot, RecipeReservations},
    identity::DocumentGuid,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
pub(crate) mod face_offset;
mod flip;
mod health;
mod input;
mod origins;
mod planes;
mod redefine;
mod reference;
mod rows;
mod scalars;
mod sketch_inputs;
mod visibility;
pub(crate) use input::axis_reference;
pub(crate) use planes::resolve_work_plane_reference;
pub use planes::{requires_part_replay, work_plane_reference};
pub(crate) use sketch_inputs::sketch_plane_at_index;

/// Methods use the existing API contract and the one file-owned datum program.
pub const DATUM_COMMAND_METHODS: [&str; 6] = [
    METHOD_WORK_POINTS_CREATE,
    METHOD_WORK_AXES_CREATE,
    METHOD_WORK_PLANES_CREATE,
    METHOD_WORK_PLANES_REDEFINE,
    METHOD_WORK_PLANES_FLIP_NORMAL,
    METHOD_WORK_FEATURES_SET_VISIBLE,
];
pub const DATUM_QUERY_METHODS: [&str; 3] = [
    METHOD_WORK_POINTS_LIST,
    METHOD_WORK_AXES_LIST,
    METHOD_WORK_PLANES_LIST,
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DatumCollection {
    Axes,
    Points,
    Planes,
}
#[derive(Clone, Debug)]
pub(super) struct PreparedDatum {
    definition: PreparedGeometry,
    construction: bool,
    visible: bool,
    collection: DatumCollection,
}
#[derive(Clone, Debug)]
pub(super) enum PreparedGeometry {
    LineAngle {
        line: oblikovati_model::feature::work_axis::WorkAxisReference,
        base: oblikovati_model::feature::work_plane::WorkPlaneReference,
        expression: String,
    },
    ExtendedAngle {
        base: oblikovati_model::feature::work_plane::WorkPlaneReference,
        edge: oblikovati_model::feature::work_plane::WorkPlaneEdgeReference,
        expression: String,
    },
    Definition(WorkGeometryDefinition),
    Offset {
        base: oblikovati_model::feature::work_plane::WorkPlaneReference,
        expression: String,
    },
}
pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    if method == METHOD_WORK_PLANES_REDEFINE {
        return redefine::apply(files, decode(method, request)?);
    }
    if method == METHOD_WORK_PLANES_FLIP_NORMAL {
        return flip::apply(files, decode(method, request)?);
    }
    if method == METHOD_WORK_FEATURES_SET_VISIBLE {
        return visibility::apply(files, decode(method, request)?);
    }
    create(files, method, request)
}
fn create<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let (document, guid, snapshot) = datum_snapshot(files)?;
    let prepared = input::definition(method, request, guid, snapshot)?;
    files
        .commands(document)
        .map_err(api_error)?
        .run(prepared.collection.label(), |snapshot, ids| {
            insert(guid, snapshot, ids, prepared)
        })
        .map_err(api_error)
}
fn insert(
    guid: DocumentGuid,
    snapshot: &mut DocumentSnapshot,
    ids: &mut RecipeReservations<'_>,
    prepared: PreparedDatum,
) -> Result<Vec<u8>, Error> {
    let collection = prepared.collection;
    let id = insert_feature(snapshot, ids, prepared)?;
    rows::creation_reply(guid, snapshot, id, collection)
}
fn insert_feature(
    snapshot: &mut DocumentSnapshot,
    ids: &mut RecipeReservations<'_>,
    prepared: PreparedDatum,
) -> Result<FeatureId, Error> {
    let id = ids.allocate_feature().map_err(api_error)?;
    let feature =
        scalars::authored_feature(snapshot, ids, id, prepared.collection, prepared.definition)?;
    snapshot.work_geometry.append(feature).map_err(api_error)?;
    assign_metadata(snapshot, id, prepared.construction, prepared.visible)?;
    Ok(id)
}
pub(super) fn query<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let (_, guid, snapshot) = datum_snapshot(files)?;
    if planes::requires_part_replay(snapshot) {
        return Err(Error(
            "face-dependent datum query: expected an injected part replay owner".into(),
        ));
    }
    match method {
        METHOD_WORK_AXES_LIST => rows::axes(guid, snapshot, query_args(method, request)?),
        METHOD_WORK_POINTS_LIST => rows::points(guid, snapshot, query_args(method, request)?),
        METHOD_WORK_PLANES_LIST => planes::list(guid, snapshot, query_args(method, request)?),
        _ => Err(Error(format!(
            "datum query {method:?}: expected {DATUM_QUERY_METHODS:?}"
        ))),
    }
}
pub(crate) fn query_evaluated<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
    evaluation: &WorkGeometryEvaluation,
) -> Result<Vec<u8>, Error> {
    let (_, guid, snapshot) = datum_snapshot(files)?;
    match method {
        METHOD_WORK_PLANES_LIST => {
            planes::list_evaluated(guid, snapshot, query_args(method, request)?, evaluation)
        }
        METHOD_WORK_AXES_LIST => {
            rows::axes_evaluated(guid, snapshot, query_args(method, request)?, evaluation)
        }
        METHOD_WORK_POINTS_LIST => {
            rows::points_evaluated(guid, snapshot, query_args(method, request)?, evaluation)
        }
        _ => Err(Error(format!(
            "datum query {method:?}: expected {DATUM_QUERY_METHODS:?}"
        ))),
    }
}
impl DatumCollection {
    fn contains(self, definition: &WorkGeometryDefinition) -> bool {
        let kind = match definition {
            WorkGeometryDefinition::SketchPrism(_)
            | WorkGeometryDefinition::SketchSweep(_)
            | WorkGeometryDefinition::SketchLoft(_)
            | WorkGeometryDefinition::SketchRevolve(_)
            | WorkGeometryDefinition::SketchCoil(_)
            | WorkGeometryDefinition::SketchEmboss(_)
            | WorkGeometryDefinition::SketchRib(_)
            | WorkGeometryDefinition::SketchDecal(_)
            | WorkGeometryDefinition::DerivedPart(_)
            | WorkGeometryDefinition::ImportedModel(_)
            | WorkGeometryDefinition::Unwrap(_)
            | WorkGeometryDefinition::DeleteBody(_)
            | WorkGeometryDefinition::Fillet(_)
            | WorkGeometryDefinition::Chamfer(_)
            | WorkGeometryDefinition::Hole(_)
            | WorkGeometryDefinition::Slot(_)
            | WorkGeometryDefinition::Combine(_)
            | WorkGeometryDefinition::CopyObject(_)
            | WorkGeometryDefinition::DirectEdit(_)
            | WorkGeometryDefinition::Draft(_)
            | WorkGeometryDefinition::Thread(_)
            | WorkGeometryDefinition::DeleteFace(_)
            | WorkGeometryDefinition::ReplaceFace(_)
            | WorkGeometryDefinition::ThickenOffset(_)
            | WorkGeometryDefinition::Stitch(_)
            | WorkGeometryDefinition::Sculpt(_)
            | WorkGeometryDefinition::Split(_)
            | WorkGeometryDefinition::SurfaceTrim(_)
            | WorkGeometryDefinition::Mark(_)
            | WorkGeometryDefinition::Finish(_)
            | WorkGeometryDefinition::IMate(_)
            | WorkGeometryDefinition::RuledSurface(_)
            | WorkGeometryDefinition::Ucs(_)
            | WorkGeometryDefinition::ExtendSurface(_)
            | WorkGeometryDefinition::BoundaryPatch(_)
            | WorkGeometryDefinition::FitMeshFace(_)
            | WorkGeometryDefinition::BendPart(_)
            | WorkGeometryDefinition::Freeform(_)
            | WorkGeometryDefinition::NonParametricBase(_)
            | WorkGeometryDefinition::Surfacing(_)
            | WorkGeometryDefinition::RepairBodies(_)
            | WorkGeometryDefinition::Simplify(_)
            | WorkGeometryDefinition::Shell(_)
            | WorkGeometryDefinition::MoveBody(_)
            | WorkGeometryDefinition::Mirror(_)
            | WorkGeometryDefinition::CircularPattern(_)
            | WorkGeometryDefinition::RectangularPattern(_)
            | WorkGeometryDefinition::SketchDrivenPattern(_) => {
                return false;
            }
            WorkGeometryDefinition::Axis(_) | WorkGeometryDefinition::AxisThroughPoints(_) => {
                Self::Axes
            }
            WorkGeometryDefinition::Point(_)
            | WorkGeometryDefinition::PointAtReference(_)
            | WorkGeometryDefinition::WorkPoint(_) => Self::Points,
            WorkGeometryDefinition::Fixed(_)
            | WorkGeometryDefinition::Offset { .. }
            | WorkGeometryDefinition::ParallelThroughPoint(_)
            | WorkGeometryDefinition::ThroughThreePoints(_)
            | WorkGeometryDefinition::LineThroughPoint(_)
            | WorkGeometryDefinition::NormalToAxis(_)
            | WorkGeometryDefinition::ThroughTwoAxes(_)
            | WorkGeometryDefinition::AtAngleAboutAxis(_)
            | WorkGeometryDefinition::WorkPlaneExtended(_) => Self::Planes,
        };
        self == kind
    }
    fn origin_count(self) -> usize {
        match self {
            Self::Axes | Self::Planes => 3,
            Self::Points => 1,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Axes => "Work Axis",
            Self::Points => "Work Point",
            Self::Planes => "Work Plane",
        }
    }
}
fn api_error(cause: impl std::fmt::Display) -> Error {
    Error(cause.to_string())
}

#[cfg(test)]
mod tests;

fn query_args<T: serde::de::DeserializeOwned + Default>(
    method: &str,
    request: &[u8],
) -> Result<T, Error> {
    if request.is_empty() {
        return Ok(T::default());
    }
    decode::<Option<T>>(method, request).map(Option::unwrap_or_default)
}

fn datum_snapshot<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
) -> Result<(u64, DocumentGuid, &DocumentSnapshot), Error> {
    let document = active_part(files)?;
    let guid = files
        .workspace()
        .identity(document)
        .map_err(api_error)?
        .internal_name;
    let snapshot = files
        .workspace()
        .session(document)
        .map_err(api_error)?
        .snapshot();
    Ok((document, guid, snapshot))
}

fn assign_metadata(
    snapshot: &mut DocumentSnapshot,
    id: FeatureId,
    construction: bool,
    visible: bool,
) -> Result<(), Error> {
    snapshot
        .work_geometry
        .set_work_plane_construction(id, construction)
        .map_err(api_error)?;
    snapshot
        .work_geometry
        .set_datum_visible(id, visible)
        .map_err(api_error)
}
