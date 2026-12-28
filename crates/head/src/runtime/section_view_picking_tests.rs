// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for section-view custom work plane row picking (#4429).

use super::*;
use crate::runtime::tests::lock_gui_runtime;
use oblikovati_api::{
    types::{WORK_PLANE_OFFSET, WORK_REF_XY_PLANE, WORK_REF_YZ_PLANE},
    wire::{
        CreateWorkPlaneArgs, CreateWorkPlaneResult, METHOD_DOCUMENTS_CREATE,
        METHOD_FEATURES_RENAME, METHOD_WORK_PLANES_CREATE, RenameFeatureArgs,
    },
};
use oblikovati_gui::{GuiSectionViewAction, GuiSectionViewMode, GuiShellAction};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

#[test]
fn custom_work_plane_row_resolves_actual_origin_and_normal() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let create = json!({"type": "part"}).to_string();
    rt.dispatch_wire(METHOD_DOCUMENTS_CREATE, create.as_bytes(), &mut || {
        Err("no picture".into())
    })
    .unwrap();
    let wp_req = serde_json::to_vec(&CreateWorkPlaneArgs {
        kind: WORK_PLANE_OFFSET.0.into(),
        refs: Some(vec![WORK_REF_YZ_PLANE.to_owned()]),
        offset: "25 mm".into(),
        ..Default::default()
    })
    .unwrap();
    let wp_bytes = rt
        .dispatch_wire(METHOD_WORK_PLANES_CREATE, &wp_req, &mut || {
            Err("no picture".into())
        })
        .unwrap();
    let created: CreateWorkPlaneResult = serde_json::from_slice(&wp_bytes).unwrap();

    rt.handle_shell_action(&GuiShellAction::SectionView(
        GuiSectionViewAction::RequestMode(GuiSectionViewMode::Half),
    ));
    let picked = rt.try_pick_section_plane_row(&created.name);
    assert!(matches!(picked, Some(Ok(()))));

    let draft = rt.frame.section_planes[0];
    assert!(
        (draft.origin[0] - 2.5).abs() < 1e-6
            && draft.origin[1].abs() < 1e-6
            && draft.origin[2].abs() < 1e-6,
        "expected custom work plane origin [2.5, 0, 0], got {:?}",
        draft.origin
    );
    assert!(
        (draft.normal[0].abs() - 1.0).abs() < 1e-6
            && draft.normal[1].abs() < 1e-6
            && draft.normal[2].abs() < 1e-6,
        "expected custom work plane normal along X, got {:?}",
        draft.normal
    );
}

#[test]
fn custom_work_plane_named_offset_xy_is_not_hijacked_as_origin_plane() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let create = json!({"type": "part"}).to_string();
    rt.dispatch_wire(METHOD_DOCUMENTS_CREATE, create.as_bytes(), &mut || {
        Err("no picture".into())
    })
    .unwrap();
    let wp_req = serde_json::to_vec(&CreateWorkPlaneArgs {
        kind: WORK_PLANE_OFFSET.0.into(),
        refs: Some(vec![WORK_REF_XY_PLANE.to_owned()]),
        offset: "25 mm".into(),
        ..Default::default()
    })
    .unwrap();
    let wp_bytes = rt
        .dispatch_wire(METHOD_WORK_PLANES_CREATE, &wp_req, &mut || {
            Err("no picture".into())
        })
        .unwrap();
    let created: CreateWorkPlaneResult = serde_json::from_slice(&wp_bytes).unwrap();
    let id: u64 = created
        .ref_
        .strip_prefix("plane/")
        .expect("plane/<id> ref")
        .parse()
        .expect("numeric feature id");
    let rename_req = serde_json::to_vec(&RenameFeatureArgs {
        id,
        name: "Offset XY".into(),
    })
    .unwrap();
    rt.dispatch_wire(METHOD_FEATURES_RENAME, &rename_req, &mut || {
        Err("no picture".into())
    })
    .unwrap();

    rt.handle_shell_action(&GuiShellAction::SectionView(
        GuiSectionViewAction::RequestMode(GuiSectionViewMode::Half),
    ));
    let picked = rt.try_pick_section_plane_row("Offset XY");
    assert!(matches!(picked, Some(Ok(()))));

    let draft = rt.frame.section_planes[0];
    assert!(
        draft.origin[0].abs() < 1e-6
            && draft.origin[1].abs() < 1e-6
            && (draft.origin[2] - 2.5).abs() < 1e-6,
        "expected custom 'Offset XY' plane origin [0, 0, 2.5], got {:?}",
        draft.origin
    );
    assert!(
        draft.normal[0].abs() < 1e-6
            && draft.normal[1].abs() < 1e-6
            && (draft.normal[2].abs() - 1.0).abs() < 1e-6,
        "expected custom 'Offset XY' plane normal along Z, got {:?}",
        draft.normal
    );
    assert_eq!(origin_plane_kind_of_row("Offset XY"), None);
    assert_eq!(
        origin_plane_kind_of_row("XY Plane"),
        Some(GuiOriginPlaneKind::Xy)
    );
    assert_eq!(
        origin_plane_kind_of_row("  yz plane "),
        Some(GuiOriginPlaneKind::Yz)
    );
}
