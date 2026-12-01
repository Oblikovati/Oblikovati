// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end integration tests for the `sketch3d.*` Oblikovati API namespace.

use oblikovati_api::{
    client::Client,
    types::*,
    wire::{
        AddSketch3DConstraintArgs, AddSketch3DDimensionArgs, AddSketch3DEntityArgs,
        CreateSketch3DArgs, DeleteSketch3DConstraintArgs, DriveSketch3DDimensionArgs,
        SetSketch3DPropertyArgs, Sketch3DArgs, Transform3DArgs,
    },
};
use oblikovati_automation::FileHost;
use oblikovati_model::{
    history::DocumentSnapshot,
    identity::{DocumentGuid, GuidSource, IdentityRegistration, IdentityTransitionError},
};
use oblikovati_persistence::{file_access::MemoryDocumentFiles, package::DocumentPackage};
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::path::Path;

#[derive(Default)]
struct SilentObserver;
impl TransactionObserver for SilentObserver {
    fn before(
        &mut self,
        _: &oblikovati_api::wire::TransactionEventPayload,
        _: &DocumentSnapshot,
    ) -> Result<(), String> {
        Ok(())
    }
    fn after(&mut self, _: &oblikovati_api::wire::TransactionEventPayload, _: &DocumentSnapshot) {}
    fn changed(&mut self, _: u64, _: u64) {}
}
impl WorkspaceObserver for SilentObserver {
    fn interest_client_present(&self, _: &str) -> bool {
        false
    }
    fn unavailable_interest_clients(&mut self, _: u64, _: &str, _: &[String]) {}
    fn created(&mut self, _: u64, _: IdentityRegistration) {}
    fn opened(&mut self, _: u64, _: IdentityRegistration) {}
    fn activated(&mut self, _: u64) {}
    fn closed(&mut self, _: u64, _: Option<u64>) {}
    fn saved(&mut self, _: u64) {}
    fn path_changed(&mut self, _: u64, _: &Path, _: &Path) {}
    fn before_open(&mut self, _: &Path) -> Result<(), String> {
        Ok(())
    }
    fn before_save(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn before_close(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
}

struct SequenceGuids(u64);
impl GuidSource for SequenceGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .expect("guid"))
    }
}

fn part_workspace() -> (
    FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>,
    SequenceGuids,
) {
    let mut guids = SequenceGuids(0);
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let package = DocumentPackage::empty(DOCUMENT_PART, "Part1");
    let _ = files
        .create(
            Path::new("/fixtures/sketch3d_test.obk"),
            package,
            SilentObserver,
            "test",
            &mut guids,
        )
        .expect("create part document");
    (files, guids)
}

fn pts(coords: &[[f64; 3]]) -> Option<Vec<Option<Vec<f64>>>> {
    Some(coords.iter().map(|p| Some(p.to_vec())).collect())
}

#[test]
fn sketch3d_lifecycle_list_get_properties_edit_and_delete() {
    let (mut files, mut guids) = part_workspace();
    let client = Client::new(FileHost::new(&mut files, &mut guids, "test"));
    let s3d = client.sketch3_d();

    assert!(
        s3d.list()
            .expect("list")
            .sketches
            .unwrap_or_default()
            .is_empty()
    );

    let c0 = s3d
        .create(&CreateSketch3DArgs::default())
        .expect("create default");
    assert_eq!(c0.sketch_index, 0);

    let c1 = s3d
        .create(&CreateSketch3DArgs {
            name: "RoutingPath".into(),
        })
        .expect("create named");
    assert_eq!(c1.sketch_index, 1);

    let listed = s3d.list().expect("list").sketches.expect("sketches");
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].name, "3D Sketch1");
    assert_eq!(listed[1].name, "RoutingPath");
    assert!(listed[0].visible);

    let updated = s3d
        .set_property(&SetSketch3DPropertyArgs {
            sketch_index: 0,
            property: "name".into(),
            value: "PipeCenterline".into(),
        })
        .expect("rename");
    assert_eq!(updated.name, "PipeCenterline");

    let hidden = s3d
        .set_property(&SetSketch3DPropertyArgs {
            sketch_index: 0,
            property: "visible".into(),
            value: "false".into(),
        })
        .expect("hide");
    assert!(!hidden.visible);

    let got = s3d.get(&Sketch3DArgs { sketch_index: 0 }).expect("get");
    assert_eq!(got.name, "PipeCenterline");
    assert!(!got.visible);

    let entered = s3d.edit(&Sketch3DArgs { sketch_index: 0 }).expect("edit");
    assert!(entered.editing);
    let exited = s3d
        .exit_edit(&Sketch3DArgs { sketch_index: 0 })
        .expect("exit_edit");
    assert!(!exited.editing);

    let ref_key = s3d
        .reference_key(&Sketch3DArgs { sketch_index: 0 })
        .expect("reference_key");
    assert!(ref_key.reference_key.contains(":sketch3d:"));

    let del = s3d
        .delete(&Sketch3DArgs { sketch_index: 0 })
        .expect("delete");
    assert!(del.ok);
    let remaining = s3d
        .list()
        .expect("list after delete")
        .sketches
        .expect("sketches");
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].name, "RoutingPath");
}

