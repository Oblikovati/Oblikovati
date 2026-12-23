// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `DesktopRuntime` declarative Assembly panels, command launch, viewport picks,
//! and OK/Apply/Cancel + all 14 wire-backed panel commits (#4302).

use super::*;
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_foundation::DocumentKind;
use oblikovati_gui::{
    AssemblyPanelKind, AssemblyViewportAction, DeclarativeGuiEvent, PropertyPanelEvent,
};
use oblikovati_workspace::MemoryDocumentFiles;

#[test]
fn desktop_runtime_launches_assembly_panels_routes_picks_and_commits_or_cancels() {
    let _guard = lock_gui_runtime();
    let (mut rt, part_doc_id, asm_doc_id) = setup_assembly_panel_runtime();
    verify_constraint_apply_and_ok(&mut rt);
    verify_all_assembly_panel_specs_and_cancel(&mut rt);
    verify_all_assembly_panel_wire_commits(&mut rt, part_doc_id, asm_doc_id);
    rt.open_assembly_panel(
        AssemblyPanelKind::Pattern,
        ToolLaunchMode::Edit {
            target_id: oblikovati_foundation::FeatureId::new(1).unwrap(),
        },
    );
    assert_eq!(rt.active_assembly_panel(), Some(AssemblyPanelKind::Pattern));
    assert_eq!(rt.cancel_assembly_panel(), AssemblyViewportAction::Cancel);
}

const UNMOVED: [f64; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

fn setup_assembly_panel_runtime() -> (
    DesktopRuntime<MemoryDocumentFiles>,
    u64,
    oblikovati_foundation::DocumentId,
) {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    let mut guids = DesktopGuidSource::default();
    let part_id = rt
        .workspace_mut()
        .create_document(DocumentKind::Part, "SeedPart", "0.170.0", &mut guids)
        .unwrap()
        .raw();
    let sk = super::call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_SKETCH_CREATE,
        serde_json::json!({ "plane": "XY" }),
    );
    let sk_idx = sk["sketchIndex"].as_i64().unwrap();
    super::call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_SKETCH_RECTANGLE,
        serde_json::json!({ "sketchIndex": sk_idx, "width": "10 mm", "height": "10 mm" }),
    );
    super::call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_FEATURES_ADD,
        serde_json::json!({ "kind": "extrude", "args": { "sketchIndex": sk_idx, "distance": "10 mm" } }),
    );
    let asm_id = rt
        .workspace_mut()
        .create_document(
            DocumentKind::Assembly,
            "AsmPanelTest",
            "0.170.0",
            &mut guids,
        )
        .unwrap();
    for name in ["PartA", "PartB"] {
        super::call_wire(
            &mut rt,
            oblikovati_api::wire::METHOD_ASSEMBLY_PLACE,
            serde_json::json!({ "document": part_id, "name": name, "transform": UNMOVED }),
        );
    }
    (rt, part_id, asm_id)
}

fn verify_constraint_apply_and_ok(rt: &mut DesktopRuntime<MemoryDocumentFiles>) {
    rt.start_command("Assembly.Constraint").unwrap();
    assert_eq!(
        rt.active_assembly_panel(),
        Some(AssemblyPanelKind::Constraint)
    );
    assert_eq!(
        rt.active_assembly_prompt(),
        Some("Select two component geometries to constrain")
    );
    assert!(rt.shell().property_panel().is_open());
    pick_two_constraint_faces(rt);
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::Apply,
    ));
    assert_eq!(
        rt.active_assembly_panel(),
        Some(AssemblyPanelKind::Constraint)
    );
    assert!(rt.shell().property_panel().is_open());
    pick_two_constraint_faces(rt);
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    assert_eq!(rt.active_assembly_panel(), None);
    assert!(!rt.shell().property_panel().is_open());
}

fn pick_two_constraint_faces(rt: &mut DesktopRuntime<MemoryDocumentFiles>) {
    pick_two_faces(rt, ["first_ref", "second_ref"]);
}

