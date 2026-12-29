// SPDX-License-Identifier: GPL-2.0-only
//! Detached face deletion with open-shell conversion or Martensite defeaturing heal (#3918).
use super::*;
use martensite_tkbo::brep_algo_api::BRepAlgoAPIDefeaturing;
use martensite_tkbrep::{
    brep::BRepBuilder,
    topexp,
    topods::{self, Shell},
    toptools::{IndexedMapOfShape, MapOfShape},
};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tktopalgo::brep_check::BRepCheckAnalyzer;
use std::collections::BTreeSet;

/// Resolved inputs for detached Martensite Delete Face construction.
pub(in crate::kernel::prism::named) struct DeleteFaceRequest<'a> {
    pub faces: &'a [Vec<u8>],
    pub heal_remaining_faces: bool,
    pub select_lump_or_void: bool,
}

impl NamedPrismSnapshot {
    /// Construct a detached Delete Face candidate from named faces (#3918).
    pub(in crate::kernel::prism::named) fn delete_face_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        request: &DeleteFaceRequest<'_>,
    ) -> Result<BlendCandidate, String> {
        build_delete_face_candidate(
            self.blend_input_topology(history, document)?,
            history,
            document,
            request,
        )
    }
}

pub(super) fn build_delete_face_candidate(
    mut input: BlendInputTopology<'_>,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    request: &DeleteFaceRequest<'_>,
) -> Result<BlendCandidate, String> {
    let _ = request.select_lump_or_void;
    validate_delete_face_inputs(&input.source, request.faces)?;
    let (body, sources) = input.copy_body_and_sources("delete face input")?;
    let targets = selected_face_shapes(&sources, request.faces)?;
    let (shape, records) = match request.heal_remaining_faces {
        true => delete_faces_with_heal(&body, &sources, &targets)?,
        false => delete_faces_to_open_shell(&body, &sources, &targets)?,
    };
    validate_deleted_shape(&shape)?;
    let achieved = delete_face_tolerance(&body, &shape, input.resolution)?;
    Ok(input.into_candidate(history, document, shape, records, achieved))
}

fn validate_deleted_shape(shape: &Shape) -> Result<(), String> {
    crate::kernel::checked_shape::require_geometry(shape, "delete face")
        .map_err(|cause| format!("Create DelFace feature failed: {cause}"))?;
    let valid = BRepCheckAnalyzer::new(shape, true, false, false)
        .and_then(|analyzer| analyzer.is_valid())
        .map_err(|cause| format!("Create DelFace feature failed: BRep check error ({cause})"))?;
    if !valid {
        return Err(
            "Create DelFace feature failed: resulting topology failed BRep validation".into(),
        );
    }
    Ok(())
}

fn delete_face_tolerance(
    body: &Shape,
    shape: &Shape,
    resolution: Option<PrismResolution>,
) -> Result<Option<PrismAchievedTolerance>, String> {
    if resolution.is_none() {
        return Ok(None);
    }
    Ok(Some(super::tolerances::check_budget(
        body,
        shape,
        resolution,
        "delete face",
    )?))
}

fn delete_faces_to_open_shell(
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
    targets: &[Shape],
) -> Result<(Shape, Vec<BlendHistoryRecord>), String> {
    let kept: Vec<_> = collect_shapes(body, ShapeEnum::Face)?
        .into_iter()
        .filter(|face| !targets.iter().any(|target| target.is_same(face)))
        .collect();
    if kept.is_empty() {
        return Err("Create DelFace feature failed: cannot delete every face of the body".into());
    }
    let shape = build_shell_from_faces(&kept)?;
    let records = deletion_history_records(sources, &collect_entity_map(&shape)?);
    Ok((shape, records))
}

fn build_shell_from_faces(faces: &[Shape]) -> Result<Shape, String> {
    let builder = BRepBuilder::default();
    let mut shell = Shell::default();
    builder.make_shell(&mut shell);
    for face in faces {
        builder
            .add(&mut shell, face)
            .map_err(|c| format!("Create DelFace feature failed: shell build ({c})"))?;
    }
    Ok(shell.into_shape())
}

