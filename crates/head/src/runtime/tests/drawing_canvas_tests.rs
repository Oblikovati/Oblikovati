// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `DesktopRuntime` declarative drawing panels, view-kind resolution,
//! AccessKit drawing panel semantics, and work-plane sketch creation (#4301).

use super::*;
use oblikovati_api::{
    types::{
        BASE_VIEW_FRONT, DRAWING_VIEW_BASE, DRAWING_VIEW_PROJECTED, WORK_PLANE_OFFSET,
        WORK_REF_XY_PLANE,
    },
    wire::{
        AddSectionViewArgs, CreateWorkPlaneArgs, CreateWorkPlaneResult,
        METHOD_DRAWING_VIEWS_ADD_SECTION, METHOD_WORK_PLANES_CREATE,
    },
};
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_drawing::DrawingBaseViewDefinition;
use oblikovati_foundation::{DocumentKind, DomainError};
use oblikovati_gui::{DrawingCanvasAction, DrawingPanelKind, DrawingViewHitBox};
use oblikovati_workspace::MemoryDocumentFiles;

fn add_named_view(
    rt: &mut DesktopRuntime<MemoryDocumentFiles>,
    doc_id: oblikovati_foundation::DocumentId,
    name: &str,
    kind: oblikovati_api::types::DrawingViewType,
    parent: Option<&str>,
    center: [f64; 2],
) {
    let mut def = DrawingBaseViewDefinition::new(name, BASE_VIEW_FRONT, 1.0, center).unwrap();
    def.kind = kind;
    def.parent_view = parent.map(str::to_owned);
    rt.workspace_mut()
        .edit_drawing(doc_id, "Add Drawing View", |doc| {
            doc.add_base_view_definition(0, def)
                .map_err(|e| DomainError::Validation {
                    subject: "drawing".into(),
                    expected: e.to_string(),
                })
        })
        .unwrap();
}

fn add_section_view(
    rt: &mut DesktopRuntime<MemoryDocumentFiles>,
    _doc_id: oblikovati_foundation::DocumentId,
    name: &str,
    parent: &str,
    center: [f64; 2],
) {
    let payload = serde_json::to_string(&AddSectionViewArgs {
        name: name.into(),
        parent_view: parent.into(),
        x1: 120.0,
        y1: 120.0,
        x2: 120.0,
        y2: 160.0,
        center_xmm: center[0],
        center_ymm: center[1],
        full_depth: true,
        ..AddSectionViewArgs::default()
    })
    .unwrap();
    rt.dispatch_wire(
        METHOD_DRAWING_VIEWS_ADD_SECTION,
        payload.as_bytes(),
        &mut || Err("no capture".into()),
    )
    .unwrap();
}

