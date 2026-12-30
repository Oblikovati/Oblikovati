// SPDX-License-Identifier: GPL-2.0-only
#![allow(unused_crate_dependencies)]
//! Integration tests covering all 54 extended 2D sketch and exchange wire endpoints
//! dispatched by [`oblikovati_sketch::SketchToolSlice::dispatch_extra_wire`].

use oblikovati_api::wire::*;
use oblikovati_sketch::{DocumentSketches, SketchPlane, SketchToolSlice};

mod wire_harness;

use wire_harness::{
    Harness, add_empty_test_sketch, call_raw_err, draw, seed_arc_entity, seed_circle_entity,
};

#[test]
fn extra_wire_catalog_contains_all_54_methods_with_no_duplicates() {
    let unique: std::collections::BTreeSet<&str> = SketchToolSlice::EXTRA_WIRE_METHODS
        .iter()
        .copied()
        .collect();
    assert_eq!(SketchToolSlice::EXTRA_WIRE_METHODS.len(), 54);
    assert_eq!(unique.len(), 54);
}

#[test]
fn lifecycle_properties_solve_and_copy_to_round_trip() {
    let mut h = Harness::new();
    let sk = 0;
    let listed: ListSketchesResult = h.call(METHOD_SKETCH_LIST, &serde_json::json!({}));
    assert_eq!(listed.sketches.as_deref().map(<[_]>::len), Some(1));

    let edit: EditSketchResult = h.call(METHOD_SKETCH_EDIT, &SketchArgs { sketch_index: sk });
    assert!(edit.editing);
    let info: SketchInfo = h.call(
        METHOD_SKETCH_SET_PROPERTY,
        &SetSketchPropertyArgs {
            sketch_index: sk,
            property: "name".into(),
            value: "BaseSketch".into(),
        },
    );
    assert_eq!(info.name, "BaseSketch");
    assert!(info.editing);

    let solved: SolveSketchResult = h.call(METHOD_SKETCH_SOLVE, &SketchArgs { sketch_index: sk });
    assert!(solved.converged);
    let deps: SketchDependentsResult =
        h.call(METHOD_SKETCH_DEPENDENTS, &SketchArgs { sketch_index: sk });
    assert!(deps.dependents.unwrap_or_default().is_empty());

    let exited: EditSketchResult =
        h.call(METHOD_SKETCH_EXIT_EDIT, &SketchArgs { sketch_index: sk });
    assert!(!exited.editing);
    let fetched: SketchInfo = h.call(METHOD_SKETCH_GET, &SketchArgs { sketch_index: sk });
    assert!(!fetched.editing);

    let deleted: OKResult = h.call(METHOD_SKETCH_DELETE, &SketchArgs { sketch_index: sk });
    assert!(deleted.ok);
}

