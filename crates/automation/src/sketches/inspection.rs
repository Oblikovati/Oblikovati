// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_model::document_sketch::{PlacedSketch, PlacedSketchHealth, SketchEvaluation};
use oblikovati_model::feature::work_geometry::WorkGeometryEvaluation;

pub(crate) fn query_reads_work_geometry(
    snapshot: &DocumentSnapshot,
    method: &str,
    request: &[u8],
) -> Result<bool, Error> {
    let reads_work_geometry = |id| {
        snapshot
            .sketch_inspection_needs_work_geometry(id)
            .map_err(api_error)
    };
    if method == METHOD_SKETCH_GET {
        let args: SketchArgs = crate::decode(method, request)?;
        let id = sketch_at(snapshot, args.sketch_index)?;
        return reads_work_geometry(id);
    }
    for sketch in snapshot.sketches.sketches() {
        if reads_work_geometry(sketch.id())? {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(crate) fn query<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
    editing: Option<(u64, DocumentSketchId)>,
) -> Result<Vec<u8>, Error> {
    query_with_datums(files, method, request, editing, None)
}
pub(crate) fn query_with_datums<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
    editing: Option<(u64, DocumentSketchId)>,
    datums: Option<&WorkGeometryEvaluation>,
) -> Result<Vec<u8>, Error> {
    let document = owner::active_sketch_host(files)?;
    let session = files.workspace().session(document).map_err(api_error)?;
    query_session(session, document, method, request, editing, datums)
}

pub(crate) fn query_session<O: TransactionObserver>(
    session: &oblikovati_session::DocumentSession<O>,
    document: u64,
    method: &str,
    request: &[u8],
    editing: Option<(u64, DocumentSketchId)>,
    datums: Option<&WorkGeometryEvaluation>,
) -> Result<Vec<u8>, Error> {
    if method == METHOD_SKETCH_GET {
        let args: SketchArgs = crate::decode(method, request)?;
        let id = sketch_at(session.snapshot(), args.sketch_index)?;
        return encode(&inspect(
            session,
            document,
            args.sketch_index,
            id,
            editing,
            datums,
        )?);
    }
    encode(&ListSketchesResult {
        sketches: Some(list_sketches(session, document, editing, datums)?),
    })
}

fn list_sketches<O: TransactionObserver>(
    session: &oblikovati_session::DocumentSession<O>,
    document: u64,
    editing: Option<(u64, DocumentSketchId)>,
    datums: Option<&WorkGeometryEvaluation>,
) -> Result<Vec<SketchInfo>, Error> {
    session
        .snapshot()
        .sketches
        .sketches()
        .iter()
        .enumerate()
        .map(|(index, sketch)| {
            inspect(
                session,
                document,
                wire_count(index)?,
                sketch.id(),
                editing,
                datums,
            )
        })
        .collect()
}

fn inspect<O: TransactionObserver>(
    session: &oblikovati_session::DocumentSession<O>,
    document: u64,
    index: i64,
    id: DocumentSketchId,
    editing: Option<(u64, DocumentSketchId)>,
    datums: Option<&WorkGeometryEvaluation>,
) -> Result<SketchInfo, Error> {
    inspect_snapshot_with_datums(
        session.snapshot(),
        document,
        index,
        id,
        editing,
        session.sketch_solve_options().rank_tolerance,
        datums,
    )
}

pub(super) fn inspect_snapshot(
    snapshot: &DocumentSnapshot,
    document: u64,
    index: i64,
    id: DocumentSketchId,
    editing: Option<(u64, DocumentSketchId)>,
    rank_tolerance: f64,
) -> Result<SketchInfo, Error> {
    inspect_snapshot_with_datums(snapshot, document, index, id, editing, rank_tolerance, None)
}
fn inspect_snapshot_with_datums(
    snapshot: &DocumentSnapshot,
    document: u64,
    index: i64,
    id: DocumentSketchId,
    editing: Option<(u64, DocumentSketchId)>,
    rank_tolerance: f64,
    datums: Option<&WorkGeometryEvaluation>,
) -> Result<SketchInfo, Error> {
    let sketch = snapshot.sketches.get(id).map_err(api_error)?;
    let health = match datums {
        Some(datums) => snapshot.document_sketch_health_with_datums(id, datums),
        None => snapshot.document_sketch_health(id),
    }
    .map_err(api_error)?;
    let (dof, healthy) = match health {
        PlacedSketchHealth::Current(SketchEvaluation::Numerical(report))
            if report.termination == SolveTermination::Converged
                && rank_tolerance
                    == oblikovati_solve::nonlinear::SolveOptions::default().rank_tolerance =>
        {
            (
                report.structure.degrees_of_freedom,
                report.structure.status != ConstraintStatus::OverConstrained,
            )
        }
        _ => {
            let structure = match datums {
                Some(datums) => {
                    snapshot.analyze_document_sketch_with_datums(id, rank_tolerance, datums)
                }
                None => snapshot.analyze_document_sketch(id, rank_tolerance),
            }
            .map_err(api_error)?;
            (structure.degrees_of_freedom, false)
        }
    };
    let mut summary = sketch_summary(snapshot, sketch, index, datums)?;
    summary.dof = wire_count(dof)?;
    summary.editing = editing == Some((document, id));
    summary.healthy = healthy;
    Ok(summary)
}

fn sketch_summary(
    snapshot: &DocumentSnapshot,
    sketch: &PlacedSketch,
    index: i64,
    datums: Option<&WorkGeometryEvaluation>,
) -> Result<SketchInfo, Error> {
    let plane = match datums {
        Some(datums) => snapshot.resolve_sketch_plane_with_datums(sketch.id(), datums),
        None => snapshot.resolve_sketch_plane(sketch.id()),
    }
    .map_err(api_error)?;
    let owned_by = consuming_feature(snapshot, sketch.id());
    Ok(SketchInfo {
        index,
        name: sketch.name().into(),
        plane: plane_label(plane.normal()).into(),
        // #3826: read saved visibility; shared/style editing remains deferred (#3563).
        visible: sketch.visible(),
        entity_count: wire_count(sketch.geometry().entity_ids().len())?,
        consumed: owned_by.is_some(),
        owned_by: owned_by.unwrap_or_default().into(),
        ..Default::default()
    })
}

fn consuming_feature(snapshot: &DocumentSnapshot, sketch: DocumentSketchId) -> Option<&str> {
    snapshot
        .work_geometry
        .sketch_consumers(sketch)
        .next()
        .map(|feature| feature.name())
}

fn plane_label(normal: [f64; 3]) -> &'static str {
    match normal.map(f64::abs) {
        [0.0, 0.0, 1.0] => "XY",
        [0.0, 1.0, 0.0] => "XZ",
        [1.0, 0.0, 0.0] => "YZ",
        _ => "custom",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_model::feature::part::PartFeatureDefinition;
    use oblikovati_model::{
        feature::{
            AuthoredFeature, FeatureId, FeatureReadFootprint,
            sketch_prism::{SketchDirectedCurve, SketchPrismDefinition, SketchPrismSelection},
            work_geometry::DatumLength,
        },
        sketch::SketchEntityId,
    };

    #[test]
    fn plane_names_accept_reversed_normals_and_keep_oblique_planes_custom() {
        for (normal, name) in [
            ([0., 0., -1.], "XY"),
            ([0., -1., 0.], "XZ"),
            ([-1., 0., 0.], "YZ"),
            ([0.6, 0.8, 0.], "custom"),
        ] {
            assert_eq!(plane_label(normal), name);
        }
    }

    #[test]
    fn consumer_names_come_from_authored_feature_incidence_in_program_order() {
        let mut snapshot = DocumentSnapshot {
            work_geometry: Default::default(),
            sketches: Default::default(),
            attributes: Default::default(),
            attachments: Default::default(),
            interests: Default::default(),
            resources: Default::default(),
            assets: Default::default(),
            model_states: None,
            ipart_factory: None,
            assembly: None,
            drawing: None,
            body_names: Default::default(),
            origin_visibility: Default::default(),
            export_objects: Default::default(),
            design_views: Default::default(),
            part_design_views: None,
            sketch_settings: None,
            parameters: oblikovati_model::parameter::ParameterCollection::new(Default::default()),
            properties: Default::default(),
        };
        assert_eq!(consuming_feature(&snapshot, DocumentSketchId(1)), None);
        for (id, name) in [(1, "First extrusion"), (2, "Second extrusion")] {
            let definition = consumer_definition(DocumentSketchId(1));
            snapshot
                .work_geometry
                .append(AuthoredFeature::new(
                    FeatureId(id),
                    name,
                    PartFeatureDefinition::SketchPrism(Box::new(definition)),
                    FeatureReadFootprint::new(vec![], false),
                ))
                .unwrap();
        }
        assert_eq!(
            consuming_feature(&snapshot, DocumentSketchId(1)),
            Some("First extrusion")
        );
        assert_eq!(
            snapshot
                .work_geometry
                .sketch_consumers(DocumentSketchId(1))
                .map(|feature| feature.id().0)
                .collect::<Vec<_>>(),
            [1, 2]
        );
        assert_eq!(consuming_feature(&snapshot, DocumentSketchId(2)), None);
    }

    fn consumer_definition(sketch: DocumentSketchId) -> SketchPrismDefinition {
        let outer = (1..=3)
            .map(|id| SketchDirectedCurve {
                curve: SketchEntityId(id),
                reversed: false,
            })
            .collect();
        SketchPrismDefinition::new(
            sketch,
            SketchPrismSelection {
                outer,
                holes: vec![],
            },
            [
                DatumLength::Constant(0.),
                DatumLength::Constant(0.),
                DatumLength::Constant(1.),
            ],
        )
        .unwrap()
    }
}