#[test]
fn desktop_runtime_opens_drawing_panels_routes_canvas_clicks_and_emits_accesskit_prompt() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    let mut guids = DesktopGuidSource::default();
    let doc_id = rt
        .workspace_mut()
        .create_document(DocumentKind::Drawing, "SheetTest", "0.170.0", &mut guids)
        .unwrap();
    rt.workspace_mut()
        .edit_drawing(doc_id, "Set Model Reference", |doc| {
            doc.set_model_reference("part.opd")
                .map_err(|e| DomainError::Validation {
                    subject: "drawing".into(),
                    expected: e.to_string(),
                })
        })
        .unwrap();
    add_named_view(
        &mut rt,
        doc_id,
        "Front",
        DRAWING_VIEW_BASE,
        None,
        [120.0, 140.0],
    );
    add_named_view(
        &mut rt,
        doc_id,
        "Right",
        DRAWING_VIEW_PROJECTED,
        Some("Front"),
        [240.0, 140.0],
    );
    add_section_view(&mut rt, doc_id, "Section A-A", "Front", [240.0, 60.0]);

    rt.set_drawing_view_hitboxes(vec![
        DrawingViewHitBox {
            name: "Front".into(),
            min_mm: [80.0, 100.0],
            max_mm: [160.0, 180.0],
        },
        DrawingViewHitBox {
            name: "Section A-A".into(),
            min_mm: [200.0, 20.0],
            max_mm: [280.0, 100.0],
        },
        DrawingViewHitBox {
            name: "MissingView".into(),
            min_mm: [10.0, 10.0],
            max_mm: [40.0, 40.0],
        },
    ]);

    rt.open_drawing_panel(DrawingPanelKind::SliceView, ToolLaunchMode::Create);
    assert_eq!(rt.active_drawing_panel(), Some(DrawingPanelKind::SliceView));
    assert_eq!(rt.active_drawing_prompt(), Some("Select the view to slice"));
    assert!(rt.shell().property_panel().is_open());

    let tree = rt.accessibility_tree([1280, 800]);
    assert!(
        tree.nodes.iter().any(|(_, n)| n.label() == Some("Slice")),
        "expected AccessKit Dialog node labeled Slice"
    );
    assert!(
        tree.nodes
            .iter()
            .any(|(_, n)| n.value() == Some("Select the view to slice")),
        "expected AccessKit Label node with drawing prompt"
    );

    assert_eq!(
        rt.handle_drawing_canvas_click([120.0, 140.0], false),
        Some(DrawingCanvasAction::SelectView {
            view_name: "Front".into(),
            sheet_mm: [120.0, 140.0],
        })
    );
    assert_eq!(
        rt.handle_drawing_canvas_click([120.0, 140.0], true),
        Some(DrawingCanvasAction::EditView {
            view_name: "Front".into(),
        })
    );
    assert_eq!(rt.active_drawing_panel(), Some(DrawingPanelKind::BaseView));

    // Double-clicking a Section view opens SectionView (not hardcoded BaseView).
    assert_eq!(
        rt.handle_drawing_canvas_click([240.0, 60.0], true),
        Some(DrawingCanvasAction::EditView {
            view_name: "Section A-A".into(),
        })
    );
    assert_eq!(
        rt.active_drawing_panel(),
        Some(DrawingPanelKind::SectionView)
    );

    // Direct edit_drawing_view returns typed sheet/view indices and panel kind (no bit-packed FeatureId).
    assert_eq!(
        rt.edit_drawing_view("Right").unwrap(),
        DrawingViewEditTarget {
            sheet_index: 0,
            view_index: 1,
            panel_kind: DrawingPanelKind::ProjectedView,
        }
    );
    assert_eq!(
        rt.edit_drawing_view("Section A-A").unwrap(),
        DrawingViewEditTarget {
            sheet_index: 0,
            view_index: 2,
            panel_kind: DrawingPanelKind::SectionView,
        }
    );

    // Double-clicking an unknown hitbox returns None and sets an explicit error without fabricating a view.
    assert_eq!(rt.handle_drawing_canvas_click([25.0, 25.0], true), None);
    assert!(rt.status_message().contains("MissingView"));
    assert!(rt.edit_drawing_view("Nonexistent").is_err());

    assert_eq!(rt.cancel_drawing_panel(), DrawingCanvasAction::Cancel);
    assert_eq!(rt.active_drawing_panel(), None);
    assert!(!rt.shell().property_panel().is_open());
}

#[test]
fn start_sketch_on_plane_supports_origin_and_custom_work_planes() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    let mut guids = DesktopGuidSource::default();
    rt.workspace_mut()
        .create_document(DocumentKind::Part, "PlaneSketches", "0.170.0", &mut guids)
        .unwrap();

    // Origin planes XY, XZ, YZ succeed.
    assert!(rt.start_sketch_on_plane("XY").is_ok());
    assert!(rt.start_sketch_on_plane("XZ").is_ok());
    assert!(rt.start_sketch_on_plane("YZ").is_ok());

    // Create a custom offset WorkPlane and start sketches by both custom name and plane/<id>.
    let wp_req = serde_json::to_vec(&CreateWorkPlaneArgs {
        kind: WORK_PLANE_OFFSET.0.into(),
        refs: Some(vec![WORK_REF_XY_PLANE.to_owned()]),
        offset: "15 mm".into(),
        ..Default::default()
    })
    .unwrap();
    let mut no_cap = || Err("no capture".to_owned());
    let wp_bytes = rt
        .dispatch_wire(METHOD_WORK_PLANES_CREATE, &wp_req, &mut no_cap)
        .unwrap();
    let created_wp: CreateWorkPlaneResult = serde_json::from_slice(&wp_bytes).unwrap();

    let by_name = rt.start_sketch_on_plane(&created_wp.name).unwrap();
    let by_ref = rt.start_sketch_on_plane(&created_wp.ref_).unwrap();
    assert_ne!(by_name, by_ref);

    // Unknown plane name returns an explicit error instead of silently falling back to XY.
    let err = rt.start_sketch_on_plane("NoSuchPlane").unwrap_err();
    assert!(err.contains("NoSuchPlane"), "{err}");
}