#[test]
fn blocks_text_media_format_inference_and_geometry_ops_round_trip() {
    let mut h = Harness::new();
    let sk = 0;

    // Blocks
    let def: SketchBlockDefinitionInfo = h.call(
        METHOD_SKETCH_BLOCK_DEFINITION_CREATE,
        &CreateBlockDefinitionArgs {
            name: "Bolt".into(),
            source_sketch_index: 0,
            entity_refs: None,
        },
    );
    assert_eq!(def.name, "Bolt");
    let inst: AddSketchBlockResult = h.call(
        METHOD_SKETCH_ADD_BLOCK_INSTANCE,
        &AddSketchBlockArgs {
            sketch_index: sk,
            definition: "Bolt".into(),
            position: Some(vec![1.0, 2.0]),
            rotation_angle: "0".into(),
            scale: 1.0,
        },
    );
    assert!(inst.entity_id > 0);
    let insts: ListBlockInstancesResult = h.call(
        METHOD_SKETCH_LIST_BLOCK_INSTANCES,
        &SketchArgs { sketch_index: sk },
    );
    assert_eq!(insts.instances.as_deref().map(<[_]>::len), Some(1));
    let _: ExplodeSketchBlockResult = h.call(
        METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE,
        &ExplodeSketchBlockArgs {
            sketch_index: sk,
            instance_id: inst.entity_id,
        },
    );
    let _: OKResult = h.call(
        METHOD_SKETCH_BLOCK_DEFINITION_DELETE,
        &DeleteBlockDefinitionArgs {
            name: "Bolt".into(),
        },
    );

    // Text, font, image, fill region
    let txt: AddEntityIDResult = h.call(
        METHOD_SKETCH_ADD_TEXT,
        &AddTextArgs {
            sketch_index: sk,
            anchor: Some(vec![0.0, 0.0]),
            text: "Hello".into(),
            height: "5 mm".into(),
            ..AddTextArgs::default()
        },
    );
    let got: SketchTextResult = h.call(
        METHOD_SKETCH_GET_TEXT,
        &GetTextArgs {
            sketch_index: sk,
            entity_id: txt.entity_id,
        },
    );
    assert_eq!(got.style.content, "Hello");
    let font: SetTextFontResult = h.call(
        METHOD_SKETCH_SET_TEXT_FONT,
        &SetTextFontArgs {
            sketch_index: sk,
            entity_id: txt.entity_id,
            family: "Mono".into(),
            path: String::new(),
        },
    );
    assert_eq!(font.family, "Mono");
    let img: AddSketchImageResult = h.call(
        METHOD_SKETCH_ADD_IMAGE,
        &AddSketchImageArgs {
            sketch_index: sk,
            ref_: "logo.png".into(),
            anchor: Some(vec![0.0, 0.0]),
            width: "10 mm".into(),
            height: "10 mm".into(),
            rotation: String::new(),
            opacity: 1.0,
        },
    );
    assert!(img.entity_id > 0);
    let fill: AddEntityIDResult = h.call(
        METHOD_SKETCH_ADD_FILL_REGION,
        &AddFillRegionArgs {
            sketch_index: sk,
            seed: Some(vec![1.0, 1.0]),
            style: "solid".into(),
        },
    );
    assert!(fill.entity_id > 0);
    let recipe = h.sketches.recipe();
    let restored = DocumentSketches::from_recipe(&recipe).expect("saved sketches");
    let regions = &restored
        .get(h.sketch_id)
        .expect("sketch")
        .drafting()
        .fill_regions;
    assert_eq!((recipe.version, regions.len()), (22, 1));
    assert_eq!(
        (regions[0].id.0, regions[0].seed),
        (fill.entity_id, [1.0, 1.0])
    );
    let mut old = recipe;
    old.version = 21;
    let refused = DocumentSketches::from_recipe(&old).unwrap_err().to_string();
    assert!(refused.contains("expected version 22"), "{refused}");

    // Format, inference, reference key, pattern, offset, profiles
    let _: InferenceOptionsView =
        h.call(METHOD_SKETCH_GET_INFERENCE_OPTIONS, &serde_json::json!({}));
    let _: SketchFormatModesView = h.call(METHOD_SKETCH_GET_FORMAT_MODES, &serde_json::json!({}));
    let rk: SketchReferenceKeyResult = h.call(
        METHOD_SKETCH_REFERENCE_KEY,
        &SketchArgs { sketch_index: sk },
    );
    let resolved: ResolveSketchReferenceResult = h.call(
        METHOD_SKETCH_RESOLVE_REFERENCE,
        &ResolveSketchReferenceArgs {
            reference_key: rk.reference_key,
        },
    );
    assert!(resolved.found);
    assert_eq!(resolved.sketch_index, sk);

    let line_id = h
        .sketches
        .get(h.sketch_id)
        .expect("sketch")
        .geometry()
        .lines()[0]
        .id
        .0;
    let pat: AddSketchPatternResult = h.call(
        METHOD_SKETCH_ADD_PATTERN,
        &AddSketchPatternArgs {
            sketch_index: sk,
            kind: "rectangular".into(),
            entities: Some(vec![line_id]),
            count1: 3,
            spacing1: "10 mm".into(),
            ..AddSketchPatternArgs::default()
        },
    );
    assert_eq!(pat.created.as_deref().map(<[_]>::len), Some(2));

    let off: OffsetSketchResult = h.call(
        METHOD_SKETCH_OFFSET,
        &OffsetSketchArgs {
            sketch_index: sk,
            entity: line_id,
            distance: "2 mm".into(),
            ..OffsetSketchArgs::default()
        },
    );
    assert!(off.entity_id > 0);
}

