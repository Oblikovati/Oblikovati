// SPDX-License-Identifier: GPL-2.0-only
//! Wave 8D-6b 2D sketch wire parity unit tests (lifecycle, profiles, formatting, blocks, text, move).

use crate::{MemoryDocumentFiles, Workspace, WorkspaceHost};
use oblikovati_api::{
    client::Caller,
    types::{Color, OVERRIDE_COLOR_SOURCE},
    wire::*,
};
use oblikovati_foundation::SystemGuidSource;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::json;

fn call_ok<Req: Serialize, Res: DeserializeOwned>(
    host: &WorkspaceHost<'_, MemoryDocumentFiles>,
    method: &str,
    req: &Req,
) -> Res {
    let body = serde_json::to_vec(req).expect("encode request");
    let reply = host
        .call(method, &body)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_slice(&reply).unwrap_or_else(|e| panic!("{method} decode failed: {e}"))
}

fn open_part_with_rectangle(host: &WorkspaceHost<'_, MemoryDocumentFiles>) -> (i64, Vec<u64>) {
    let _: DocumentInfo = call_ok(
        host,
        METHOD_DOCUMENTS_CREATE,
        &json!({ "type": "part", "name": "SketchParity" }),
    );
    let sk: CreateSketchResult = call_ok(host, METHOD_SKETCH_CREATE, &json!({ "plane": "xy" }));
    let _: serde_json::Value = call_ok(
        host,
        METHOD_SKETCH_RECTANGLE,
        &json!({ "sketchIndex": sk.sketch_index, "width": "10 mm", "height": "5 mm" }),
    );
    let ents: serde_json::Value = call_ok(
        host,
        METHOD_SKETCH_ENTITIES,
        &json!({ "sketchIndex": sk.sketch_index }),
    );
    let lines = ents
        .get("entities")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter(|e| e.get("kind").and_then(|k| k.as_str()) == Some("line"))
                .filter_map(|e| e.get("id").and_then(|id| id.as_u64()))
                .collect()
        })
        .unwrap_or_default();
    (sk.sketch_index, lines)
}

#[test]
fn wave8d6b_sketch_lifecycle_profiles_constraints_and_dimensions() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SystemGuidSource;
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");
    let (sk0, _lines) = open_part_with_rectangle(&host);

    let list: ListSketchesResult = call_ok(&host, METHOD_SKETCH_LIST, &json!({}));
    assert_eq!(list.sketches.unwrap().len(), 1);

    let ed: EditSketchResult = call_ok(&host, METHOD_SKETCH_EDIT, &json!({ "sketchIndex": sk0 }));
    assert!(ed.editing);
    let info: SketchInfo = call_ok(&host, METHOD_SKETCH_GET, &json!({ "sketchIndex": sk0 }));
    assert!(info.editing);
    let ex: EditSketchResult = call_ok(
        &host,
        METHOD_SKETCH_EXIT_EDIT,
        &json!({ "sketchIndex": sk0 }),
    );
    assert!(!ex.editing);

    let hidden: SketchInfo = call_ok(
        &host,
        METHOD_SKETCH_SET_PROPERTY,
        &json!({ "sketchIndex": sk0, "property": "visible", "value": "false" }),
    );
    assert!(!hidden.visible);
    assert!(
        host.call(
            METHOD_SKETCH_SET_PROPERTY,
            br#"{"sketchIndex":0,"property":"unknown","value":"true"}"#
        )
        .is_err()
    );

    let deps: SketchDependentsResult = call_ok(
        &host,
        METHOD_SKETCH_DEPENDENTS,
        &json!({ "sketchIndex": sk0 }),
    );
    assert!(deps.dependents.unwrap().is_empty());

    let solved: SolveSketchResult =
        call_ok(&host, METHOD_SKETCH_SOLVE, &json!({ "sketchIndex": sk0 }));
    assert!(solved.converged);

    let profs: ListProfilesResult = call_ok(
        &host,
        METHOD_SKETCH_PROFILES,
        &json!({ "sketchIndex": sk0 }),
    );
    assert!(!profs.profiles.unwrap().is_empty());

    let rprop: RegionPropertiesResult = call_ok(
        &host,
        METHOD_SKETCH_REGION_PROPERTIES,
        &json!({ "sketchIndex": sk0, "profileIndex": 0, "accuracy": "medium" }),
    );
    assert!(rprop.area > 0.4 && rprop.perimeter > 2.5);
    assert!(
        host.call(
            METHOD_SKETCH_REGION_PROPERTIES,
            br#"{"sketchIndex":0,"profileIndex":0,"accuracy":"bogus"}"#
        )
        .is_err()
    );

    let cs: ListConstraintsResult = call_ok(
        &host,
        METHOD_SKETCH_CONSTRAINTS,
        &json!({ "sketchIndex": sk0 }),
    );
    if !cs.constraints.unwrap_or_default().is_empty() {
        let _: OKResult = call_ok(
            &host,
            METHOD_SKETCH_DELETE_CONSTRAINT,
            &json!({ "sketchIndex": sk0, "constraintIndex": 0 }),
        );
    }

    let dims: ListDimensionsResult = call_ok(
        &host,
        METHOD_SKETCH_DIMENSIONS,
        &json!({ "sketchIndex": sk0 }),
    );
    if !dims.dimensions.unwrap_or_default().is_empty() {
        let _: OKResult = call_ok(
            &host,
            METHOD_SKETCH_MOVE_DIMENSION,
            &json!({ "sketchIndex": sk0, "dimensionIndex": 0, "textPoint": [1.0, 2.0] }),
        );
        let _: OKResult = call_ok(
            &host,
            METHOD_SKETCH_DRIVE_DIMENSION,
            &json!({ "sketchIndex": sk0, "dimensionIndex": 0, "setDriven": true, "driven": true }),
        );
        let _: DeleteSketchDimensionResult = call_ok(
            &host,
            METHOD_SKETCH_DELETE_DIMENSION,
            &json!({ "sketchIndex": sk0, "dimensionIndex": 0 }),
        );
    }

    let sk1: CreateSketchResult = call_ok(&host, METHOD_SKETCH_CREATE, &json!({ "plane": "xz" }));
    let copied: CopySketchResult = call_ok(
        &host,
        METHOD_SKETCH_COPY_TO,
        &json!({ "sourceIndex": sk0, "targetIndex": sk1.sketch_index, "position": [1.0, 0.0] }),
    );
    assert!(copied.count > 0);

    let _: OKResult = call_ok(
        &host,
        METHOD_SKETCH_DELETE,
        &json!({ "sketchIndex": sk1.sketch_index }),
    );
}