pub(super) fn deletion_history_records(
    sources: &[(Vec<u8>, Shape)],
    live: &MapOfShape,
) -> Vec<BlendHistoryRecord> {
    sources
        .iter()
        .map(|(name, source)| BlendHistoryRecord {
            name: name.clone(),
            source: source.clone(),
            generated: Vec::new(),
            modified: Vec::new(),
            deleted: !live.contains(source),
            transient: false,
        })
        .collect()
}

fn delete_faces_with_heal(
    body: &Shape,
    sources: &[(Vec<u8>, Shape)],
    targets: &[Shape],
) -> Result<(Shape, Vec<BlendHistoryRecord>), String> {
    if collect_shapes(body, ShapeEnum::Solid)?.is_empty() {
        return Err(
            "Create DelFace feature failed: Heal Remaining Faces requires a solid body".into(),
        );
    }
    let before_faces = collect_shapes(body, ShapeEnum::Face)?.len();
    let (mut algo, shape) = run_defeaturing(body, targets)?;
    let live = verify_healed_deletion(&mut algo, &shape, targets, before_faces)?;
    let records = collect_healed_history(&mut algo, sources, &live)?;
    Ok((shape, records))
}

fn run_defeaturing(
    body: &Shape,
    targets: &[Shape],
) -> Result<(BRepAlgoAPIDefeaturing, Shape), String> {
    let mut algo = BRepAlgoAPIDefeaturing::new();
    algo.set_shape(body);
    for face in targets {
        algo.add_face_to_remove(face);
    }
    algo.set_to_fill_history(true);
    algo.build();
    if !algo.is_done() || algo.has_errors() {
        return Err(
            "Create DelFace feature failed: unable to heal remaining faces around selection".into(),
        );
    }
    let shape = unwrap_healed_solid(algo.shape().clone())?;
    Ok((algo, shape))
}

fn unwrap_healed_solid(raw_shape: Shape) -> Result<Shape, String> {
    if raw_shape.is_null() {
        return Err("Create DelFace feature failed: healed result shape is empty".into());
    }
    let solids = collect_shapes(&raw_shape, ShapeEnum::Solid)?;
    Ok(if solids.len() == 1 {
        solids[0].clone()
    } else {
        raw_shape
    })
}

const ERR_HEAL_UNABLE: &str =
    "Create DelFace feature failed: remaining faces cannot be extended to heal the deleted face";
const ERR_HEAL_NOT_REDUCED: &str =
    "Create DelFace feature failed: healed face deletion did not reduce the solid cleanly";

fn verify_healed_deletion(
    algo: &mut BRepAlgoAPIDefeaturing,
    shape: &Shape,
    targets: &[Shape],
    before_faces: usize,
) -> Result<MapOfShape, String> {
    let after_faces = collect_shapes(shape, ShapeEnum::Face)?.len();
    let live = collect_entity_map(shape)?;
    if targets
        .iter()
        .any(|f| !algo.is_deleted(f).unwrap_or(false) || live.contains(f))
    {
        return Err(ERR_HEAL_UNABLE.into());
    }
    if after_faces >= before_faces || after_faces == 0 {
        return Err(ERR_HEAL_NOT_REDUCED.into());
    }
    Ok(live)
}

fn collect_healed_history(
    algo: &mut BRepAlgoAPIDefeaturing,
    sources: &[(Vec<u8>, Shape)],
    live: &MapOfShape,
) -> Result<Vec<BlendHistoryRecord>, String> {
    let mut retained = MapOfShape::default();
    let mut records = sources
        .iter()
        .map(|(n, s)| healed_history_record(algo, (n, s), live, &mut retained))
        .collect::<Result<Vec<_>, _>>()?;
    for record in &mut records {
        record.generated.retain(|child| !retained.contains(child));
    }
    Ok(records)
}

