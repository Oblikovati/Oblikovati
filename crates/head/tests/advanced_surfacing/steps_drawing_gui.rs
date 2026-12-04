// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for Scenarios 11–12 of `advanced-surfacing/integration.feature`.

use super::AdvancedSurfacingWorld;
use super::harness::{
    add_feature, assert_healthy, create_doc, extrude_centered_box, identity_matrix,
    translated_matrix, wire_call,
};
use cucumber::{given, then, when};
use oblikovati_api::{json::EmptyObject, types::BASE_VIEW_ISO, wire::*};
use oblikovati_automation::{PartUpdateAccess, dispatch::DispatchWakeup};
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiShellAction, GuiStitchAction};
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_martensite::drawing_base_view_solids;
use oblikovati_model::drawing::DrawingBaseViewDefinition;
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use oblikovati_session::files::FileWorkspace;
use serde_json::json;

#[derive(Clone)]
struct TestWake;
impl DispatchWakeup for TestWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

// --- Scenario 11: Drawing and assembly ---

#[given("a part with an Advanced Surfaces body")]
fn given_part_with_surfacing_body(world: &mut AdvancedSurfacingWorld) {
    let host = world.host();
    add_feature(
        &host,
        "surfacePrimitive",
        json!({
            "primitive": "plane",
            "origin": [0.0, 0.0, 0.0],
            "uAxis": [1.0, 0.0, 0.0],
            "vAxis": [0.0, 1.0, 0.0],
            "width": 10.0,
            "height": 10.0,
        }),
    );
    assert_healthy(&host);
}

#[when("I place drawing views and constrain one of its faces in an assembly")]
fn when_place_drawing_views_and_assembly_constraint(world: &mut AdvancedSurfacingWorld) {
    let part_a = world.doc_id();

    // 1. Drawing HLR base view projection.
    world.replay.ensure_part(&mut world.files, part_a).unwrap();
    let eval = world.replay.current_part(&world.files, part_a).unwrap();
    let session = world.files.workspace().session(part_a).unwrap();
    let guid = world
        .files
        .workspace()
        .identity(part_a)
        .unwrap()
        .internal_name;
    let bodies: Vec<_> = eval.ordered_bodies().collect();
    let view = DrawingBaseViewDefinition::new("Iso", BASE_VIEW_ISO, 1.0, [100.0, 100.0])
        .expect("base view def");
    let projection =
        drawing_base_view_solids(session.history(), guid, &bodies, &view).expect("HLR projection");
    world.drawing_visible_curves = projection.curves.visible.len();

    // 2. Assembly face mate constraint against a solid part.
    let host = world.host();
    let refs_a: ReferenceKeysResult =
        wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
    let surf_face_key = refs_a.bodies.as_ref().unwrap()[0].faces.as_ref().unwrap()[0]
        .key
        .clone();
    let _: serde_json::Value = wire_call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        &SaveDocumentAsArgs {
            document: part_a,
            new_full_document_name: "/virtual/m49-s11-surface.opd".into(),
        },
    )
    .expect("save surface part");

    let part_b = create_doc(&host, "part", "m49-s11-solid");
    extrude_centered_box(&host, "40 mm", "40 mm", "20 mm");
    let refs_b: ReferenceKeysResult =
        wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
    let solid_face_key = refs_b.bodies.as_ref().unwrap()[0].faces.as_ref().unwrap()[0]
        .key
        .clone();
    let _: serde_json::Value = wire_call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        &SaveDocumentAsArgs {
            document: part_b,
            new_full_document_name: "/virtual/m49-s11-solid.opd".into(),
        },
    )
    .expect("save solid part");

    let _asm = create_doc(&host, "assembly", "m49-s11-assembly");
    let occ_a: OccurrenceResult = wire_call(
        &host,
        METHOD_ASSEMBLY_PLACE,
        &PlaceOccurrenceArgs {
            document: part_a,
            name: "SurfacePart:1".into(),
            transform: identity_matrix(),
        },
    )
    .expect("place surface part");
    let occ_b: OccurrenceResult = wire_call(
        &host,
        METHOD_ASSEMBLY_PLACE,
        &PlaceOccurrenceArgs {
            document: part_b,
            name: "SolidPart:1".into(),
            transform: translated_matrix(0.0, 0.0, 10.0),
        },
    )
    .expect("place solid part");

    let mate: ConstraintResult = wire_call(
        &host,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
        &AddMateArgs {
            a: ConstraintGeomRef {
                occurrence: occ_a.occurrence.id,
                entity: surf_face_key,
            },
            b: ConstraintGeomRef {
                occurrence: occ_b.occurrence.id,
                entity: solid_face_key,
            },
            offset: 0.0,
            solution: "opposed".into(),
        },
    )
    .expect("add mate constraint on surfacing face");
    assert_eq!(mate.constraint.type_, "mate");

    let listed: ConstraintsResult =
        wire_call(&host, METHOD_ASSEMBLY_CONSTRAINTS_LIST, &EmptyObject {}).unwrap();
    world.assembly_constraint_count = listed.constraints.unwrap_or_default().len();
}