/// Pick the same real face of the seed part on the components 1 and 2.
fn pick_two_faces(rt: &mut DesktopRuntime<MemoryDocumentFiles>, fields: [&str; 2]) {
    let part = oblikovati_foundation::DocumentId::new(1).unwrap();
    let part = rt.workspace_mut().evaluate_part(part).unwrap();
    let keys = part.face_reference_keys(part.health()[0].feature).unwrap();
    let key: String = keys[0].iter().map(|byte| format!("{byte:02x}")).collect();
    give(rt, fields[0], &format!("occurrence/1/face:{key}"));
    give(rt, fields[1], &format!("occurrence/2/face:{key}"));
}

/// Put an item into a selection field as a click does.
fn give(rt: &mut DesktopRuntime<MemoryDocumentFiles>, field: &str, item: &str) {
    let items = vec![item.to_owned()];
    rt.assembly_viewport.set_items(field, items.clone());
    edit_panel_field(rt, field, PanelValue::Selection(items));
}

fn verify_all_assembly_panel_specs_and_cancel(rt: &mut DesktopRuntime<MemoryDocumentFiles>) {
    for &kind in AssemblyPanelKind::ALL {
        rt.start_command(kind.command_id()).unwrap();
        assert_eq!(rt.active_assembly_panel(), Some(kind));
        let spec = rt
            .shell()
            .property_panel()
            .active_spec()
            .expect("open spec");
        assert!(
            spec.sections.iter().any(|s| !s.controls.is_empty()),
            "{kind:?} panel must expose controls"
        );
        rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
            PropertyPanelEvent::Cancel,
        ));
        assert_eq!(rt.active_assembly_panel(), None);
    }
}

fn open_default_asm_panel(rt: &mut DesktopRuntime<MemoryDocumentFiles>, kind: AssemblyPanelKind) {
    let spec = kind.default_panel_spec(ToolLaunchMode::Create);
    rt.shell.open_assembly_panel(kind, spec);
    rt.assembly_viewport.activate(kind);
}

fn edit_panel_field(rt: &mut DesktopRuntime<MemoryDocumentFiles>, id: &str, value: PanelValue) {
    let _ = rt.shell.property_panel_mut().edit_field(id, value);
}

fn verify_all_assembly_panel_wire_commits(
    rt: &mut DesktopRuntime<MemoryDocumentFiles>,
    part_doc_id: u64,
    asm_doc_id: oblikovati_foundation::DocumentId,
) {
    commit_place_panel(rt, part_doc_id);
    commit_constraint_panels(rt);
    commit_joint_panels(rt);
    commit_pattern_panels(rt);
    commit_body_pick_panels(rt, asm_doc_id);
    commit_replace_panel(rt, part_doc_id, asm_doc_id);
    commit_in_place_panel(rt);
}

fn commit_place_panel(rt: &mut DesktopRuntime<MemoryDocumentFiles>, part_doc_id: u64) {
    open_default_asm_panel(rt, AssemblyPanelKind::Place);
    edit_panel_field(
        rt,
        "component_path",
        PanelValue::Text(part_doc_id.to_string()),
    );
    edit_panel_field(rt, "grounded", PanelValue::Toggle(true));
    assert!(
        rt.commit_assembly_panel_via_wire(AssemblyPanelKind::Place)
            .is_ok()
    );
    let _ = rt.cancel_assembly_panel();
}

fn commit_constraint_panels(rt: &mut DesktopRuntime<MemoryDocumentFiles>) {
    for ctype in ["Flush", "Angle", "Tangent", "Insert", "Mate"] {
        open_default_asm_panel(rt, AssemblyPanelKind::Constraint);
        pick_two_constraint_faces(rt);
        edit_panel_field(rt, "type", PanelValue::Choice(ctype.into()));
        let outcome = rt.commit_assembly_panel_via_wire(AssemblyPanelKind::Constraint);
        // Two flat faces have no tangent and no common axis for an insert.
        let needs_round = matches!(ctype, "Tangent" | "Insert");
        assert_eq!(outcome.is_err(), needs_round, "{ctype}: {outcome:?}");
        let _ = rt.cancel_assembly_panel();
    }
}