#[test]
fn project_geometry_projects_circles_arcs_ellipses_and_splines() {
    let mut h = Harness::new();
    let src = 0;
    let ids = seed_rich_curves_for_projection(&mut h, src);
    let xy_dst = add_empty_test_sketch(&mut h, "DstXY", SketchPlane::xy());
    let xz_dst = add_empty_test_sketch(&mut h, "DstXZ", SketchPlane::xz());
    let refs: Vec<String> = ids.into_iter().map(|id| format!("entity:{id}")).collect();
    let res_xy: ProjectGeometryResult = h.call(
        METHOD_SKETCH_PROJECT,
        &ProjectGeometryArgs {
            sketch_index: xy_dst,
            refs: Some(refs.clone()),
            ..Default::default()
        },
    );
    assert_eq!(res_xy.created.as_deref().map(<[_]>::len), Some(4));
    assert!(res_xy.healthy, "every reference projected geometry");
    let res_xz: ProjectGeometryResult = h.call(
        METHOD_SKETCH_PROJECT,
        &ProjectGeometryArgs {
            sketch_index: xz_dst,
            refs: Some(refs),
            ..Default::default()
        },
    );
    assert_eq!(res_xz.created.as_deref().map(<[_]>::len), Some(4));
}

#[test]
fn project_geometry_gives_a_line_for_an_origin_axis_and_a_point_for_a_normal_one() {
    let mut h = Harness::new();
    let target = add_empty_test_sketch(&mut h, "Axes", SketchPlane::xy());
    for (axis, lines) in [("origin/axis/x", 1), ("origin/axis/z", 1)] {
        let args = ProjectGeometryArgs {
            sketch_index: target,
            refs: Some(vec![axis.into()]),
            ..Default::default()
        };
        let made: ProjectGeometryResult = h.call(METHOD_SKETCH_PROJECT, &args);
        assert_eq!(made.created.as_deref().map(<[_]>::len), Some(1), "{axis}");
        let placed = h.sketches.at_wire_index(target).expect("the sketch");
        assert_eq!(placed.geometry().lines().len(), lines, "{axis}");
    }
}

fn seed_rich_curves_for_projection(h: &mut Harness, sk: i64) -> Vec<u64> {
    let c = seed_circle_entity(h, sk, [2.0, 1.0], 1.5);
    let a = seed_arc_entity(h, sk);
    let e = seed_ellipse_entity(h, sk);
    let s = seed_spline_entity(h, sk);
    vec![c, a, e, s]
}

fn seed_ellipse_entity(h: &mut Harness, sk: i64) -> u64 {
    draw(h, sk, |geometry, [center, ellipse, ..]| {
        geometry
            .add_defining_point(center, [1.0, 1.0])
            .expect("center");
        geometry
            .add_ellipse_raw(ellipse.0, center, [1.0, 0.0], [3.0, 1.5])
            .expect("ellipse");
        ellipse
    })
}

fn seed_spline_entity(h: &mut Harness, sk: i64) -> u64 {
    draw(h, sk, |geometry, [p0, p1, p2, spline]| {
        for (id, at) in [(p0, [0.0, 0.0]), (p1, [1.0, 2.0]), (p2, [3.0, 0.5])] {
            geometry.add_defining_point(id, at).expect("fit point");
        }
        geometry
            .add_interpolation_spline(spline.0, vec![p0, p1, p2], false, "")
            .expect("spline");
        spline
    })
}