#[test]
fn gui_events_viewport_clicks_and_shell_actions_route_into_drawing_and_sketch_handlers() {
    use oblikovati_foundation::FeatureId;
    use oblikovati_gui::{
        DeclarativeGuiEvent, GuiDrawingSectionAction, GuiOriginPlaneKind, GuiShellAction,
    };
    use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};

    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    let mut guids = DesktopGuidSource::default();

    // 1. Part document: GuiShellAction::StartSketchOn & StartSketchOnWorkPlane route to start_sketch_on_plane.
    rt.workspace_mut()
        .create_document(DocumentKind::Part, "ShellSketchPart", "0.170.0", &mut guids)
        .unwrap();
    rt.handle_shell_action(&GuiShellAction::StartSketchOn(GuiOriginPlaneKind::Xy));
    assert_eq!(rt.status_message(), "Started sketch on XY");
    rt.handle_shell_action(&GuiShellAction::StartSketchOn(GuiOriginPlaneKind::Xz));
    assert_eq!(rt.status_message(), "Started sketch on XZ");

    let wp_req = serde_json::to_vec(&CreateWorkPlaneArgs {
        kind: WORK_PLANE_OFFSET.0.into(),
        refs: Some(vec![WORK_REF_XY_PLANE.to_owned()]),
        offset: "10 mm".into(),
        ..Default::default()
    })
    .unwrap();
    let mut no_cap = || Err("no capture".to_owned());
    let wp_bytes = rt
        .dispatch_wire(METHOD_WORK_PLANES_CREATE, &wp_req, &mut no_cap)
        .unwrap();
    let created_wp: CreateWorkPlaneResult = serde_json::from_slice(&wp_bytes).unwrap();
    let wp_num: u64 = created_wp
        .ref_
        .strip_prefix("plane/")
        .unwrap()
        .parse()
        .unwrap();
    rt.handle_shell_action(&GuiShellAction::StartSketchOnWorkPlane(
        oblikovati_model::feature::FeatureId(wp_num),
    ));
    assert!(rt.status_message().contains("Started sketch on plane/"));

    // 2. Drawing document: ExecuteCommand, EditFeature, Viewport clicks, and Drawing shell actions.
    let doc_id = rt
        .workspace_mut()
        .create_document(
            DocumentKind::Drawing,
            "ActionDrawing",
            "0.170.0",
            &mut guids,
        )
        .unwrap();
    rt.workspace_mut()
        .edit_drawing(doc_id, "Set Model Reference", |doc| {
            doc.set_model_reference("part.opd")
                .map_err(|e| DomainError::Validation {
                    subject: "drawing".into(),
                    expected: e.to_string(),
                })
        })
        .unwrap();
    add_named_view(
        &mut rt,
        doc_id,
        "Front",
        DRAWING_VIEW_BASE,
        None,
        [120.0, 140.0],
    );
    add_section_view(&mut rt, doc_id, "Section A-A", "Front", [240.0, 60.0]);
    rt.set_drawing_view_hitboxes(vec![
        DrawingViewHitBox {
            name: "Front".into(),
            min_mm: [80.0, 100.0],
            max_mm: [160.0, 180.0],
        },
        DrawingViewHitBox {
            name: "Section A-A".into(),
            min_mm: [200.0, 20.0],
            max_mm: [280.0, 100.0],
        },
    ]);

    // DeclarativeGuiEvent::ExecuteCommand -> open_drawing_panel (via slice spec, zero gui panel_spec).
    rt.handle_gui_event(&DeclarativeGuiEvent::ExecuteCommand(
        "Drawing.BaseView".into(),
    ));
    assert_eq!(rt.active_drawing_panel(), Some(DrawingPanelKind::BaseView));
    assert_eq!(
        rt.shell()
            .property_panel()
            .active_spec()
            .unwrap()
            .command_id,
        "Drawing.BaseView"
    );

    // DeclarativeGuiEvent::EditFeature -> edit_drawing_view (2nd view = Section A-A).
    rt.handle_gui_event(&DeclarativeGuiEvent::EditFeature(
        FeatureId::new(2).unwrap(),
    ));
    assert_eq!(
        rt.active_drawing_panel(),
        Some(DrawingPanelKind::SectionView)
    );
    assert_eq!(rt.status_message(), "Editing drawing view Section A-A");

    // Escape closes active drawing panel cleanly.
    rt.handle_gui_event(&DeclarativeGuiEvent::EscapeCommandLine);
    assert_eq!(rt.active_drawing_panel(), None);
    assert!(!rt.shell().property_panel().is_open());

    // GuiShellAction::DrawingSection -> open_drawing_panel(SectionView).
    rt.handle_shell_action(&GuiShellAction::DrawingSection(
        GuiDrawingSectionAction::Preview(None),
    ));
    assert_eq!(
        rt.active_drawing_panel(),
        Some(DrawingPanelKind::SectionView)
    );

    // Viewport left double-click on Front hitbox -> handle_drawing_canvas_click -> edit_drawing_view("Front").
    let click = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: true,
        position: [120, 140],
        modifiers: ViewportModifiers::default(),
    });
    rt.push_viewport_event(click);
    rt.push_viewport_event(click);
    let _ = rt.step_frame([1024, 640], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert_eq!(rt.active_drawing_panel(), Some(DrawingPanelKind::BaseView));
    assert_eq!(rt.status_message(), "Editing drawing view Front");
}