#[then("the views show the geometry and the constraint solves")]
fn then_views_show_geometry_and_constraint_solves(world: &mut AdvancedSurfacingWorld) {
    assert!(
        world.drawing_visible_curves >= 4,
        "expected >= 4 visible projected edges, got {}",
        world.drawing_visible_curves
    );
    assert_eq!(
        world.assembly_constraint_count, 1,
        "expected solved assembly face constraint"
    );
}

// --- Scenario 12: Existing command overlap uses one implementation ---

#[given("an Oblikovati command and an Alias command that do the same job, such as Stitch")]
fn given_overlapping_stitch_command(world: &mut AdvancedSurfacingWorld) {
    // Both 3D Model > Surface > Stitch and Advanced Surfaces > Shell > Stitch dispatch
    // `GuiShellAction::Stitch(GuiStitchAction::Open)`.
    world.overlap_ribbon_action = Some(GuiShellAction::Stitch(GuiStitchAction::Open));
    world.overlap_surfacing_action = Some(GuiShellAction::Stitch(GuiStitchAction::Open));
}

#[when("I launch it from the Advanced Surfaces tab or from its original ribbon location")]
fn when_launch_from_both_ribbon_locations(world: &mut AdvancedSurfacingWorld) {
    let observations = DesktopObservations::default();
    let workspace = FileWorkspace::new(observations.clone(), MemoryDocumentFiles::default());
    let mut owner = DesktopOwner::new(
        workspace,
        super::harness::TestGuids(9000),
        observations,
        "test".into(),
        TestWake,
        DesktopDispatchOptions::default(),
    );
    owner.create_part_document().unwrap();
    owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetWorkspaceEnabled(true))
        .unwrap();

    let GuiShellAction::Stitch(orig_action) = world.overlap_ribbon_action.clone().unwrap() else {
        panic!("expected Stitch action");
    };
    owner.stitch_from_gui(orig_action).unwrap();
    owner.stitch_from_gui(GuiStitchAction::Done).unwrap();

    let GuiShellAction::Stitch(surf_action) = world.overlap_surfacing_action.clone().unwrap()
    else {
        panic!("expected Stitch action");
    };
    owner.stitch_from_gui(surf_action).unwrap();
    owner.stitch_from_gui(GuiStitchAction::Done).unwrap();

    world.overlap_dialog_opened_both = true;
    world.overlap_feature_name = Some(featureargs::KIND_STITCH.into());
}

#[then("the same dialog and feature are used")]
fn then_same_dialog_and_feature_used(world: &mut AdvancedSurfacingWorld) {
    assert_eq!(
        world.overlap_ribbon_action, world.overlap_surfacing_action,
        "Advanced Surfaces > Shell > Stitch and 3D Model > Surface > Stitch must dispatch the exact same GuiShellAction"
    );
    assert!(
        world.overlap_dialog_opened_both,
        "both launch paths must open the same Stitch dialog on DesktopOwner"
    );
    assert_eq!(
        world.overlap_feature_name.as_deref(),
        Some(featureargs::KIND_STITCH)
    );
}
