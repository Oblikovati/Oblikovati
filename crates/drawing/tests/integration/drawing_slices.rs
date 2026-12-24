// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for the `oblikovati-drawing` Bounded Context:
//! - D3 regression: exact `martensite-tkhlr` HLR Base View, Section View, Shaded View, and Detail View
//!   projection over a `PartDocument` containing `Extrude + Revolve + Fillet + Chamfer + Hole + Shell`
//! - Assembly-to-Drawing HLR projection over `EvaluatedAssembly`
//! - `DrawingDocument` `foundation::Document` + `EditHistory` + `DrawingCodec` `.opd` round-trip
//! - `DrawingCommandSlice` `CommandSlice` + `FeatureSlice` + `drawing.*` wire dispatch

use crate::d3_hlr_projection::build_complex_d3_part;
use oblikovati_api::wire::{
    AddBaseViewArgs, AddDefaultBorderArgs, AddDrawingNoteArgs, AddSheetArgs, AnnotationResult,
    DeleteAnnotationArgs, DeleteViewArgs, ListDrawingAnnotationsResult, ListDrawingViewsResult,
    ListSheetsResult, METHOD_DRAWING_ADD_DEFAULT_BORDER, METHOD_DRAWING_ADD_SHEET,
    METHOD_DRAWING_ANNOTATIONS_ADD_NOTE, METHOD_DRAWING_ANNOTATIONS_DELETE,
    METHOD_DRAWING_ANNOTATIONS_LIST, METHOD_DRAWING_LIST_SHEETS, METHOD_DRAWING_REMOVE_SHEET,
    METHOD_DRAWING_SET_ACTIVE_SHEET, METHOD_DRAWING_SET_MODEL_REFERENCE,
    METHOD_DRAWING_SET_SHEET_REVISION, METHOD_DRAWING_SET_TITLE_BLOCK,
    METHOD_DRAWING_STYLES_GET_ACTIVE_STYLE, METHOD_DRAWING_STYLES_LIST_STANDARDS,
    METHOD_DRAWING_STYLES_SET_STANDARD, METHOD_DRAWING_VIEWS_ADD_BASE, METHOD_DRAWING_VIEWS_DELETE,
    METHOD_DRAWING_VIEWS_LIST, METHOD_DRAWING_VIEWS_ROTATE, METHOD_DRAWING_VIEWS_SET_LABEL,
    RemoveSheetArgs, RotateViewArgs, SetActiveSheetArgs, SetModelReferenceArgs,
    SetSheetRevisionArgs, SetStandardArgs, SetTitleBlockArgs, SetViewLabelArgs, SheetResult,
    StandardStyleResult, ViewResult,
};
use oblikovati_command_core::{
    CommandSlice, CommandToken, FeatureSlice, PanelValue, Surface, ToolLaunchMode, ToolPick,
    ToolStepOutcome,
};
use oblikovati_drawing::{
    DRAWING_COMMAND_METHODS, DrawingCodec, DrawingCommandKind, DrawingCommandSlice,
    DrawingDocument, DrawingProjectionService, SavedDrawingView, SavedDrawingViews,
};
use oblikovati_foundation::{
    Document, DocumentId, DocumentKind, EditHistory, FeatureId, ParameterId,
};
use std::collections::BTreeSet;