fn commit_joint_panels(rt: &mut DesktopRuntime<MemoryDocumentFiles>) {
    for jtype in [
        "Rigid",
        "Rotational",
        "Slider",
        "Cylindrical",
        "Planar",
        "Ball",
    ] {
        open_default_asm_panel(rt, AssemblyPanelKind::Joint);
        pick_two_faces(rt, ["origin_one", "origin_two"]);
        edit_panel_field(rt, "type", PanelValue::Choice(jtype.into()));
        assert!(
            rt.commit_assembly_panel_via_wire(AssemblyPanelKind::Joint)
                .is_ok()
        );
        let _ = rt.cancel_assembly_panel();
    }
}

fn commit_pattern_panels(rt: &mut DesktopRuntime<MemoryDocumentFiles>) {
    for mode in ["Rectangular", "Circular"] {
        open_default_asm_panel(rt, AssemblyPanelKind::Pattern);
        give(rt, "components", "occurrence/1");
        edit_panel_field(rt, "mode", PanelValue::Choice(mode.into()));
        assert!(
            rt.commit_assembly_panel_via_wire(AssemblyPanelKind::Pattern)
                .is_ok()
        );
        let _ = rt.cancel_assembly_panel();
    }
}

const BODY_PICK_PANELS: &[AssemblyPanelKind] = &[
    AssemblyPanelKind::Mirror,
    AssemblyPanelKind::Copy,
    AssemblyPanelKind::Bom,
    AssemblyPanelKind::FreeMove,
    AssemblyPanelKind::FreeRotate,
    AssemblyPanelKind::Shrinkwrap,
    AssemblyPanelKind::Simplify,
    AssemblyPanelKind::ExpressMode,
];

fn commit_body_pick_panels(
    rt: &mut DesktopRuntime<MemoryDocumentFiles>,
    asm_doc_id: oblikovati_foundation::DocumentId,
) {
    for &kind in BODY_PICK_PANELS {
        let _ = rt.workspace_mut().set_active_document(asm_doc_id);
        open_default_asm_panel(rt, kind);
        for field in ["components", "occurrence"] {
            give(rt, field, "occurrence/1");
        }
        give(rt, "mirror_plane", "origin/plane/yz");
        rt.commit_assembly_panel_via_wire(kind)
            .unwrap_or_else(|e| panic!("{kind:?} wire commit failed: {e}"));
        let _ = rt.cancel_assembly_panel();
    }
}

fn commit_replace_panel(
    rt: &mut DesktopRuntime<MemoryDocumentFiles>,
    part_doc_id: u64,
    asm_doc_id: oblikovati_foundation::DocumentId,
) {
    let _ = rt.workspace_mut().set_active_document(asm_doc_id);
    open_default_asm_panel(rt, AssemblyPanelKind::Replace);
    give(rt, "occurrence", "occurrence/1");
    edit_panel_field(rt, "replacement", PanelValue::Text(part_doc_id.to_string()));
    assert!(
        rt.commit_assembly_panel_via_wire(AssemblyPanelKind::Replace)
            .is_ok()
    );
    let _ = rt.cancel_assembly_panel();
}

fn commit_in_place_panel(rt: &mut DesktopRuntime<MemoryDocumentFiles>) {
    open_default_asm_panel(rt, AssemblyPanelKind::InPlaceEdit);
    edit_panel_field(rt, "component_name", PanelValue::Text("SubUnit".into()));
    assert!(
        rt.commit_assembly_panel_via_wire(AssemblyPanelKind::InPlaceEdit)
            .is_ok()
    );
    let _ = rt.cancel_assembly_panel();
}

