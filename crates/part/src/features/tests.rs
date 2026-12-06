// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for exhaustive `PartFeatureKind` / `PartFeatureSlice`, `PartInteractiveTool`,
//! recipe codec, keyboard routing modifier rules, and wire error handling.

use super::{PartFeatureKind, PartFeatureSlice};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        work_axis::WorkAxisLine,
        work_geometry::DatumLength,
        work_plane::{WorkPlaneDistance, WorkPlaneReference},
    },
};
use oblikovati_api::{
    types::{BASE_ENVIRONMENT, WORK_PLANE_OFFSET, WORK_REF_XY_PLANE},
    wire::{
        CreateWorkPlaneArgs, METHOD_WORK_AXES_LIST, METHOD_WORK_PLANES_CREATE,
        METHOD_WORK_PLANES_LIST, METHOD_WORK_PLANES_REDEFINE, METHOD_WORK_POINTS_LIST,
        RedefineWorkPlaneArgs, ScalarEdit,
    },
};
use oblikovati_command_core::{
    CommandSlice, CommandToken, FeatureSlice, KeyInputEvent, KeyModifiers, KeyboardRouter,
    PanelValue, PhysicalKey, RouteDecision, RouterContext, ShortcutChord, ToolLaunchMode, ToolPick,
    ToolStepOutcome,
};
use oblikovati_foundation::{DocumentId, FeatureId};
use oblikovati_sketch::WorkPlaneOrigin;
use std::collections::BTreeSet;

fn test_doc() -> PartDocument {
    PartDocument::new(DocumentId::new(901).unwrap(), "SliceUnitPart")
}

#[test]
fn all_24_kinds_have_unique_ids_aliases_and_zero_not_applicable_surfaces() {
    assert_eq!(PartFeatureKind::ALL.len(), 24);
    let mut ids = BTreeSet::new();
    let mut aliases = BTreeSet::new();
    let mut words = BTreeSet::new();
    for &kind in PartFeatureKind::ALL {
        let slice = PartFeatureSlice::new(kind);
        assert_eq!(slice.kind(), kind);
        let desc = slice
            .command_descriptor()
            .into_option()
            .expect("descriptor");
        let ops = slice.bindable_operations().into_option().expect("bindings");
        let grammar = slice.command_bar_grammar().into_option().expect("grammar");
        let panel = slice.ui_panel_spec().into_option().expect("panel");
        let tool = slice
            .start_tool(ToolLaunchMode::Create)
            .into_option()
            .expect("tool");
        let wire = slice.wire_handler().into_option().expect("wire");
        let _codec = slice.codec().into_option().expect("codec");

        assert!(ids.insert(desc.id.clone()), "duplicate id {}", desc.id);
        assert!(
            aliases.insert(desc.alias.to_ascii_uppercase()),
            "duplicate alias {}",
            desc.alias
        );
        assert!(
            words.insert(grammar.primary_word.to_ascii_uppercase()),
            "duplicate primary word {}",
            grammar.primary_word
        );
        assert!(!ops.is_empty());
        assert!(!panel.sections.is_empty());
        assert_eq!(tool.command_id(), desc.id);
        assert!(!wire.is_empty());
        for ep in wire {
            assert!(ep.invoke("{}").is_err(), "host endpoint must fail closed");
        }
    }
}

#[test]
fn bare_e_and_r_shortcuts_are_rejected_while_aliases_and_modified_chords_route() {
    assert!(ShortcutChord::parse("E").is_err());
    assert!(ShortcutChord::parse("R").is_err());
    assert_eq!(PartFeatureKind::Extrude.alias(), "E");
    assert_eq!(PartFeatureKind::Revolve.alias(), "R");
    assert_eq!(PartFeatureKind::Fillet.alias(), "F");
    assert_eq!(PartFeatureKind::Hole.alias(), "H");

    let mut router = KeyboardRouter::new();
    PartFeatureSlice::register_bindings(&mut router).expect("register part bindings");
    let ctx = RouterContext {
        active_environment: BASE_ENVIRONMENT,
        ..Default::default()
    };

    let bare_e = KeyInputEvent {
        key: PhysicalKey::E,
        modifiers: KeyModifiers::default(),
        text: Some('e'),
        pressed: true,
        repeat: false,
    };
    assert!(matches!(
        router.route(&bare_e, &ctx),
        RouteDecision::BeginCommandTyping { .. }
    ));

    let shift_e = KeyInputEvent {
        key: PhysicalKey::E,
        modifiers: KeyModifiers {
            shift: true,
            ..Default::default()
        },
        text: None,
        pressed: true,
        repeat: false,
    };
    assert!(matches!(
        router.route(&shift_e, &ctx),
        RouteDecision::InvokeOperation { ref operation_id, .. }
            if operation_id == "Create.Extrude"
    ));

    let shift_r = KeyInputEvent {
        key: PhysicalKey::R,
        modifiers: KeyModifiers {
            shift: true,
            ..Default::default()
        },
        text: None,
        pressed: true,
        repeat: false,
    };
    assert!(matches!(
        router.route(&shift_r, &ctx),
        RouteDecision::InvokeOperation { ref operation_id, .. }
            if operation_id == "Create.Revolve"
    ));
}

