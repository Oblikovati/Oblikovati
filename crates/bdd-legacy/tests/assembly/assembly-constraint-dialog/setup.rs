// SPDX-License-Identifier: GPL-2.0-only
//! Helpers, fixture staging, and typed action dispatch for `assembly/assembly-constraint-dialog`.
use super::super::*;
use oblikovati_gui::{
    GuiAssemblyConstraintAction, GuiAssemblyConstraintState, GuiConstraintDialogSnapshot,
    GuiDriveDialogSnapshot, GuiModifyDialogSnapshot, GuiRelationshipEntry,
};
use oblikovati_model::assembly::AssemblyRelationshipKind;
use oblikovati_model::assembly_constraint::{AssemblyConstraintRef, AssemblyConstraintTab};
use std::fs;
use std::path::PathBuf;

pub(in super::super) const PLACE_TITLE: &str = "Place Constraint";

pub(in super::super) fn dispatch(
    world: &mut ApplicationWorld,
    action: GuiAssemblyConstraintAction,
) {
    let _ = world
        .app()
        .owner
        .assembly_constraint_from_gui(action)
        .expect("assembly constraint action should succeed");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(in super::super) fn ac_state(world: &mut ApplicationWorld) -> GuiAssemblyConstraintState {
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

pub(super) fn drive_snap(world: &mut ApplicationWorld) -> GuiDriveDialogSnapshot {
    ac_state(world).drive.expect("expected open Drive dialog")
}

pub(super) fn modify_snap(world: &mut ApplicationWorld) -> GuiModifyDialogSnapshot {
    ac_state(world)
        .modify
        .expect("expected open Edit Dimension dialog")
}

pub(super) fn stage_and_open_two_ungrounded(world: &mut ApplicationWorld) {
    let root = scenario_root();
    let scratch = tempfile::tempdir().expect("tempdir for two-occurrences-ungrounded");
    let asm_dst = scratch.path().join("two-occurrences-ungrounded.oad");
    let ext_dir = scratch.path().join("extrusion");
    fs::create_dir_all(&ext_dir).expect("create extrusion dir");
    fs::copy(
        root.join("fixtures/cad/two-occurrences-ungrounded.oad"),
        &asm_dst,
    )
    .expect("copy two-occurrences-ungrounded.oad");
    fs::copy(
        root.join("fixtures/cad/extrusion/extrusion-rect-8mm.opd"),
        ext_dir.join("extrusion-rect-8mm.opd"),
    )
    .expect("copy extrusion-rect-8mm.opd");
    world.saved_path = Some(asm_dst.clone());
    world.scratch = Some(scratch);
    world.open_fixture(&asm_dst);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(in super::super) fn stage_and_open_rigid_separated(world: &mut ApplicationWorld) {
    let root = scenario_root();
    let scratch = tempfile::tempdir().expect("tempdir for rigid-assembly-separated");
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
    world.saved_path = Some(asm_dst.clone());
    world.scratch = Some(scratch);
    world.open_fixture(&asm_dst);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(in super::super) fn stage_and_open_insert_openings(world: &mut ApplicationWorld) {
    let root = scenario_root();
    let scratch = tempfile::tempdir().expect("tempdir for insert-openings");
    let asm_dst = scratch.path().join("insert-openings-relative.oad");
    let hole_dir = scratch.path().join("hole");
    fs::create_dir_all(&hole_dir).expect("create hole dir");
    fs::copy(
        root.join(
            "fixtures/cad/assembly-insert-through-hole-candidate/insert-openings-relative.oad",
        ),
        &asm_dst,
    )
    .expect("copy insert-openings-relative.oad");
    fs::copy(
        root.join("fixtures/cad/assembly-insert-through-hole-candidate/hole/hole1-through-unique-candidate.opd"),
        hole_dir.join("hole1-through-unique-candidate.opd"),
    )
    .expect("copy hole1-through-unique-candidate.opd");
    world.saved_path = Some(asm_dst.clone());
    world.scratch = Some(scratch);
    world.open_fixture(&asm_dst);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(in super::super) fn stage_and_open_curved_unique(world: &mut ApplicationWorld) {
    let root = scenario_root();
    let scratch = tempfile::tempdir().expect("tempdir for curved-unique");
    let src_dir = root.join("fixtures/cad/assembly-constraint-curved-unique-candidate");
    copy_dir_recursive(&src_dir, scratch.path());
    let asm_dst = scratch.path().join("assembly.oad");
    world.saved_path = Some(asm_dst.clone());
    world.scratch = Some(scratch);
    world.open_fixture(&asm_dst);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn copy_dir_recursive(src: &std::path::Path, dst: &std::path::Path) {
    fs::create_dir_all(dst).expect("create dir");
    for entry in fs::read_dir(src).expect("read dir") {
        let entry = entry.expect("dir entry");
        let path = entry.path();
        let target = dst.join(entry.file_name());
        if path.is_dir() {
            copy_dir_recursive(&path, &target);
        } else {
            fs::copy(&path, &target).expect("copy file");
        }
    }
}

pub(super) fn occurrence_names(world: &mut ApplicationWorld) -> Vec<String> {
    world
        .state()
        .browser
        .map(|b| b.occurrences.into_iter().map(|o| o.name).collect())
        .unwrap_or_default()
}

pub(in super::super) fn first_occurrence(world: &mut ApplicationWorld) -> String {
    occurrence_names(world)
        .into_iter()
        .next()
        .unwrap_or_else(|| "LayoutComponent:1".into())
}

pub(in super::super) fn movable_occurrence(world: &mut ApplicationWorld) -> String {
    let names = occurrence_names(world);
    if let Some(browser) = world.state().browser
        && let Some(occ) = browser.occurrences.iter().find(|o| !o.grounded)
    {
        return occ.name.clone();
    }
    names
        .get(1)
        .or_else(|| names.first())
        .cloned()
        .unwrap_or_else(|| "LayoutComponent:2".into())
}

pub(in super::super) fn last_relationship(world: &mut ApplicationWorld) -> GuiRelationshipEntry {
    let rels = ac_state(world).relationships;
    rels.iter()
        .rfind(|r| {
            !matches!(
                r.kind,
                AssemblyRelationshipKind::Rigid | AssemblyRelationshipKind::Rotational
            )
        })
        .or_else(|| rels.last())
        .cloned()
        .expect("expected at least one relationship")
}

pub(super) fn relationship_by_kind(
    world: &mut ApplicationWorld,
    kind: AssemblyRelationshipKind,
) -> GuiRelationshipEntry {
    ac_state(world)
        .relationships
        .into_iter()
        .rfind(|r| r.kind == kind)
        .unwrap_or_else(|| panic!("expected relationship of kind {kind:?}"))
}

pub(in super::super) fn planar_face(occ: &str, id: &str, x: f64, nx: f64) -> AssemblyConstraintRef {
    AssemblyConstraintRef::OccurrencePlanarFace {
        occurrence: occ.to_owned(),
        face_id: id.to_owned(),
        normal: [nx, 0.0, 0.0],
        origin: [x, 0.0, 0.0],
    }
}

pub(in super::super) fn curved_face(occ: &str, id: &str) -> AssemblyConstraintRef {
    AssemblyConstraintRef::OccurrenceCurvedFace {
        occurrence: occ.to_owned(),
        face_id: id.to_owned(),
        axis: [0.0, 0.0, 1.0],
        center: [20.0, 0.0, 0.0],
        radius: 5.0,
    }
}

pub(in super::super) fn circular_edge(occ: &str, id: &str) -> AssemblyConstraintRef {
    AssemblyConstraintRef::OccurrenceCircularEdge {
        occurrence: occ.to_owned(),
        edge_id: id.to_owned(),
        center: [0.0, 0.0, 0.0],
        axis: [0.0, 0.0, 1.0],
        radius: 5.0,
    }
}

pub(super) fn straight_edge(
    occ: &str,
    id: &str,
    start: [f64; 3],
    end: [f64; 3],
) -> AssemblyConstraintRef {
    AssemblyConstraintRef::OccurrenceStraightEdge {
        occurrence: occ.to_owned(),
        edge_id: id.to_owned(),
        start,
        end,
    }
}

pub(in super::super) fn create_origin_constraint(
    world: &mut ApplicationWorld,
    type_index: u8,
    solution: u8,
    plane: &str,
    value_text: &str,
) {
    let occ = movable_occurrence(world);
    dispatch(world, GuiAssemblyConstraintAction::OpenPlace);
    if type_index != 0 {
        dispatch(world, GuiAssemblyConstraintAction::SelectType(type_index));
    }
    if solution != 0 {
        dispatch(world, GuiAssemblyConstraintAction::SelectSolution(solution));
    }
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(AssemblyConstraintRef::AssemblyOriginPlane(
            plane.to_owned(),
        )),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(AssemblyConstraintRef::OccurrenceOriginPlane {
            occurrence: occ,
            plane: plane.to_owned(),
        }),
    );
    if !value_text.is_empty() {
        dispatch(
            world,
            GuiAssemblyConstraintAction::SetValueText(value_text.to_owned()),
        );
    }
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

pub(super) fn create_face_angle(
    world: &mut ApplicationWorld,
    solution: u8,
    angle_deg: &str,
    third_edge: Option<AssemblyConstraintRef>,
    custom_name: Option<&str>,
) {
    let first = first_occurrence(world);
    let second = movable_occurrence(world);
    dispatch(world, GuiAssemblyConstraintAction::OpenPlace);
    dispatch(world, GuiAssemblyConstraintAction::SelectType(1));
    dispatch(world, GuiAssemblyConstraintAction::SelectSolution(solution));
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(planar_face(&first, "Face:1", 40.0, 1.0)),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(planar_face(&second, "Face:2", 60.0, -1.0)),
    );
    if let Some(edge) = third_edge {
        dispatch(world, GuiAssemblyConstraintAction::PickReference(edge));
    }
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText(angle_deg.to_owned()),
    );
    if let Some(name) = custom_name {
        dispatch(world, GuiAssemblyConstraintAction::SetName(name.to_owned()));
    }
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

pub(in super::super) fn open_place_on(
    world: &mut ApplicationWorld,
    tab: AssemblyConstraintTab,
    type_index: u8,
    solution: u8,
) {
    dispatch(world, GuiAssemblyConstraintAction::OpenPlace);
    if tab != AssemblyConstraintTab::Assembly {
        dispatch(world, GuiAssemblyConstraintAction::SelectTab(tab));
    }
    if type_index != 0 {
        dispatch(world, GuiAssemblyConstraintAction::SelectType(type_index));
    }
    if solution != 0 {
        dispatch(world, GuiAssemblyConstraintAction::SelectSolution(solution));
    }
}

pub(super) fn _keep_path_import(_: PathBuf) {}