#[test]
fn sliceless_assembly_panel_field_change_preserves_ok_and_apply() {
    let _guard = lock_gui_runtime();
    let (mut rt, _, _) = setup_assembly_panel_runtime();
    rt.start_command("Assembly.BOM").unwrap();
    assert!(rt.workspace().repl().active_tool().is_none());
    set_panel_field(&mut rt, "view", PanelValue::Choice("Parts Only".into()));
    let spec = rt
        .shell()
        .property_panel()
        .active_spec()
        .expect("BOM panel open");
    assert!(
        spec.diagnostics.is_empty(),
        "unexpected diagnostics: {:?}",
        spec.diagnostics
    );
    assert!(spec.is_valid(), "panel must stay valid after field change");
}

#[test]
fn place_and_ground_assembly_panel_records_single_undo_entry() {
    let _guard = lock_gui_runtime();
    let (mut rt, part_id, _) = setup_assembly_panel_runtime();
    let before = undo_entry_count(&mut rt);
    let spec = AssemblyPanelKind::Place.default_panel_spec(ToolLaunchMode::Create);
    rt.shell_mut()
        .open_assembly_panel(AssemblyPanelKind::Place, spec);
    let _ = rt
        .shell_mut()
        .property_panel_mut()
        .edit_field("component_path", PanelValue::Text(part_id.to_string()));
    let _ = rt
        .shell_mut()
        .property_panel_mut()
        .edit_field("grounded", PanelValue::Toggle(true));
    rt.commit_assembly_panel_via_wire(AssemblyPanelKind::Place)
        .unwrap();
    let after = undo_entry_count(&mut rt);
    assert_eq!(after, before + 1, "Place + Ground must record 1 undo entry");
}

fn undo_entry_count(rt: &mut DesktopRuntime<MemoryDocumentFiles>) -> usize {
    let res = super::call_wire(
        rt,
        oblikovati_api::wire::METHOD_TRANSACTION_HISTORY,
        serde_json::json!({}),
    );
    usize::try_from(res["position"].as_i64().expect("history position")).unwrap()
}

fn set_panel_field(
    rt: &mut DesktopRuntime<MemoryDocumentFiles>,
    field_id: &str,
    value: oblikovati_command_core::PanelValue,
) {
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::FieldChanged {
            field_id: field_id.into(),
            value,
        },
    ));
}

#[test]
fn sliceless_assembly_field_change_clears_prior_commit_error_diagnostics() {
    let _guard = lock_gui_runtime();
    let (mut rt, _, _) = setup_assembly_panel_runtime();
    rt.start_command("Assembly.InPlaceEdit").unwrap();
    set_panel_field(&mut rt, "component_name", PanelValue::Text(String::new()));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    let before = rt.shell().property_panel().active_spec().unwrap();
    assert_eq!(before.diagnostics.len(), 1);
    assert!(rt.shell_mut().property_panel_mut().trigger_ok().is_none());
    set_panel_field(
        &mut rt,
        "component_name",
        PanelValue::Text("Bracket".into()),
    );
    let after = rt.shell().property_panel().active_spec().unwrap();
    assert!(after.diagnostics.is_empty() && after.is_valid());
    let ok = rt.shell_mut().property_panel_mut().trigger_ok();
    assert_eq!(ok, Some(PropertyPanelEvent::Ok));
}

#[test]
fn constraint_panel_switches_offset_units_on_angle_type_change() {
    let _guard = lock_gui_runtime();
    let (mut rt, _, _) = setup_assembly_panel_runtime();
    rt.start_command("Assembly.Constraint").unwrap();
    set_panel_field(&mut rt, "type", PanelValue::Choice("Angle".into()));
    assert_eq!(
        offset_unit_state(&rt),
        (oblikovati_foundation::Dimension::Angle, "0 deg".into())
    );
    set_panel_field(&mut rt, "type", PanelValue::Choice("Mate".into()));
    assert_eq!(
        offset_unit_state(&rt),
        (oblikovati_foundation::Dimension::Length, "0 mm".into())
    );
}

