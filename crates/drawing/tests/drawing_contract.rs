// SPDX-License-Identifier: GPL-2.0-only
//! Contract integration tests for `oblikovati-drawing` including D3 complex-part HLR regression (T08 #4271).

use oblikovati_api::wire::{ExecuteCommandArgs, SearchCommandsArgs, SubmitCommandLineArgs};
use oblikovati_assembly::{
    AssemblyDocument, AssemblyEvaluationService, ComponentSnapshot, LoadMode, OccurrenceTransform,
};
use oblikovati_command_core::{
    CommandCatalog, CommandLine, CommandSlice, FeatureSlice, Surface, ToolInput, ToolStepOutcome,
};
use oblikovati_drawing::{
    AnnotationKind, DrawingCommandKind, DrawingDocument, DrawingProjectionService,
    DrawingViewRecipe, SheetFormat, SheetSize, ViewKind, ViewOrientation, ViewStyle,
    dispatch_drawing_wire, drawing_command_slice, drawing_wire_methods, register_drawing_commands,
};
use oblikovati_foundation::{BodyKey, Document, DocumentId, DocumentKind, EdgeKey, Vec3};
use oblikovati_part::{
    BooleanOp, ChamferRecipe, ExtrudeRecipe, FilletRecipe, HoleRecipe, PartDocument,
    PartEvaluationService, PartFeaturePayload, RevolveRecipe, ShellRecipe,
};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

/// Explicit D3 regression test from T08 (#4271):
/// Healthy exact Martensite HLR Base View projection of a `PartDocument` containing
/// Extrude + Revolve + Fillet + Chamfer + Hole + Shell!
#[test]
fn d3_regression_base_view_projects_extrude_revolve_fillet_chamfer_hole_shell_part() {
    let part_id = DocumentId::try_new(77).unwrap();
    let mut part = PartDocument::new(part_id, "ComplexBracket");

    part.add_feature(
        Some("BaseBlock".into()),
        PartFeaturePayload::Extrude(ExtrudeRecipe {
            sketch_id: None,
            profile_index: 0,
            distance_cm: 2.5,
            taper_deg: 0.0,
            symmetric: false,
            operation: BooleanOp::NewSolid,
        }),
        BTreeSet::new(),
    )
    .unwrap();
    part.add_feature(
        Some("RevolvedBoss".into()),
        PartFeaturePayload::Revolve(RevolveRecipe {
            sketch_id: None,
            profile_index: 0,
            axis_ref: "origin/axis/z".into(),
            angle_deg: 360.0,
            radius_cm: 0.7,
            height_cm: 2.5,
            operation: BooleanOp::NewSolid,
        }),
        BTreeSet::new(),
    )
    .unwrap();
    part.add_feature(
        Some("EdgeFillet".into()),
        PartFeaturePayload::Fillet(FilletRecipe {
            target_body: None,
            edges: vec![EdgeKey::parse("body/f1/e0").unwrap()],
            radius_cm: 0.15,
        }),
        BTreeSet::new(),
    )
    .unwrap();
    part.add_feature(
        Some("EdgeChamfer".into()),
        PartFeaturePayload::Chamfer(ChamferRecipe {
            target_body: Some(BodyKey::parse("body/f2").unwrap()),
            edges: vec![],
            distance_cm: 0.1,
        }),
        BTreeSet::new(),
    )
    .unwrap();
    part.add_feature(
        Some("ThruHole".into()),
        PartFeaturePayload::Hole(HoleRecipe {
            target_body: None,
            center: Vec3::new(2.0, 1.5, 0.0),
            diameter_cm: 0.5,
            depth_cm: 2.5,
            through_all: true,
        }),
        BTreeSet::new(),
    )
    .unwrap();
    part.add_feature(
        Some("ShellCavity".into()),
        PartFeaturePayload::Shell(ShellRecipe {
            target_body: None,
            removed_faces: vec![],
            thickness_cm: 0.25,
        }),
        BTreeSet::new(),
    )
    .unwrap();

    let mut part_svc = PartEvaluationService::new();
    let eval_part = part_svc.evaluate(&mut part);
    assert!(
        eval_part.is_healthy(),
        "part health = {:?}",
        eval_part.health
    );
    assert!(eval_part.bodies.len() >= 2);

    let mut dwg = DrawingDocument::new(DocumentId::try_new(88).unwrap(), "BracketDwg");
    assert_eq!(dwg.kind(), DocumentKind::Drawing);
    let view_id = dwg
        .add_view(
            1,
            DrawingViewRecipe {
                id: 0,
                name: "FrontBase".into(),
                kind: ViewKind::Base,
                source_doc_id: part_id,
                parent_view_id: None,
                orientation: ViewOrientation::IsoTopRight,
                style: ViewStyle::HiddenLine,
                scale: 1.0,
                origin_mm: [200.0, 150.0],
                section_depth_cm: None,
                detail_radius_mm: None,
            },
        )
        .unwrap();

    let mut proj_svc = DrawingProjectionService::new();
    let view_recipe = dwg.find_view(view_id).unwrap().clone();
    let projected = proj_svc.project_part(&view_recipe, &eval_part).unwrap();
    assert!(
        projected.visible_segments.len() >= 12,
        "expected rich HLR projection of complex part, got {} visible segments",
        projected.visible_segments.len()
    );
    assert!(
        !projected.hidden_segments.is_empty(),
        "expected hidden lines in HiddenLine style"
    );
    assert!(projected.bounds_mm.1[0] > projected.bounds_mm.0[0]);
    assert!(projected.bounds_mm.1[1] > projected.bounds_mm.0[1]);

    // Also project an Assembly containing this complex part!
    let mut snaps = BTreeMap::new();
    snaps.insert(part_id, ComponentSnapshot::Part(eval_part));
    let mut asm = AssemblyDocument::new(DocumentId::try_new(99).unwrap(), "ComplexAsm");
    asm.place_occurrence(
        Some("Bracket1".into()),
        part_id,
        "Bracket.opd",
        OccurrenceTransform::default(),
        Some(LoadMode::Full),
    )
    .unwrap();
    asm.place_occurrence(
        Some("Bracket2".into()),
        part_id,
        "Bracket.opd",
        OccurrenceTransform {
            translation_cm: Vec3::new(6.0, 0.0, 0.0),
            rotation_deg: Vec3::ZERO,
        },
        Some(LoadMode::Full),
    )
    .unwrap();
    let mut asm_svc = AssemblyEvaluationService::new();
    let eval_asm = asm_svc.evaluate(&asm, &snaps);
    assert!(eval_asm.is_healthy());
    let asm_proj = proj_svc.project_assembly(&view_recipe, &eval_asm).unwrap();
    assert!(asm_proj.visible_segments.len() >= projected.visible_segments.len());
}