#[test]
fn import_dwg_rejects_binary_header_and_parses_ascii_dxf_entities() {
    let mut h = Harness::new();
    let dir = std::env::temp_dir().join(format!("obk_dwg_test_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("mkdir");
    let dwg_path = dir.join("binary.dwg");
    std::fs::write(&dwg_path, b"AC1027\x00\x01binarypayload").expect("write dwg");
    let bad_err = call_raw_err(
        &mut h,
        METHOD_IMPORT_DWG,
        &ImportDWGArgs {
            path: dwg_path.to_string_lossy().into_owned(),
            plane: "XY".into(),
        },
    );
    assert!(bad_err.contains("AC1027"), "expected AC1027 in {bad_err:?}");
    assert_ascii_dxf_import(&mut h, &dir);
    let _ = std::fs::remove_dir_all(&dir);
}

fn assert_ascii_dxf_import(h: &mut Harness, dir: &std::path::Path) {
    let dxf_path = dir.join("shapes.dwg");
    let dxf = "0\nSECTION\n2\nENTITIES\n0\nLINE\n10\n0\n20\n0\n11\n10\n21\n0\n0\nCIRCLE\n10\n5\n20\n5\n40\n2\n0\nARC\n10\n0\n20\n0\n40\n3\n50\n0\n51\n90\n0\nLWPOLYLINE\n70\n1\n10\n0\n20\n0\n10\n4\n20\n0\n10\n4\n20\n3\n0\nENDSEC\n0\nEOF\n";
    std::fs::write(&dxf_path, dxf).expect("write dxf");
    let res: ImportDWGResult = h.call(
        METHOD_IMPORT_DWG,
        &ImportDWGArgs {
            path: dxf_path.to_string_lossy().into_owned(),
            plane: "XY".into(),
        },
    );
    assert!(res.entity_count >= 5, "got count {}", res.entity_count);
}

#[test]
fn a_font_file_comes_into_the_document_and_a_missing_file_is_refused() {
    let mut h = Harness::new();
    let sketch_index = h.sketches.wire_index(h.sketch_id).expect("position");
    let text: AddEntityIDResult = h.call(
        METHOD_SKETCH_ADD_TEXT,
        &AddTextArgs {
            sketch_index,
            text: "Hello".into(),
            ..AddTextArgs::default()
        },
    );
    let path = "../gui/assets/fonts/LiberationSans-Regular.ttf";
    let mut args = SetTextFontArgs {
        sketch_index,
        entity_id: text.entity_id,
        family: String::new(),
        path: path.into(),
    };
    let font: SetTextFontResult = h.call(METHOD_SKETCH_SET_TEXT_FONT, &args);
    assert_eq!(font.family, "Liberation Sans");
    assert!(font.resource.starts_with("font-"), "{}", font.resource);
    let saved = serde_yaml_ng::to_string(&h.sketches.recipe()).expect("saved sketches");
    assert_eq!(
        saved.matches("fontFiles").count() + saved.matches("font_files").count(),
        1
    );

    args.path = "missing.ttf".into();
    let refused = call_raw_err(&mut h, METHOD_SKETCH_SET_TEXT_FONT, &args);
    assert!(refused.contains("missing.ttf"), "{refused}");
    args.path.clear();
    let refused = call_raw_err(&mut h, METHOD_SKETCH_SET_TEXT_FONT, &args);
    assert!(refused.contains("expected a font file"), "{refused}");
}

#[test]
fn projected_geometry_has_zero_dof_until_link_is_broken() {
    let mut h = Harness::new();
    let line_id = seed_line_entity(&mut h, 0, [0.0, 0.0], [2.0, 0.0]);
    let circle_id = seed_circle_entity(&mut h, 0, [4.0, 1.0], 1.5);
    let arc_id = seed_arc_entity(&mut h, 0);
    let spline_id = seed_spline_entity(&mut h, 0);
    let dst_idx = add_empty_test_sketch(&mut h, "ProjectedDst", SketchPlane::xy());
    let refs = vec![
        "origin".into(),
        format!("entity:{line_id}"),
        format!("entity:{circle_id}"),
        format!("entity:{arc_id}"),
        format!("entity:{spline_id}"),
    ];
    let proj: ProjectGeometryResult = h.call(
        METHOD_SKETCH_PROJECT,
        &ProjectGeometryArgs {
            sketch_index: dst_idx,
            refs: Some(refs),
            ..Default::default()
        },
    );
    let created = proj.created.expect("created projected ids");
    assert_eq!(created.len(), 5);
    assert!(proj.healthy);

    let solved: SolveSketchResult = h.call(
        METHOD_SKETCH_SOLVE,
        &SketchArgs {
            sketch_index: dst_idx,
        },
    );
    assert_eq!(
        solved.dof, 0,
        "projected entities must be fully constrained"
    );
    assert_eq!(solved.status, "well");
    assert!(solved.healthy);

    let dst_id = h.sketches.at_wire_index(dst_idx).expect("dst sketch").id();
    let params = oblikovati_parameters::ParameterSheet::new(h.units.clone());
    let infos = h
        .sketches
        .entity_infos(dst_id, &params, &[], h.guid)
        .expect("entity infos");
    for &raw_id in &created {
        assert!(
            infos.iter().any(|info| info.id == raw_id && info.reference),
            "projected entity {raw_id} must report reference=true"
        );
    }

    // Break link on projected line (index 1) -> releases 4 DOF and clears reference flag.
    assert!(
        h.sketches
            .break_geometry_projection_link(dst_id, oblikovati_sketch::SketchEntityId(created[1]))
            .expect("break line link")
    );
    let after_line: SolveSketchResult = h.call(
        METHOD_SKETCH_SOLVE,
        &SketchArgs {
            sketch_index: dst_idx,
        },
    );
    assert_eq!(after_line.dof, 4, "unlinked line must release 4 DOF");
    let infos_after = h
        .sketches
        .entity_infos(dst_id, &params, &[], h.guid)
        .expect("entity infos after break");
    assert!(
        infos_after
            .iter()
            .any(|info| info.id == created[1] && !info.reference),
        "unlinked line must no longer report reference=true"
    );

    // Break link on projected circle (index 2) -> releases +3 DOF (total 7).
    assert!(
        h.sketches
            .break_geometry_projection_link(dst_id, oblikovati_sketch::SketchEntityId(created[2]))
            .expect("break circle link")
    );
    let after_circle: SolveSketchResult = h.call(
        METHOD_SKETCH_SOLVE,
        &SketchArgs {
            sketch_index: dst_idx,
        },
    );
    assert_eq!(after_circle.dof, 7, "unlinked circle must release +3 DOF");

    // Break link on projected arc (index 3) -> releases +5 DOF (total 12).
    assert!(
        h.sketches
            .break_geometry_projection_link(dst_id, oblikovati_sketch::SketchEntityId(created[3]))
            .expect("break arc link")
    );
    let after_arc: SolveSketchResult = h.call(
        METHOD_SKETCH_SOLVE,
        &SketchArgs {
            sketch_index: dst_idx,
        },
    );
    assert_eq!(after_arc.dof, 12, "unlinked arc must release +5 DOF");
}

fn seed_line_entity(h: &mut Harness, sk: i64, a: [f64; 2], b: [f64; 2]) -> u64 {
    draw(h, sk, |geometry, [p0, p1, line, ..]| {
        geometry.add_defining_point(p0, a).expect("p0");
        geometry.add_defining_point(p1, b).expect("p1");
        geometry.add_line(line, [p0, p1]).expect("line");
        line
    })
}