fn healed_history_record(
    algo: &mut BRepAlgoAPIDefeaturing,
    (name, source): (&[u8], &Shape),
    live: &MapOfShape,
    retained: &mut MapOfShape,
) -> Result<BlendHistoryRecord, String> {
    let (modified, generated, kernel_deleted) = query_defeaturing_history(algo, source)?;
    record_retained_shapes(source, &modified, live, retained);
    let deleted =
        kernel_deleted || (modified.is_empty() && generated.is_empty() && !live.contains(source));
    Ok(BlendHistoryRecord {
        name: name.to_vec(),
        source: source.clone(),
        generated,
        modified,
        deleted,
        transient: false,
    })
}

fn query_defeaturing_history(
    algo: &mut BRepAlgoAPIDefeaturing,
    source: &Shape,
) -> Result<(Vec<Shape>, Vec<Shape>, bool), String> {
    let modified = algo
        .modified(source)
        .map_err(|c| format!("delete face modified history: {c}"))?;
    let generated = algo
        .generated(source)
        .map_err(|c| format!("delete face generated history: {c}"))?;
    let deleted = algo
        .is_deleted(source)
        .map_err(|c| format!("delete face deleted history: {c}"))?;
    Ok((modified, generated, deleted))
}

fn record_retained_shapes(
    source: &Shape,
    modified: &[Shape],
    live: &MapOfShape,
    retained: &mut MapOfShape,
) {
    if live.contains(source) {
        let _ = retained.add(source.clone());
    }
    for image in modified {
        if live.contains(image) {
            let _ = retained.add(image.clone());
        }
    }
}

pub(super) fn collect_shapes(shape: &Shape, kind: ShapeEnum) -> Result<Vec<Shape>, String> {
    let mut indexed = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shape, kind, &mut indexed).map_err(|cause| cause.to_string())?;
    (1..=indexed.extent())
        .map(|index| {
            indexed
                .find_key(index)
                .cloned()
                .map_err(|cause| cause.to_string())
        })
        .collect()
}

pub(super) fn collect_entity_map(shape: &Shape) -> Result<MapOfShape, String> {
    let mut map = MapOfShape::default();
    for kind in [ShapeEnum::Face, ShapeEnum::Edge, ShapeEnum::Vertex] {
        for entity in collect_shapes(shape, kind)? {
            let _ = map.add(entity);
        }
    }
    Ok(map)
}

fn validate_delete_face_inputs(
    sources: &[(Vec<u8>, Shape)],
    faces: &[Vec<u8>],
) -> Result<(), String> {
    let unique: BTreeSet<_> = faces.iter().collect();
    if faces.is_empty() || unique.len() != faces.len() {
        return Err(format!(
            "delete face faces {}, unique {}: expected unique nonempty faces",
            faces.len(),
            unique.len()
        ));
    }
    for key in faces {
        let _ = named_face_source(sources, key)?;
    }
    Ok(())
}

fn selected_face_shapes(
    sources: &[(Vec<u8>, Shape)],
    faces: &[Vec<u8>],
) -> Result<Vec<Shape>, String> {
    faces
        .iter()
        .map(|key| named_face_source(sources, key).cloned())
        .collect()
}

fn named_face_source<'a>(sources: &'a [(Vec<u8>, Shape)], key: &[u8]) -> Result<&'a Shape, String> {
    let matches: Vec<_> = sources
        .iter()
        .filter(|(name, _)| name == key)
        .map(|(_, shape)| shape)
        .collect();
    let [shape] = matches.as_slice() else {
        return Err(format!(
            "delete {}, matches {}: expected exactly one named face in the source body",
            diagnostics::format_key_summary(key),
            matches.len()
        ));
    };
    let label = diagnostics::format_shape_label(None, key, shape);
    topods::face(shape).map_err(|cause| format!("delete {label}: expected a face: {cause}"))?;
    Ok(shape)
}