#[test]
fn interactive_tool_validates_picks_panel_edits_tokens_enter_and_escape() {
    let slice = PartFeatureSlice::new(PartFeatureKind::Extrude);
    let mut tool = slice
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    assert!(!tool.dimension_input_focused());
    assert!(matches!(tool.on_enter(), ToolStepOutcome::Rejected { .. }));
    assert!(matches!(
        tool.on_panel_edit("unknown_field", PanelValue::Toggle(true)),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(matches!(
        tool.on_panel_edit("distance", PanelValue::Toggle(true)),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(matches!(
        tool.on_command_token(&CommandToken::Value(-5.0)),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(matches!(
        tool.on_command_token(&CommandToken::Keyword("BOGUS".into())),
        ToolStepOutcome::Rejected { .. }
    ));

    assert!(matches!(
        tool.on_viewport_pick(ToolPick::Entity {
            id: "profile:1".into(),
            role: "profile".into(),
        }),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(tool.dimension_input_focused());
    assert!(matches!(
        tool.on_command_token(&CommandToken::Value(25.0)),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(
        tool.on_command_token(&CommandToken::Keyword("Cut".into())),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(
        tool.on_panel_edit("taper", PanelValue::Expression("5 deg".into())),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(tool.on_enter(), ToolStepOutcome::Committed { .. }));
    assert!(!tool.dimension_input_focused());

    let mut cancel_tool = slice
        .start_tool(ToolLaunchMode::Create)
        .into_option()
        .unwrap();
    assert!(matches!(
        cancel_tool.on_escape(),
        ToolStepOutcome::Cancelled { .. }
    ));
}

#[test]
fn feature_slice_codec_and_evaluate_enforce_kind_and_roundtrip() {
    let slice = PartFeatureSlice::new(PartFeatureKind::WorkPlaneOffset);
    let codec = slice.codec().into_option().unwrap();
    let def = PartFeatureDefinition::Offset {
        base: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
        distance: WorkPlaneDistance::Constant(2.5),
    };
    let bytes = codec.encode_recipe(&def).expect("encode offset plane");
    let decoded = codec.decode_recipe(&bytes).expect("decode offset plane");
    assert_eq!(decoded, def);

    let mut doc = test_doc();
    let mut eval = PartEvaluationService::new();
    let fid = FeatureId::new(1).unwrap();
    let wrong = PartFeatureDefinition::Point([
        DatumLength::Constant(1.0),
        DatumLength::Constant(2.0),
        DatumLength::Constant(3.0),
    ]);
    assert!(
        slice
            .evaluate(fid, &wrong, &mut (&mut doc, &mut eval))
            .into_option()
            .unwrap()
            .is_err()
    );
    let out = slice
        .evaluate(fid, &def, &mut (&mut doc, &mut eval))
        .into_option()
        .unwrap()
        .expect("evaluate offset plane");
    assert_eq!(out.health().len(), 1);
}

#[test]
fn wire_redefine_and_list_datums_and_reject_unknown_method() {
    let mut doc = test_doc();
    let mut eval = PartEvaluationService::new();
    assert!(PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, "unknown.method", "{}").is_err());

    let req = serde_json::to_string(&CreateWorkPlaneArgs {
        kind: WORK_PLANE_OFFSET.0.into_owned(),
        refs: Some(vec![WORK_REF_XY_PLANE.into()]),
        offset: "2.0".into(),
        ..CreateWorkPlaneArgs::default()
    })
    .unwrap();
    let created =
        PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_WORK_PLANES_CREATE, &req)
            .expect("create offset plane");
    let created_val: serde_json::Value = serde_json::from_str(&created).unwrap();
    let idx = created_val["index"].as_i64().unwrap();

    let redef = serde_json::to_string(&RedefineWorkPlaneArgs {
        index: idx,
        scalars: Some(vec![ScalarEdit {
            index: 0,
            value: "4.5".into(),
        }]),
        ..RedefineWorkPlaneArgs::default()
    })
    .unwrap();
    let redefined =
        PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_WORK_PLANES_REDEFINE, &redef)
            .expect("redefine offset plane");
    assert!(redefined.contains("4.5"));

    let _ = doc
        .append_feature(
            "Axis1",
            PartFeatureDefinition::Axis(
                WorkAxisLine::new([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]).unwrap(),
            ),
        )
        .unwrap();
    let _ = doc
        .append_feature(
            "Pt1",
            PartFeatureDefinition::Point([
                DatumLength::Constant(1.0),
                DatumLength::Constant(0.0),
                DatumLength::Constant(0.0),
            ]),
        )
        .unwrap();
    assert!(
        PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_WORK_PLANES_LIST, "{}").is_ok()
    );
    assert!(
        PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_WORK_AXES_LIST, "{}").is_ok()
    );
    assert!(
        PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_WORK_POINTS_LIST, "{}").is_ok()
    );
}
