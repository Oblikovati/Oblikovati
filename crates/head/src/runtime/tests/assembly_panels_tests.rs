// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `DesktopRuntime` declarative Assembly panels, command launch, viewport picks,
//! and OK/Apply/Cancel lifecycle (#4302).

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
    let mut rt = setup_assembly_panel_runtime();
    verify_constraint_apply_and_ok(&mut rt);
    verify_all_assembly_panel_specs_and_cancel(&mut rt);
    rt.open_assembly_panel(
        AssemblyPanelKind::Pattern,
        ToolLaunchMode::Edit {
            target_id: oblikovati_foundation::FeatureId::new(1).unwrap(),
        },
    );
    assert_eq!(rt.active_assembly_panel(), Some(AssemblyPanelKind::Pattern));
    assert_eq!(rt.cancel_assembly_panel(), AssemblyViewportAction::Cancel);
}

fn setup_assembly_panel_runtime() -> DesktopRuntime<MemoryDocumentFiles> {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    let mut guids = DesktopGuidSource::default();
    rt.workspace_mut()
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
            oblikovati_api::wire::METHOD_ASSEMBLY_ADD_VIRTUAL,
            serde_json::json!({ "name": name }),
        );
    }
    rt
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
    assert_eq!(
        rt.handle_assembly_occurrence_pick(1, "face:0"),
        AssemblyViewportAction::PickGeometry {
            kind: AssemblyPanelKind::Constraint,
            occurrence_id: 1,
            entity: "face:0".into(),
        }
    );
    assert_eq!(
        rt.handle_assembly_occurrence_pick(2, "face:1"),
        AssemblyViewportAction::PickGeometry {
            kind: AssemblyPanelKind::Constraint,
            occurrence_id: 2,
            entity: "face:1".into(),
        }
    );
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

#[test]
fn sliceless_assembly_panel_field_change_preserves_ok_and_apply() {
    let _guard = lock_gui_runtime();
    let mut rt = setup_assembly_panel_runtime();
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
    let (mut rt, part_id) = setup_place_ground_runtime();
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

fn setup_place_ground_runtime() -> (DesktopRuntime<MemoryDocumentFiles>, u64) {
    let mut rt = setup_assembly_panel_runtime();
    let mut guids = DesktopGuidSource::default();
    let part_id = rt
        .workspace_mut()
        .create_document(DocumentKind::Part, "Bracket", "0.170.0", &mut guids)
        .unwrap();
    let asm_id = rt
        .workspace()
        .documents()
        .iter()
        .find_map(|(&id, d)| (d.kind() == DocumentKind::Assembly).then_some(id))
        .unwrap();
    rt.workspace_mut().set_active_document(asm_id).unwrap();
    (rt, part_id.raw())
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
    let mut rt = setup_assembly_panel_runtime();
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
    let mut rt = setup_assembly_panel_runtime();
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
    let mut rt = setup_assembly_panel_runtime();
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
    let mut rt = setup_assembly_panel_runtime();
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
    let mut rt = setup_assembly_panel_runtime();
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
    let (mut rt, part_id) = setup_place_ground_runtime();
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
    let (mut rt, part_id) = setup_place_ground_runtime();
    rt.start_command("Assembly.Replace").unwrap();
    let _ = rt.handle_assembly_occurrence_pick(1, "body:0");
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