#[test]
fn wave8d6b_sketch_format_glyphs_inference_and_refs() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SystemGuidSource;
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");
    let (sk0, lines) = open_part_with_rectangle(&host);
    let line_id = lines[0];

    let fm0: SketchFormatModesView = call_ok(&host, METHOD_SKETCH_GET_FORMAT_MODES, &json!({}));
    let mut fm_next = fm0.clone();
    fm_next.modes.construction = !fm0.modes.construction;
    let fm1: SketchFormatModesView = call_ok(&host, METHOD_SKETCH_SET_FORMAT_MODES, &fm_next);
    assert_eq!(fm1.modes.construction, !fm0.modes.construction);

    let ef0: SketchEntityFormatView = call_ok(
        &host,
        METHOD_SKETCH_GET_ENTITY_FORMAT,
        &json!({ "entityId": line_id }),
    );
    assert!(!ef0.has_format);
    let ef1: SketchEntityFormatView = call_ok(
        &host,
        METHOD_SKETCH_SET_ENTITY_FORMAT,
        &json!({ "entityId": line_id, "format": { "lineWeight": 0.5 } }),
    );
    assert!(ef1.has_format);

    let clt0: SketchCustomLineTypeResult = call_ok(
        &host,
        METHOD_SKETCH_GET_CUSTOM_LINE_TYPE,
        &json!({ "sketchIndex": sk0 }),
    );
    assert!(!clt0.loaded);
    let tmp_lin = std::env::temp_dir().join("wave8d6b_dash.lin");
    let _ = std::fs::write(&tmp_lin, "*DASH,Dashed\nA,0.5,-0.25\n");
    let clt1: SketchCustomLineTypeResult = call_ok(
        &host,
        METHOD_SKETCH_SET_CUSTOM_LINE_TYPE,
        &json!({
            "sketchIndex": sk0,
            "fullFileName": tmp_lin.to_string_lossy(),
            "lineTypeName": "DASH"
        }),
    );
    assert!(clt1.loaded && clt1.line_type_name == "DASH");
    let _ = std::fs::remove_file(&tmp_lin);

    let gv0: ConstraintGlyphsVisibilityResult = call_ok(
        &host,
        METHOD_SKETCH_CONSTRAINT_GLYPH_VISIBILITY,
        &json!({ "sketchIndex": sk0 }),
    );
    if let Some(&cid) = gv0.relation_i_ds.as_deref().and_then(|s| s.first()) {
        let _: OKResult = call_ok(
            &host,
            METHOD_SKETCH_SET_CONSTRAINT_GLYPH_VISIBILITY,
            &json!({ "sketchIndex": sk0, "constraintId": cid, "visible": false }),
        );
    }
    let _: OKResult = call_ok(
        &host,
        METHOD_SKETCH_SET_ALL_CONSTRAINT_GLYPHS_VISIBILITY,
        &json!({ "sketchIndex": sk0, "visible": false }),
    );

    let inf0: InferenceOptionsView =
        call_ok(&host, METHOD_SKETCH_GET_INFERENCE_OPTIONS, &json!({}));
    let inf1: InferenceOptionsView = call_ok(&host, METHOD_SKETCH_SET_INFERENCE_OPTIONS, &inf0);
    assert_eq!(inf1.infer_enabled, inf0.infer_enabled);

    let sc0: SketchInferenceScopeView = call_ok(
        &host,
        METHOD_SKETCH_GET_INFERENCE_SCOPE,
        &json!({ "sketchIndex": sk0 }),
    );
    let sc1: SketchInferenceScopeView = call_ok(
        &host,
        METHOD_SKETCH_SET_INFERENCE_SCOPE,
        &json!({ "sketchIndex": sk0, "scope": sc0.scope, "entities": [line_id] }),
    );
    assert_eq!(sc1.entities.unwrap(), vec![line_id]);

    let rk: SketchReferenceKeyResult = call_ok(
        &host,
        METHOD_SKETCH_REFERENCE_KEY,
        &json!({ "sketchIndex": sk0 }),
    );
    let resolved: ResolveSketchReferenceResult = call_ok(
        &host,
        METHOD_SKETCH_RESOLVE_REFERENCE,
        &json!({ "referenceKey": rk.reference_key }),
    );
    assert!(resolved.found && resolved.sketch_index == sk0);
}

