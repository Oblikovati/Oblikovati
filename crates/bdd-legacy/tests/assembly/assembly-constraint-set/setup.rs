// SPDX-License-Identifier: GPL-2.0-only
//! Helpers, fixture staging, UCS authoring, and assertions for `assembly/assembly-constraint-set`.
use super::super::*;
use oblikovati_gui::{
    GuiAssemblyConstraintAction, GuiAssemblyConstraintState, GuiConstraintDialogSnapshot,
    GuiRelationshipEntry, GuiUcsAction,
};
use oblikovati_model::assembly::AssemblyRelationshipKind;
use oblikovati_model::assembly_constraint::{AssemblyConstraintRef, AssemblyConstraintTab};
use std::fs;
use std::path::PathBuf;

pub(super) fn dispatch(world: &mut ApplicationWorld, action: GuiAssemblyConstraintAction) {
    let _ = world
        .app()
        .owner
        .assembly_constraint_from_gui(action)
        .expect("assembly constraint action should succeed");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn dispatch_ucs(world: &mut ApplicationWorld, action: GuiUcsAction) {
    let _ = world
        .app()
        .owner
        .ucs_from_gui(action)
        .expect("UCS action should succeed");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn ac_state(world: &mut ApplicationWorld) -> GuiAssemblyConstraintState {
    world
        .state()
        .assembly_constraint
        .expect("expected assembly_constraint state")
}

pub(super) fn dialog_snap(world: &mut ApplicationWorld) -> GuiConstraintDialogSnapshot {
    ac_state(world)
        .dialog
        .expect("expected open Place/Edit Constraint dialog")
}

pub(super) fn stage_rigid_separated_files(world: &mut ApplicationWorld) {
    let root = scenario_root();
    let scratch = tempfile::tempdir().expect("tempdir for constraint-set");
    let asm_dst = scratch
        .path()
        .join("rigid-assembly-separated-relative-candidate.oad");
    let ext_dir = scratch.path().join("extrusion");
    fs::create_dir_all(&ext_dir).expect("create extrusion dir");
    fs::copy(
        root.join("fixtures/cad/rigid-assembly-separated-relative-candidate.oad"),
        &asm_dst,
    )
    .expect("copy rigid-assembly-separated-relative-candidate.oad");
    fs::copy(
        root.join("fixtures/cad/extrusion/extrusion-rect-8mm.opd"),
        ext_dir.join("extrusion-rect-8mm.opd"),
    )
    .expect("copy extrusion-rect-8mm.opd");
    world.saved_path = Some(asm_dst);
    world.scratch = Some(scratch);
}

pub(super) fn staged_component_path(world: &ApplicationWorld) -> PathBuf {
    world
        .scratch
        .as_ref()
        .expect("staged scratch dir")
        .path()
        .join("extrusion")
        .join("extrusion-rect-8mm.opd")
}

pub(super) fn staged_assembly_path(world: &ApplicationWorld) -> PathBuf {
    world.saved_path.clone().expect("staged assembly path")
}

pub(super) fn create_rotated_component_ucs_and_save(world: &mut ApplicationWorld) {
    let comp_path = staged_component_path(world);
    world.open_fixture(&comp_path);
    world.pump(Vec::new());
    // 90 degrees about local Z: X' = +Y, Y' = -X.
    dispatch_ucs(
        world,
        GuiUcsAction::CreateAt {
            origin: [0.0, 0.0, 0.0],
            x_dir: [0.0, 1.0, 0.0],
            y_dir: [-1.0, 0.0, 0.0],
        },
    );
    let doc = world.state().document.expect("open staged component");
    let client = oblikovati_api::client::Client::new(world.app().owner.document_host());
    client
        .documents()
        .save(&oblikovati_api::wire::SaveDocumentArgs { document: doc })
        .expect("save staged component with UCS");
    client
        .documents()
        .close(&oblikovati_api::wire::CloseDocumentArgs {
            id: doc,
            force: true,
        })
        .expect("close staged component");
    world.pump(Vec::new());
}

pub(super) fn open_staged_assembly_and_create_ucs(world: &mut ApplicationWorld) {
    let asm_path = staged_assembly_path(world);
    world.open_fixture(&asm_path);
    world.pump(Vec::new());
    dispatch_ucs(
        world,
        GuiUcsAction::CreateAt {
            origin: [0.0, 0.0, 0.0],
            x_dir: [1.0, 0.0, 0.0],
            y_dir: [0.0, 1.0, 0.0],
        },
    );
}

pub(super) fn open_constraint_set_tab(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::OpenPlace);
    dispatch(
        world,
        GuiAssemblyConstraintAction::SelectTab(AssemblyConstraintTab::ConstraintSet),
    );
}

pub(super) fn assembly_ucs_ref(world: &mut ApplicationWorld) -> AssemblyConstraintRef {
    ac_state(world)
        .assembly_ucs
        .first()
        .expect("expected assembly UCS")
        .reference
        .clone()
}

pub(super) fn occurrence_ucs_ref(
    world: &mut ApplicationWorld,
    occurrence: &str,
) -> AssemblyConstraintRef {
    ac_state(world)
        .occurrence_ucs
        .iter()
        .find(|entry| entry.occurrence.as_deref() == Some(occurrence))
        .unwrap_or_else(|| panic!("expected UCS on occurrence {occurrence}"))
        .reference
        .clone()
}

pub(super) fn flush_entries_for_occurrence(
    world: &mut ApplicationWorld,
    occurrence: &str,
) -> Vec<GuiRelationshipEntry> {
    ac_state(world)
        .relationships
        .into_iter()
        .filter(|rel| {
            rel.kind == AssemblyRelationshipKind::Flush
                && rel.occurrences.iter().any(|o| o == occurrence)
        })
        .collect()
}

pub(super) fn occurrence_transform(world: &mut ApplicationWorld, occurrence: &str) -> [f64; 16] {
    let doc = world.state().document.expect("active assembly document");
    world
        .app()
        .owner
        .assembly_occurrence_transform(doc, occurrence)
        .unwrap_or_else(|| panic!("expected occurrence {occurrence}"))
}

pub(super) fn create_assembly_to_occ2_set(world: &mut ApplicationWorld) {
    open_constraint_set_tab(world);
    let asm_ref = assembly_ucs_ref(world);
    let occ_ref = occurrence_ucs_ref(world, "LayoutComponent:2");
    dispatch(world, GuiAssemblyConstraintAction::PickReference(asm_ref));
    dispatch(world, GuiAssemblyConstraintAction::PickReference(occ_ref));
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

pub(super) fn set_first_flush_to_5mm(world: &mut ApplicationWorld) {
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    let first = flushes.first().expect("expected first generated Flush");
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(first.id));
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText("5 mm".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

pub(super) fn create_suppressed_occ_set_and_restore_third(world: &mut ApplicationWorld) {
    open_constraint_set_tab(world);
    dispatch(world, GuiAssemblyConstraintAction::SetSuppress(true));
    let occ2 = occurrence_ucs_ref(world, "LayoutComponent:2");
    let occ1 = occurrence_ucs_ref(world, "LayoutComponent:1");
    dispatch(world, GuiAssemblyConstraintAction::PickReference(occ2));
    dispatch(world, GuiAssemblyConstraintAction::PickReference(occ1));
    dispatch(world, GuiAssemblyConstraintAction::Accept);
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    let third = flushes.last().expect("expected third new Flush");
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetSuppressed {
            id: third.id,
            suppressed: false,
        },
    );
}