#[test]
fn sketch3d_entities_points_lines_arcs_splines_helices_and_equations() {
    let (mut files, mut guids) = part_workspace();
    let client = Client::new(FileHost::new(&mut files, &mut guids, "test"));
    let s3d = client.sketch3_d();

    let created = s3d.create(&CreateSketch3DArgs::default()).expect("create");
    let idx = created.sketch_index;

    let pt = s3d
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: idx,
            kind: SKETCH3_D_ENTITY_POINT.0.into_owned(),
            points: pts(&[[1.0, 2.0, 3.0]]),
            ..Default::default()
        })
        .expect("add point");
    assert_eq!(pt.kind, SKETCH3_D_ENTITY_POINT.0.as_ref());
    assert_eq!(pt.point_i_ds.as_deref(), Some(&[pt.entity_id][..]));

    let line = s3d
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: idx,
            kind: SKETCH3_D_ENTITY_LINE.0.into_owned(),
            points: pts(&[[0.0, 0.0, 0.0], [3.0, 0.0, 4.0]]),
            construction: true,
            ..Default::default()
        })
        .expect("add line");
    assert_eq!(line.kind, SKETCH3_D_ENTITY_LINE.0.as_ref());
    assert_eq!(line.point_i_ds.as_ref().map(Vec::len), Some(2));

    let arc = s3d
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: idx,
            kind: SKETCH3_D_ENTITY_ARC.0.into_owned(),
            points: pts(&[[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]]),
            ..Default::default()
        })
        .expect("add arc");
    assert_eq!(arc.kind, SKETCH3_D_ENTITY_ARC.0.as_ref());
    assert_eq!(arc.point_i_ds.as_ref().map(Vec::len), Some(3));

    let spline = s3d
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: idx,
            kind: SKETCH3_D_ENTITY_SPLINE.0.into_owned(),
            points: pts(&[[0.0, 0.0, 0.0], [1.0, 2.0, 1.0], [3.0, 0.0, 2.0]]),
            ..Default::default()
        })
        .expect("add spline");
    assert_eq!(spline.kind, SKETCH3_D_ENTITY_SPLINE.0.as_ref());

    let helix = s3d
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: idx,
            kind: SKETCH3_D_ENTITY_HELICAL.0.into_owned(),
            points: pts(&[[0.0, 0.0, 0.0]]),
            axis: Some(vec![0.0, 0.0, 1.0]),
            radius: "10 mm".into(),
            mode: "pitchRevolution".into(),
            pitch: "5 mm".into(),
            revolutions: 4.0,
            ..Default::default()
        })
        .expect("add helix");
    assert_eq!(helix.kind, SKETCH3_D_ENTITY_HELICAL.0.as_ref());

    let eq = s3d
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: idx,
            kind: SKETCH3_D_ENTITY_EQUATION_CURVE.0.into_owned(),
            x_expr: "t".into(),
            y_expr: "sin(t)".into(),
            z_expr: "0".into(),
            t0: 0.0,
            t1: std::f64::consts::PI,
            ..Default::default()
        })
        .expect("add equation curve");
    assert_eq!(eq.kind, SKETCH3_D_ENTITY_EQUATION_CURVE.0.as_ref());

    let entities = s3d
        .entities(&Sketch3DArgs { sketch_index: idx })
        .expect("entities")
        .entities
        .expect("entity list");
    assert!(
        entities
            .iter()
            .any(|e| e.id == pt.entity_id && e.kind == SKETCH3_D_ENTITY_POINT.0.as_ref())
    );
    assert!(entities.iter().any(|e| e.id == line.entity_id
        && e.kind == SKETCH3_D_ENTITY_LINE.0.as_ref()
        && e.construction));
    assert!(
        entities
            .iter()
            .any(|e| e.id == arc.entity_id && (e.radius - 2.0).abs() < 1e-6)
    );
    assert!(
        entities
            .iter()
            .any(|e| e.id == spline.entity_id && e.kind == SKETCH3_D_ENTITY_SPLINE.0.as_ref())
    );
    assert!(
        entities
            .iter()
            .any(|e| e.id == helix.entity_id && (e.radius - 1.0).abs() < 1e-6)
    );
    assert!(
        entities
            .iter()
            .any(|e| e.id == eq.entity_id && e.kind == SKETCH3_D_ENTITY_EQUATION_CURVE.0.as_ref())
    );

    let info = s3d.get(&Sketch3DArgs { sketch_index: idx }).expect("get");
    assert_eq!(info.entity_count as usize, entities.len());
}