#[test]
fn wave8d6b_sketch_blocks_media_move_text_and_spline() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SystemGuidSource;
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");
    let (sk0, _lines) = open_part_with_rectangle(&host);

    let bdef: SketchBlockDefinitionInfo = call_ok(
        &host,
        METHOD_SKETCH_BLOCK_DEFINITION_CREATE,
        &json!({ "name": "BoltHead" }),
    );
    assert_eq!(bdef.name, "BoltHead");
    let defs: ListBlockDefinitionsResult =
        call_ok(&host, METHOD_SKETCH_BLOCK_DEFINITION_LIST, &json!({}));
    assert_eq!(defs.definitions.unwrap().len(), 1);
    let red = Color {
        r: 255,
        g: 0,
        b: 0,
        opacity: 1.0,
        source: OVERRIDE_COLOR_SOURCE,
    };
    let _: OKResult = call_ok(
        &host,
        METHOD_SKETCH_SET_BLOCK_DEFINITION_COLOR,
        &json!({ "name": "BoltHead", "color": red }),
    );

    let inst: AddSketchBlockResult = call_ok(
        &host,
        METHOD_SKETCH_ADD_BLOCK_INSTANCE,
        &json!({ "sketchIndex": sk0, "definition": "BoltHead", "position": [2.0, 3.0], "scale": 1.0 }),
    );
    let insts: ListBlockInstancesResult = call_ok(
        &host,
        METHOD_SKETCH_LIST_BLOCK_INSTANCES,
        &json!({ "sketchIndex": sk0 }),
    );
    assert_eq!(insts.instances.unwrap().len(), 1);
    let blue = Color {
        r: 0,
        g: 128,
        b: 255,
        opacity: 1.0,
        source: OVERRIDE_COLOR_SOURCE,
    };
    let _: OKResult = call_ok(
        &host,
        METHOD_SKETCH_SET_BLOCK_INSTANCE_COLOR,
        &json!({ "sketchIndex": sk0, "instanceId": inst.entity_id, "color": blue }),
    );
    let _: ExplodeSketchBlockResult = call_ok(
        &host,
        METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE,
        &json!({ "sketchIndex": sk0, "instanceId": inst.entity_id }),
    );
    let _: OKResult = call_ok(
        &host,
        METHOD_SKETCH_BLOCK_DEFINITION_DELETE,
        &json!({ "name": "BoltHead" }),
    );

    let img: AddSketchImageResult = call_ok(
        &host,
        METHOD_SKETCH_ADD_IMAGE,
        &json!({ "sketchIndex": sk0, "ref": "logo.png", "anchor": [0.0, 0.0], "width": "4", "height": "2", "opacity": 0.8 }),
    );
    assert!(img.entity_id > 0);
    let fill: AddEntityIDResult = call_ok(
        &host,
        METHOD_SKETCH_ADD_FILL_REGION,
        &json!({ "sketchIndex": sk0, "profileIndex": 0 }),
    );
    assert!(fill.entity_id > 0);
    let assoc: AddSketchEntityResult = call_ok(
        &host,
        METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY,
        &json!({ "sketchIndex": sk0, "kind": "circle", "points": [[1.0, 1.0]], "radius": "0.5 cm" }),
    );
    assert!(assoc.entity_id > 0);
    let sil: ProjectGeometryResult = call_ok(
        &host,
        METHOD_SKETCH_PROJECT_SILHOUETTE,
        &json!({ "sketchIndex": sk0, "faceRef": "face:0" }),
    );
    assert!(sil.healthy);

    let pt: AddSketchEntityResult = call_ok(
        &host,
        METHOD_SKETCH_ADD_ENTITY,
        &json!({ "sketchIndex": sk0, "kind": "point", "points": [[3.0, 4.0]] }),
    );
    let plan: PlanSketchMoveResult = call_ok(
        &host,
        METHOD_SKETCH_PLAN_MOVE,
        &json!({
            "sketchIndex": sk0,
            "entities": [pt.entity_id],
            "vector": [1.0, -1.0],
            "dimensionPolicy": "prompt",
            "geometricPolicy": "prompt"
        }),
    );
    let commit: CommitSketchMoveResult = call_ok(
        &host,
        METHOD_SKETCH_COMMIT_MOVE,
        &json!({ "token": plan.token, "approveDimensions": true, "approveGeometric": true }),
    );
    assert!(commit.committed);

    let txt: AddEntityIDResult = call_ok(
        &host,
        METHOD_SKETCH_ADD_TEXT,
        &json!({ "sketchIndex": sk0, "text": "PART-A", "anchor": [0.0, 0.0], "height": "0.5", "font": "sans" }),
    );
    let got: SketchTextResult = call_ok(
        &host,
        METHOD_SKETCH_GET_TEXT,
        &json!({ "sketchIndex": sk0, "entityId": txt.entity_id }),
    );
    assert_eq!(got.style.content, "PART-A");
    let edited: SketchTextResult = call_ok(
        &host,
        METHOD_SKETCH_EDIT_TEXT,
        &json!({ "sketchIndex": sk0, "entityId": txt.entity_id, "text": "PART-B", "font": "mono", "height": "0.8" }),
    );
    assert_eq!(edited.style.content, "PART-B");
    let font: SetTextFontResult = call_ok(
        &host,
        METHOD_SKETCH_SET_TEXT_FONT,
        &json!({ "sketchIndex": sk0, "entityId": txt.entity_id, "family": "DejaVu Sans" }),
    );
    assert_eq!(font.family, "DejaVu Sans");

    let sp: AddSketchEntityResult = call_ok(
        &host,
        METHOD_SKETCH_ADD_ENTITY,
        &json!({ "sketchIndex": sk0, "kind": "spline", "points": [[0.0, 0.0], [1.0, 1.0], [2.0, 0.0]] }),
    );
    let handle: SplineHandleInfo = call_ok(
        &host,
        METHOD_SKETCH_SET_SPLINE_HANDLE,
        &json!({ "sketchIndex": sk0, "spline": sp.entity_id, "fitPointIndex": 0, "active": true, "weight": 1.5, "tangent": [1.0, 0.0] }),
    );
    assert_eq!(handle.handle_id, sp.entity_id);
}

#[test]
fn wave8d7_workspace_host_mass_properties_and_parity_floor() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SystemGuidSource;
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");
    let supported = WorkspaceHost::<MemoryDocumentFiles>::supported_methods();
    assert!(
        supported.len() >= 675,
        "expected >= 675 supported methods, got {}",
        supported.len()
    );

    let (sk0, _) = open_part_with_rectangle(&host);
    let _: FeatureInfo = call_ok(
        &host,
        METHOD_FEATURES_ADD,
        &json!({ "kind": "extrude", "args": { "sketchIndex": sk0, "distance": "10 mm" } }),
    );
    let mass: MassPropertiesResult = call_ok(
        &host,
        METHOD_ANALYSIS_MASS_PROPERTIES,
        &json!({ "densityGCm3": 2.7, "accuracy": "high" }),
    );
    assert!(mass.volume_mm3 > 400.0 && mass.mass_g > 1.0);
    let health: ModelHealthResult = call_ok(&host, METHOD_ANALYSIS_MODEL_HEALTH, &json!({}));
    assert_eq!(health.overall, "ok");
}