#[test]
fn unknown_sliceless_assembly_field_reports_expected_field_ids() {
    let _guard = lock_gui_runtime();
    let (mut rt, _, _) = setup_assembly_panel_runtime();
    rt.start_command("Assembly.BOM").unwrap();
    set_panel_field(&mut rt, "bogus", PanelValue::Text("x".into()));
    assert!(rt.status_message().contains("bogus"));
    assert!(rt.status_message().contains("view"));
    let spec = rt.shell().property_panel().active_spec().unwrap();
    assert!(!spec.is_valid());
    assert!(spec.diagnostics.iter().any(|d| {
        d.severity == oblikovati_foundation::Severity::Error
            && d.code == "panel.field"
            && d.message.contains("bogus")
    }));
}

#[test]
fn sliceless_assembly_field_variant_mismatch_reports_type_error() {
    let _guard = lock_gui_runtime();
    let (mut rt, _, _) = setup_assembly_panel_runtime();
    rt.start_command("Assembly.Constraint").unwrap();
    set_panel_field(&mut rt, "offset", PanelValue::Toggle(true));
    assert!(rt.status_message().contains("invalid value"));
    assert!(rt.status_message().contains("offset"));
    assert!(rt.status_message().contains("PanelValue::Expression"));
    assert!(!rt.status_message().contains("unknown assembly panel field"));
    let spec = rt.shell().property_panel().active_spec().unwrap();
    assert!(!spec.is_valid());
    assert!(spec.diagnostics.iter().any(|d| {
        d.severity == oblikovati_foundation::Severity::Error
            && d.code == "panel.field"
            && d.message.contains("PanelValue::Expression")
    }));
}

#[test]
fn sliceless_assembly_field_errors_do_not_accumulate_stale_diagnostics() {
    let _guard = lock_gui_runtime();
    let (mut rt, _, _) = setup_assembly_panel_runtime();
    rt.start_command("Assembly.BOM").unwrap();
    set_panel_field(&mut rt, "bogus_one", PanelValue::Text("x".into()));
    set_panel_field(&mut rt, "bogus_two", PanelValue::Text("y".into()));
    let diags = &rt
        .shell()
        .property_panel()
        .active_spec()
        .unwrap()
        .diagnostics;
    let field_errs: Vec<_> = diags.iter().filter(|d| d.code == "panel.field").collect();
    assert_eq!(field_errs.len(), 1);
    assert!(field_errs[0].message.contains("bogus_two"));
}

#[test]
fn start_command_assembly_place_sets_component_path_and_commits_ok() {
    let _guard = lock_gui_runtime();
    let (mut rt, part_id, _) = setup_assembly_panel_runtime();
    rt.start_command("Assembly.Place").unwrap();
    set_panel_field(
        &mut rt,
        "component_path",
        PanelValue::Text(part_id.to_string()),
    );
    set_panel_field(&mut rt, "grounded", PanelValue::Toggle(true));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    assert_eq!(rt.active_assembly_panel(), None);
    assert!(!rt.shell().property_panel().is_open());
    assert!(rt.status_message().contains("Placed"));
}

#[test]
fn start_command_assembly_replace_picks_occurrence_and_commits_ok() {
    let _guard = lock_gui_runtime();
    let (mut rt, part_id, _) = setup_assembly_panel_runtime();
    rt.start_command("Assembly.Replace").unwrap();
    let one = PanelValue::Selection(vec!["occurrence/1".into()]);
    set_panel_field(&mut rt, "occurrence", one);
    set_panel_field(
        &mut rt,
        "replacement_path",
        PanelValue::Text(part_id.to_string()),
    );
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    assert_eq!(rt.active_assembly_panel(), None);
    assert!(!rt.shell().property_panel().is_open());
    assert!(rt.status_message().contains("Replaced"));
}

fn offset_unit_state(
    rt: &DesktopRuntime<MemoryDocumentFiles>,
) -> (oblikovati_foundation::Dimension, String) {
    let spec = rt.shell().property_panel().active_spec().unwrap();
    spec.sections
        .iter()
        .flat_map(|s| s.controls.iter())
        .find_map(|c| match c {
            oblikovati_command_core::PanelControlSpec::QuantityInput {
                id,
                dimension,
                expression,
                ..
            } if id == "offset" => Some((*dimension, expression.clone())),
            _ => None,
        })
        .expect("offset control")
}