#[test]
fn sketch3d_constraints_dimensions_solve_and_transform() {
    let (mut files, mut guids) = part_workspace();
    let client = Client::new(FileHost::new(&mut files, &mut guids, "test"));
    let s3d = client.sketch3_d();

    let idx = s3d
        .create(&CreateSketch3DArgs::default())
        .expect("create")
        .sketch_index;

    let l1 = s3d
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: idx,
            kind: SKETCH3_D_ENTITY_LINE.0.into_owned(),
            points: pts(&[[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]]),
            ..Default::default()
        })
        .expect("l1");
    let l2 = s3d
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: idx,
            kind: SKETCH3_D_ENTITY_LINE.0.into_owned(),
            points: pts(&[[0.0, 1.0, 0.0], [2.0, 1.0, 0.0]]),
            ..Default::default()
        })
        .expect("l2");

    let c_par = s3d
        .add_constraint(&AddSketch3DConstraintArgs {
            sketch_index: idx,
            kind: GEO3_D_PARALLEL.0.into_owned(),
            entities: Some(vec![l1.entity_id, l2.entity_id]),
            ..Default::default()
        })
        .expect("parallel constraint");
    assert_eq!(c_par.kind, GEO3_D_PARALLEL.0.as_ref());

    let c_axis = s3d
        .add_constraint(&AddSketch3DConstraintArgs {
            sketch_index: idx,
            kind: GEO3_D_PARALLEL_TO_X_AXIS.0.into_owned(),
            entities: Some(vec![l1.entity_id]),
            ..Default::default()
        })
        .expect("axis constraint");
    assert_eq!(c_axis.kind, GEO3_D_PARALLEL_TO_X_AXIS.0.as_ref());

    let cons = s3d
        .constraints(&Sketch3DArgs { sketch_index: idx })
        .expect("constraints")
        .constraints
        .expect("list");
    assert_eq!(cons.len(), 2);

    let del_c = s3d
        .delete_constraint(&DeleteSketch3DConstraintArgs {
            sketch_index: idx,
            constraint_index: 0,
        })
        .expect("delete constraint");
    assert!(del_c.ok);
    assert_eq!(
        s3d.constraints(&Sketch3DArgs { sketch_index: idx })
            .expect("constraints after delete")
            .constraints
            .expect("list")
            .len(),
        1
    );

    let dim = s3d
        .add_dimension(&AddSketch3DDimensionArgs {
            sketch_index: idx,
            kind: DIM3_D_LINE_LENGTH.0.into_owned(),
            entities: Some(vec![l1.entity_id]),
            expression: "50 mm".into(),
            ..Default::default()
        })
        .expect("add lineLength dimension");
    assert!((dim.value - 5.0).abs() < 1e-6);

    let drive = s3d
        .drive_dimension(&DriveSketch3DDimensionArgs {
            sketch_index: idx,
            dimension_index: 0,
            expression: "80 mm".into(),
            ..Default::default()
        })
        .expect("drive dimension");
    assert!(drive.ok);
    let dims = s3d
        .dimensions(&Sketch3DArgs { sketch_index: idx })
        .expect("dimensions")
        .dimensions
        .expect("list");
    assert_eq!(dims.len(), 1);
    assert!((dims[0].value - 8.0).abs() < 1e-6);

    let solved = s3d
        .solve(&Sketch3DArgs { sketch_index: idx })
        .expect("solve");
    assert!(solved.converged && solved.healthy);
    let status = s3d
        .constraint_status(&Sketch3DArgs { sketch_index: idx })
        .expect("constraint_status");
    assert_eq!(status.dof, solved.dof);

    let copied = s3d
        .transform(&Transform3DArgs {
            sketch_index: idx,
            op: "copy".into(),
            entities: Some(vec![l2.entity_id]),
            vector: Some(vec![0.0, 0.0, 5.0]),
            ..Default::default()
        })
        .expect("copy");
    assert_eq!(copied.created.as_ref().map(Vec::len), Some(1));

    let moved = s3d
        .transform(&Transform3DArgs {
            sketch_index: idx,
            op: "move".into(),
            entities: Some(vec![l2.entity_id]),
            vector: Some(vec![1.0, 0.0, 0.0]),
            ..Default::default()
        })
        .expect("move");
    assert!(moved.entity_count > 0);

    let deleted = s3d
        .transform(&Transform3DArgs {
            sketch_index: idx,
            op: "delete".into(),
            entities: Some(vec![l2.entity_id]),
            ..Default::default()
        })
        .expect("delete entity");
    assert!(deleted.entity_count < moved.entity_count);

    let paths = s3d
        .paths(&Sketch3DArgs { sketch_index: idx })
        .expect("paths");
    assert!(!paths.paths.unwrap_or_default().is_empty());
    let profiles = s3d
        .profiles(&Sketch3DArgs { sketch_index: idx })
        .expect("profiles");
    assert!(profiles.profiles.unwrap_or_default().is_empty());
}