#[test]
fn drawing_slices_wire_annotations_and_opd_round_trip() {
    let mut catalog = CommandCatalog::new();
    let mut cmdline = CommandLine::new(32);
    register_drawing_commands(&mut catalog).unwrap();

    for &kind in DrawingCommandKind::ALL {
        let slice = drawing_command_slice(kind);
        let desc = slice.command_descriptor();
        assert!(slice.supports_browser_edit());
        assert_eq!(slice.recipe_section_key(), "drawing");
        assert!(matches!(slice.bindable_operations(), Surface::Provided(_)));
        assert!(matches!(slice.command_bar_grammar(), Surface::Provided(_)));
        assert!(matches!(slice.ui_panel_spec(), Surface::Provided(_)));
        assert!(matches!(slice.wire_handler(), Surface::Provided(_)));

        let found = catalog.handle_ui_search(&SearchCommandsArgs {
            query: desc.alias.clone(),
        });
        assert!(
            found
                .commands
                .as_deref()
                .unwrap_or(&[])
                .iter()
                .any(|c| c.id == desc.id)
        );
        let exec = catalog
            .handle_commands_execute(&ExecuteCommandArgs {
                id: desc.id.clone(),
            })
            .unwrap();
        assert_eq!(exec.command_id, desc.id);
        let submitted = cmdline.submit(
            &SubmitCommandLineArgs {
                line: desc.alias.clone(),
            },
            &catalog,
        );
        assert!(submitted.error.is_empty());

        let Surface::Provided(mut tool) = slice.start_tool() else {
            panic!("missing tool");
        };
        assert!(matches!(
            tool.apply_input(ToolInput::Confirm).unwrap(),
            ToolStepOutcome::Commit { .. }
        ));
    }

    let part_id = DocumentId::try_new(1).unwrap();
    let mut part = PartDocument::new(part_id, "Plate");
    part.add_feature(
        None,
        PartFeaturePayload::Extrude(ExtrudeRecipe {
            sketch_id: None,
            profile_index: 0,
            distance_cm: 1.5,
            taper_deg: 0.0,
            symmetric: false,
            operation: BooleanOp::NewSolid,
        }),
        BTreeSet::new(),
    )
    .unwrap();
    let mut pe = PartEvaluationService::new();
    let mut snaps = BTreeMap::new();
    snaps.insert(part_id, ComponentSnapshot::Part(pe.evaluate(&mut part)));

    let mut dwg = DrawingDocument::new(DocumentId::try_new(2).unwrap(), "SheetSet");
    let mut proj = DrawingProjectionService::new();
    assert!(drawing_wire_methods().contains(&"drawing.addBaseView"));

    let s2 = dispatch_drawing_wire(
        &mut dwg,
        &mut proj,
        &snaps,
        "drawing.addSheet",
        &json!({ "name": "Details", "size": "A2" }),
    )
    .unwrap();
    let s2_id = s2["id"].as_u64().unwrap();
    dispatch_drawing_wire(
        &mut dwg,
        &mut proj,
        &snaps,
        "drawing.setTitleBlock",
        &json!({ "sheet_id": s2_id, "title": "Plate Detail", "revision": "B" }),
    )
    .unwrap();
    dispatch_drawing_wire(
        &mut dwg,
        &mut proj,
        &snaps,
        "drawing.setStyle",
        &json!({ "standard": "ASME", "text_height_mm": 4.0 }),
    )
    .unwrap();
    let v_base = dispatch_drawing_wire(
        &mut dwg,
        &mut proj,
        &snaps,
        "drawing.addBaseView",
        &json!({ "sheet_id": s2_id, "source_doc_id": 1, "orientation": "front", "scale": 1.0 }),
    )
    .unwrap();
    let base_id = v_base["id"].as_u64().unwrap();
    dispatch_drawing_wire(
        &mut dwg,
        &mut proj,
        &snaps,
        "drawing.addProjectedView",
        &json!({ "sheet_id": s2_id, "source_doc_id": 1, "parent_view_id": base_id, "orientation": "top" }),
    )
    .unwrap();
    dispatch_drawing_wire(
        &mut dwg,
        &mut proj,
        &snaps,
        "drawing.addSectionView",
        &json!({ "sheet_id": s2_id, "source_doc_id": 1, "parent_view_id": base_id, "section_depth_cm": 0.5 }),
    )
    .unwrap();
    dispatch_drawing_wire(
        &mut dwg,
        &mut proj,
        &snaps,
        "drawing.addDetailView",
        &json!({ "sheet_id": s2_id, "source_doc_id": 1, "parent_view_id": base_id, "detail_radius_mm": 25.0, "scale": 2.0 }),
    )
    .unwrap();

    for ann_kind in [
        "note",
        "centerline",
        "dimension",
        "gdt",
        "surface_texture",
        "revision_cloud",
        "parts_list",
    ] {
        dispatch_drawing_wire(
            &mut dwg,
            &mut proj,
            &snaps,
            "drawing.addAnnotation",
            &json!({ "sheet_id": s2_id, "kind": ann_kind, "position_mm": [80.0, 60.0] }),
        )
        .unwrap();
    }

    let proj_res = dispatch_drawing_wire(
        &mut dwg,
        &mut proj,
        &snaps,
        "drawing.projectView",
        &json!({ "view_id": base_id }),
    )
    .unwrap();
    assert!(proj_res["visible_count"].as_u64().unwrap() > 0);
    let listed = dispatch_drawing_wire(
        &mut dwg,
        &mut proj,
        &snaps,
        "drawing.listSheets",
        &json!({}),
    )
    .unwrap();
    assert_eq!(listed["sheets"].as_array().unwrap().len(), 2);

    // .opd round-trip preserves sheets, views, annotations, title blocks, and styles.
    dwg.add_sheet(
        Some("Custom".into()),
        SheetFormat {
            size: SheetSize::Custom {
                width_mm: 500.0,
                height_mm: 300.0,
            },
            ..SheetFormat::default()
        },
    );
    dwg.add_annotation(
        1,
        [10.0, 10.0],
        AnnotationKind::Note {
            text: "CHECK".into(),
        },
    )
    .unwrap();
    let raw = dwg.encode_package().unwrap();
    let restored = DrawingDocument::decode_package(DocumentId::try_new(2).unwrap(), &raw).unwrap();
    assert_eq!(restored.sheets().len(), 3);
    assert_eq!(restored.styles().standard, "ASME");
    assert_eq!(restored.sheet(s2_id).unwrap().annotations.len(), 7);
}