#[test]
fn drawing_document_codec_and_command_slices_roundtrip_wire_and_tools() {
    assert_eq!(DRAWING_COMMAND_METHODS.len(), 9);
    let evaluated = build_complex_d3_part();

    // Document + EditHistory contract.
    let doc = DrawingDocument::with_id(DocumentId::new(720).unwrap(), "MainDrawing");
    assert_eq!(doc.kind(), DocumentKind::Drawing);
    let mut history = EditHistory::new(doc, 16);
    {
        let tx = history.begin_transaction().unwrap();
        tx.set_model_reference("complex.opd").unwrap();
        tx.on_parameters_changed(&[ParameterId::new(1).unwrap()])
            .unwrap();
    }
    history.commit().unwrap();
    assert_eq!(history.current().model_reference(), "complex.opd");

    // Exhaustive DrawingCommandSlice surfaces & InteractiveTool.
    let mut ids = BTreeSet::new();
    for kind in DrawingCommandKind::ALL {
        let slice = DrawingCommandSlice::new(*kind);
        let Surface::Provided(desc) = slice.command_descriptor() else {
            panic!("expected command_descriptor");
        };
        assert!(ids.insert(desc.id.clone()));
        assert!(matches!(slice.bindable_operations(), Surface::Provided(_)));
        assert!(matches!(slice.command_bar_grammar(), Surface::Provided(_)));
        assert!(matches!(slice.ui_panel_spec(), Surface::Provided(_)));
        assert!(matches!(slice.wire_handler(), Surface::Provided(w) if !w.is_empty()));
        assert!(matches!(slice.codec(), Surface::Provided(_)));
        let Surface::Provided(mut tool) = slice.start_tool(ToolLaunchMode::Create) else {
            panic!("expected tool");
        };
        let _ = tool.on_viewport_pick(ToolPick::Point2D([100.0, 100.0]));
        let _ = tool.on_viewport_pick(ToolPick::Point2D([200.0, 100.0]));
        // A cutting line, a fence, and a slice line need two more clicks.
        let _ = tool.on_viewport_pick(ToolPick::Point2D([200.0, 140.0]));
        let _ = tool.on_viewport_pick(ToolPick::Point2D([260.0, 120.0]));
        if *kind == DrawingCommandKind::BaseView {
            let _ = tool.on_command_token(&CommandToken::Value(2.0));
            let _ = tool.on_command_token(&CommandToken::Keyword("ISO".into()));
            let _ = tool.on_panel_edit("scale", PanelValue::Expression("2".into()));
        }
        if *kind == DrawingCommandKind::CreateSheetFormat {
            let _ = tool.on_panel_edit("name", PanelValue::Text("Shop".into()));
        }
        if [DrawingCommandKind::AddNote, DrawingCommandKind::LeaderText].contains(kind) {
            let _ = tool.on_panel_edit("text", PanelValue::Text("Deburr".into()));
        }
        let ended = tool.on_enter();
        assert!(
            matches!(ended, ToolStepOutcome::Committed { .. }),
            "{kind:?}: {ended:?}"
        );
    }

    // Wire round-trip across views, sheets, styles, and annotations.
    let mut wire_doc = DrawingDocument::with_id(DocumentId::new(721).unwrap(), "WireDrawing");
    let ref_req = serde_json::to_string(&SetModelReferenceArgs {
        full_document_name: "complex.opd".into(),
    })
    .unwrap();
    let _ = DrawingCommandSlice::dispatch_wire(
        &mut wire_doc,
        Some(&evaluated),
        METHOD_DRAWING_SET_MODEL_REFERENCE,
        &ref_req,
    )
    .unwrap();

    let add_view_req = serde_json::to_string(&AddBaseViewArgs {
        name: "Front".into(),
        orientation: "front".into(),
        scale: 1.0,
        style: "hiddenLine".into(),
        center_xmm: 150.0,
        center_ymm: 140.0,
    })
    .unwrap();
    let added: ViewResult = serde_json::from_str(
        &DrawingCommandSlice::dispatch_wire(
            &mut wire_doc,
            Some(&evaluated),
            METHOD_DRAWING_VIEWS_ADD_BASE,
            &add_view_req,
        )
        .unwrap(),
    )
    .unwrap();
    assert!(added.view.visible_count > 0);
    assert!(added.view.hidden_count > 0);

    let rot_req = serde_json::to_string(&RotateViewArgs {
        name: "Front".into(),
        angle_deg: 90.0,
    })
    .unwrap();
    let rotated: ViewResult = serde_json::from_str(
        &DrawingCommandSlice::dispatch_wire(
            &mut wire_doc,
            Some(&evaluated),
            METHOD_DRAWING_VIEWS_ROTATE,
            &rot_req,
        )
        .unwrap(),
    )
    .unwrap();
    assert!((rotated.view.rotation_deg - 90.0).abs() < 1.0e-9);

    let lbl_req = serde_json::to_string(&SetViewLabelArgs {
        name: "Front".into(),
        text: Some(Box::new("FRONT ELEVATION".into())),
        show_label: Some(Box::new(true)),
        show_name: Some(Box::new(true)),
        show_scale: Some(Box::new(true)),
        label_xmm: Some(Box::new(155.0)),
        label_ymm: Some(Box::new(120.0)),
    })
    .unwrap();
    let _ = DrawingCommandSlice::dispatch_wire(
        &mut wire_doc,
        Some(&evaluated),
        METHOD_DRAWING_VIEWS_SET_LABEL,
        &lbl_req,
    )
    .unwrap();
    assert_eq!(
        wire_doc.sheets()[0].views[0].label_position_mm(),
        [155.0, 120.0]
    );

    let listed: ListDrawingViewsResult = serde_json::from_str(
        &DrawingCommandSlice::dispatch_wire(
            &mut wire_doc,
            Some(&evaluated),
            METHOD_DRAWING_VIEWS_LIST,
            "{}",
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(listed.views.unwrap().len(), 1);

    // Sheets + styles + annotations wire methods.
    let sheet_req = serde_json::to_string(&AddSheetArgs {
        name: "Sheet:2".into(),
        size: "a4".into(),
        orientation: "landscape".into(),
        width_mm: 0.0,
        height_mm: 0.0,
    })
    .unwrap();
    let added_sheet: SheetResult = serde_json::from_str(
        &DrawingCommandSlice::dispatch_wire(
            &mut wire_doc,
            None,
            METHOD_DRAWING_ADD_SHEET,
            &sheet_req,
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(added_sheet.sheet.name, "Sheet:2");

    let active_req = serde_json::to_string(&SetActiveSheetArgs {
        name: "Sheet:1".into(),
    })
    .unwrap();
    let _ = DrawingCommandSlice::dispatch_wire(
        &mut wire_doc,
        None,
        METHOD_DRAWING_SET_ACTIVE_SHEET,
        &active_req,
    )
    .unwrap();
    let tb_req = serde_json::to_string(&SetTitleBlockArgs {
        sheet: String::new(),
        location: "bottomRight".into(),
    })
    .unwrap();
    let _ = DrawingCommandSlice::dispatch_wire(
        &mut wire_doc,
        None,
        METHOD_DRAWING_SET_TITLE_BLOCK,
        &tb_req,
    )
    .unwrap();
    let rev_req = serde_json::to_string(&SetSheetRevisionArgs {
        sheet: String::new(),
        revision: "B".into(),
    })
    .unwrap();
    let _ = DrawingCommandSlice::dispatch_wire(
        &mut wire_doc,
        None,
        METHOD_DRAWING_SET_SHEET_REVISION,
        &rev_req,
    )
    .unwrap();
    let border_req = serde_json::to_string(&AddDefaultBorderArgs {
        sheet: String::new(),
        h_zones: 4,
        v_zones: 3,
        h_label_mode: "numeric".into(),
        v_label_mode: "alphabetical".into(),
    })
    .unwrap();
    let _ = DrawingCommandSlice::dispatch_wire(
        &mut wire_doc,
        None,
        METHOD_DRAWING_ADD_DEFAULT_BORDER,
        &border_req,
    )
    .unwrap();

    let _ = DrawingCommandSlice::dispatch_wire(
        &mut wire_doc,
        None,
        METHOD_DRAWING_STYLES_LIST_STANDARDS,
        "{}",
    )
    .unwrap();
    let std_req = serde_json::to_string(&SetStandardArgs {
        standard: "ansi".into(),
    })
    .unwrap();
    let set_style: StandardStyleResult = serde_json::from_str(
        &DrawingCommandSlice::dispatch_wire(
            &mut wire_doc,
            None,
            METHOD_DRAWING_STYLES_SET_STANDARD,
            &std_req,
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(set_style.style.standard, "ansi");
    assert_eq!(set_style.style.dimension.unit, "in");
    let active_style: StandardStyleResult = serde_json::from_str(
        &DrawingCommandSlice::dispatch_wire(
            &mut wire_doc,
            None,
            METHOD_DRAWING_STYLES_GET_ACTIVE_STYLE,
            "{}",
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(active_style.style.standard, "ansi");
    assert_eq!(active_style.style.text.font_name, "Arial");
    assert!(active_style.style.line.weight_mm > 0.0);

    let note_req = serde_json::to_string(&AddDrawingNoteArgs {
        name: "NOTE:1".into(),
        text: "BREAK ALL SHARP EDGES".into(),
        xmm: 50.0,
        ymm: 50.0,
        leader_xmm: 40.0,
        leader_ymm: 40.0,
    })
    .unwrap();
    let note: AnnotationResult = serde_json::from_str(
        &DrawingCommandSlice::dispatch_wire(
            &mut wire_doc,
            None,
            METHOD_DRAWING_ANNOTATIONS_ADD_NOTE,
            &note_req,
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(note.annotation.kind, "drawingNote");
    assert_eq!(note.annotation.tag, "BREAK ALL SHARP EDGES");
    let notes: ListDrawingAnnotationsResult = serde_json::from_str(
        &DrawingCommandSlice::dispatch_wire(
            &mut wire_doc,
            None,
            METHOD_DRAWING_ANNOTATIONS_LIST,
            "{}",
        )
        .unwrap(),
    )
    .unwrap();
    let listed_notes = notes.annotations.unwrap();
    assert_eq!(listed_notes.len(), 1);
    assert_eq!(listed_notes[0].kind, "drawingNote");
    assert_eq!(listed_notes[0].tag, "BREAK ALL SHARP EDGES");
    let del_note = serde_json::to_string(&DeleteAnnotationArgs {
        name: note.annotation.name,
    })
    .unwrap();
    let after_del_note: ListDrawingAnnotationsResult = serde_json::from_str(
        &DrawingCommandSlice::dispatch_wire(
            &mut wire_doc,
            None,
            METHOD_DRAWING_ANNOTATIONS_DELETE,
            &del_note,
        )
        .unwrap(),
    )
    .unwrap();
    assert!(after_del_note.annotations.is_none());

    // DrawingCodec round-trip including SavedDrawingViews stream.
    let projected =
        DrawingProjectionService::project_part(&wire_doc.sheets()[0].views[0], &evaluated).unwrap();
    let saved_views = SavedDrawingViews {
        version: SavedDrawingViews::VERSION,
        drawing_recipe: wire_doc.recipe().clone(),
        views: vec![SavedDrawingView {
            sheet: "Sheet:1".into(),
            view: "Front".into(),
            lines: projected.lines,
        }],
    };
    let pkg = DrawingCodec::encode(&wire_doc, Some(&saved_views)).unwrap();
    let expected_id = DocumentId::new(721).unwrap();
    let decoded = DrawingCodec::decode(expected_id, &pkg).unwrap();
    assert_eq!(decoded, wire_doc);
    assert_eq!(decoded.base().id(), expected_id);
    let restored_views = DrawingCodec::decode_saved_views(&pkg, &decoded)
        .unwrap()
        .unwrap();
    assert_eq!(restored_views, saved_views);

    // FeatureSlice::codec + evaluate.
    let slice = DrawingCommandSlice::new(DrawingCommandKind::BaseView);
    let Surface::Provided(codec) = slice.codec() else {
        panic!("expected codec");
    };
    let encoded_recipe = (codec.encode)(wire_doc.recipe()).unwrap();
    let decoded_recipe = (codec.decode)(&encoded_recipe).unwrap();
    let mut ctx = (&wire_doc, &evaluated);
    let Surface::Provided(eval_res) =
        slice.evaluate(FeatureId::new(1).unwrap(), &decoded_recipe, &mut ctx)
    else {
        panic!("expected evaluate");
    };
    assert_eq!(eval_res.unwrap().len(), 1);

    // Delete view and remove second sheet.
    let del_view = serde_json::to_string(&DeleteViewArgs {
        name: "Front".into(),
    })
    .unwrap();
    let views_after: ListDrawingViewsResult = serde_json::from_str(
        &DrawingCommandSlice::dispatch_wire(
            &mut wire_doc,
            None,
            METHOD_DRAWING_VIEWS_DELETE,
            &del_view,
        )
        .unwrap(),
    )
    .unwrap();
    assert!(views_after.views.is_none());
    let rem_sheet = serde_json::to_string(&RemoveSheetArgs {
        name: "Sheet:2".into(),
    })
    .unwrap();
    let sheets_after: ListSheetsResult = serde_json::from_str(
        &DrawingCommandSlice::dispatch_wire(
            &mut wire_doc,
            None,
            METHOD_DRAWING_REMOVE_SHEET,
            &rem_sheet,
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(sheets_after.sheets.unwrap().len(), 1);
    let _ =
        DrawingCommandSlice::dispatch_wire(&mut wire_doc, None, METHOD_DRAWING_LIST_SHEETS, "{}")
            .unwrap();
}

const VIEW_MAKERS: [&str; 5] = [
    "Drawing.BaseView",
    "Drawing.ProjectedView",
    "Drawing.SectionView",
    "Drawing.DetailView",
    "Drawing.AuxiliaryView",
];

#[test]
fn all_nine_drawing_view_commands_resolve_clean_panel_specs() {
    for command_id in [
        "Drawing.BaseView",
        "Drawing.ProjectedView",
        "Drawing.SectionView",
        "Drawing.DetailView",
        "Drawing.AuxiliaryView",
        "Drawing.BreakView",
        "Drawing.BreakOutView",
        "Drawing.SliceView",
        "Drawing.OverlayView",
    ] {
        let slice = DrawingCommandSlice::from_command_id(command_id)
            .unwrap_or_else(|| panic!("missing drawing slice for {command_id}"));
        let Surface::Provided(panel) = slice.ui_panel_spec() else {
            panic!("missing ui_panel_spec for {command_id}");
        };
        assert_eq!(panel.command_id, command_id);
        assert!(!panel.sections.is_empty());
        let edit = DrawingCommandSlice::panel_spec_for_command(
            command_id,
            ToolLaunchMode::Edit {
                target_id: oblikovati_foundation::FeatureId::new(1).unwrap(),
            },
        )
        .expect("edit panel spec");
        // One editor changes each view that a command puts on the sheet.
        let is_view = VIEW_MAKERS.contains(&command_id);
        assert_eq!(edit.title == "Drawing View", is_view, "{edit:?}");
        assert_eq!(edit.title.starts_with("Edit "), !is_view, "{edit:?}");
    }
}
