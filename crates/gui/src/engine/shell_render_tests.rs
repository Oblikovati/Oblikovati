// SPDX-License-Identifier: GPL-2.0-only
//! Headless rendering coverage for active ribbon tabs, placements, orientation, and customization.

use super::*;
use crate::application::ribbon_display::{RibbonDisplay, RibbonPlacement};
use crate::ribbon::RibbonTab;
use crate::ribbon_command_layout::RibbonAppearance;
use oblikovati_api::types::{
    DOCUMENT_ASSEMBLY, DOCUMENT_DRAWING, DOCUMENT_PART, DOCUMENT_PRESENTATION,
};

fn base_request(
    doc_type: oblikovati_api::types::DocumentType,
    authoring: crate::GuiAuthoringContext,
) -> GuiFrameRequest {
    GuiFrameRequest {
        extent: [1920, 1080],
        events: Vec::new(),
        commands: GuiCommandState {
            document: Some(1),
            document_type: Some(doc_type),
            authoring,
            documents: vec![oblikovati_api::wire::DocumentInfo {
                id: 1,
                name: "Part1".into(),
                type_: match doc_type {
                    DOCUMENT_ASSEMBLY => "assembly",
                    DOCUMENT_DRAWING => "drawing",
                    DOCUMENT_PRESENTATION => "presentation",
                    _ => "part",
                }
                .into(),
                sub_type: String::new(),
                dirty: false,
                active: true,
                visible: true,
                express: false,
            }],
            undo_label: Some("Edit".into()),
            redo_label: Some("Edit".into()),
            extrude_available: true,
            sketch_delete_available: true,
            sketch_format_available: true,
            look_at_available: true,
            orientation_selection_available: true,
            view_axes: Some(crate::GuiViewAxes {
                right: [1.0, 0.0, 0.0],
                up: [0.0, 1.0, 0.0],
                toward: [0.0, 0.0, 1.0],
            }),
            viewport_coordinates: Some([12.5, -4.25]),
            viewport_zoom_percent: Some(100),
            ui_scale: Some(oblikovati_command_core::UiScaleOptions::default()),
            ..Default::default()
        },
        status: Some("Ready".into()),
        delta_seconds: 1.0 / 60.0,
        framebuffer_scale: [1.0, 1.0],
    }
}

#[test]
fn ribbon_renders_every_active_tab_appearance_and_placement() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let contexts: &[(
        oblikovati_api::types::DocumentType,
        crate::GuiAuthoringContext,
        bool,
        &[RibbonTab],
    )] = &[
        (
            DOCUMENT_PART,
            crate::GuiAuthoringContext::Part,
            false,
            &[
                RibbonTab::Model,
                RibbonTab::SheetMetal,
                RibbonTab::Inspect,
                RibbonTab::Tools,
                RibbonTab::Manage,
                RibbonTab::View,
                RibbonTab::GetStarted,
                RibbonTab::AdvancedSurfaces,
                RibbonTab::Freeform,
                RibbonTab::Repair,
                RibbonTab::Analysis,
            ],
        ),
        (
            DOCUMENT_PART,
            crate::GuiAuthoringContext::Sketch,
            false,
            &[RibbonTab::Sketch, RibbonTab::Inspect, RibbonTab::View],
        ),
        (
            DOCUMENT_PART,
            crate::GuiAuthoringContext::Part,
            true,
            &[RibbonTab::Sketch3D, RibbonTab::Inspect],
        ),
        (
            DOCUMENT_ASSEMBLY,
            crate::GuiAuthoringContext::OtherDocument,
            false,
            &[
                RibbonTab::Assemble,
                RibbonTab::Inspect,
                RibbonTab::Tools,
                RibbonTab::Manage,
                RibbonTab::View,
            ],
        ),
        (
            DOCUMENT_DRAWING,
            crate::GuiAuthoringContext::OtherDocument,
            false,
            &[
                RibbonTab::PlaceViews,
                RibbonTab::Annotate,
                RibbonTab::Manage,
                RibbonTab::View,
            ],
        ),
        (
            DOCUMENT_PRESENTATION,
            crate::GuiAuthoringContext::OtherDocument,
            false,
            &[RibbonTab::Presentation, RibbonTab::View],
        ),
    ];
    for &(doc_type, authoring, sketch3d, tabs) in contexts {
        let mut req = base_request(doc_type, authoring);
        if sketch3d {
            req.commands.active_spatial_sketch = Some(oblikovati_foundation::DocumentSketchId(1));
        }
        for &tab in tabs {
            engine.ribbon.select_tab(tab);
            for appearance in [
                RibbonAppearance::Normal,
                RibbonAppearance::Compact,
                RibbonAppearance::TextOff,
            ] {
                engine.ribbon.display.appearance = appearance;
                let frame = engine.frame(&req).unwrap();
                assert!(!frame.draws.batches.is_empty());
            }
        }
    }
    let req = base_request(DOCUMENT_PART, crate::GuiAuthoringContext::Part);
    engine.ribbon.select_tab(RibbonTab::Model);
    for placement in [
        RibbonPlacement::Left,
        RibbonPlacement::Right,
        RibbonPlacement::Top,
    ] {
        engine.ribbon.display.placement = placement;
        for mode in [
            RibbonDisplay::Full,
            RibbonDisplay::PanelButtons,
            RibbonDisplay::PanelTitles,
            RibbonDisplay::Tabs,
        ] {
            engine.ribbon.display.mode = mode;
            let frame = engine.frame(&req).unwrap();
            assert!(!frame.draws.batches.is_empty());
        }
    }
}

/// The band at the top told "Ribbon" also when the ribbon was at a side (#4404).
#[test]
fn the_ribbon_tells_its_own_place_and_tabs() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let request = base_request(DOCUMENT_PART, crate::GuiAuthoringContext::Part);
    engine.ribbon.select_tab(RibbonTab::Model);
    for placement in [
        RibbonPlacement::Top,
        RibbonPlacement::Left,
        RibbonPlacement::Right,
        RibbonPlacement::Floating,
    ] {
        engine.ribbon.display.placement = placement;
        let _ = engine.frame(&request).unwrap();
        let widgets = engine.frame(&request).unwrap().accessible_widgets;
        let named = |role, label: &str| {
            let it = widgets
                .iter()
                .filter(|it| it.role == role && it.label == label);
            it.map(|it| it.bounds).collect::<Vec<_>>()
        };
        let ribbon = named(crate::GuiAccessibleRole::Toolbar, "Ribbon");
        let [[left, top, right, bottom]] = ribbon[..] else {
            panic!("{placement:?}: expected one ribbon, got {ribbon:?}");
        };
        let [[x, y, ..]] = named(crate::GuiAccessibleRole::Tab, "Sketch")[..] else {
            panic!("{placement:?}: expected one Sketch tab");
        };
        assert!(
            left <= x && x < right && top <= y && y < bottom,
            "{placement:?}"
        );
        assert_eq!(
            right - left > bottom - top,
            placement == RibbonPlacement::Top
        );
    }
}

/// A command can have the name of its panel, thus the small button has its own name (#4404).
#[test]
fn a_small_panel_button_tells_its_panel() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let request = base_request(DOCUMENT_PART, crate::GuiAuthoringContext::Part);
    engine.ribbon.select_tab(RibbonTab::Model);
    engine.ribbon.display.placement = RibbonPlacement::Left;
    let _ = engine.frame(&request).unwrap();
    let widgets = engine.frame(&request).unwrap().accessible_widgets;
    let names = widgets.iter().map(|it| &*it.label).collect::<Vec<_>>();
    assert!(names.contains(&"Modify panel"), "got {names:?}");
}

#[test]
fn ribbon_customization_and_application_options_render_headlessly() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut req = base_request(DOCUMENT_PART, crate::GuiAuthoringContext::Part);
    req.commands.marking_menus = Some(Default::default());
    req.commands.part_options = Some(oblikovati_command_core::PartApplicationOptions::default());
    req.commands.sketch_options =
        Some(oblikovati_command_core::SketchApplicationOptions::default());

    engine.ribbon.customization.open(RibbonTab::Model);
    engine.panels.preferences.request();
    engine.command_window_mut().set_open(true);
    engine.panels.history_browser.open();
    engine.panels.selection_filter.open();
    engine.parameter_editor.set_open(true);
    engine.workspace.tool_visibility.history = true;
    engine.workspace.tool_visibility.selection_filter = true;
    engine.workspace.tool_visibility.parameters = true;

    for _ in 0..3 {
        let frame = engine.frame(&req).unwrap();
        assert!(!frame.draws.batches.is_empty());
    }
}

/// `sketch/sketch-preferences` 06: Escape closes the window, and a second Escape is not for it.
#[test]
fn the_application_options_have_a_sketch_page_and_close_once() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut req = base_request(DOCUMENT_PART, crate::GuiAuthoringContext::Part);
    req.commands.sketch_options =
        Some(oblikovati_command_core::SketchApplicationOptions::default());
    engine.panels.preferences.request();
    let _ = engine.frame(&req).unwrap();
    let widgets = engine.frame(&req).unwrap().accessible_widgets;
    let tabs = widgets
        .iter()
        .filter(|it| it.role == crate::GuiAccessibleRole::Tab);
    let tabs: Vec<_> = tabs.map(|it| &*it.label).collect();
    assert!(tabs.contains(&"General"), "tabs: {tabs:?}");
    assert!(tabs.contains(&"Sketch"), "tabs: {tabs:?}");
    assert!(!widgets.iter().any(|it| it.label == "Show Axes"));
    assert!(engine.dismiss_application_options());
    assert!(!engine.dismiss_application_options());
}

#[test]
fn declarative_drawing_panels_build_specs_and_round_trip_command_ids() {
    use crate::DrawingPanelKind as Kind;
    for &kind in crate::DrawingPanelKind::ALL {
        let id = kind.command_id();
        assert_eq!(crate::DrawingPanelKind::from_command_id(id), Some(kind));
        for mode in [
            oblikovati_command_core::ToolLaunchMode::Create,
            oblikovati_command_core::ToolLaunchMode::Edit {
                target_id: oblikovati_foundation::FeatureId::new(1).unwrap(),
            },
        ] {
            let spec = kind.default_panel_spec(mode);
            assert!(!spec.title.is_empty());
            // The drawing slices own the controls of the view panels; the others have none there.
            let has_fallback = kind == Kind::Sheet;
            assert_eq!(!spec.sections.is_empty(), has_fallback, "{kind:?}");
        }
    }
}

/// ImGui draws the tabs of the panels, thus no name told a user where the browser is (#4404).
#[test]
fn the_tabs_of_the_panels_tell_their_name_and_which_one_is_in_front() {
    use crate::application::workspace_layout::panel_tabs::DockPanel;
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = base_request(DOCUMENT_PART, crate::GuiAuthoringContext::Part);
    request.commands.browser = Some(Default::default());
    let _ = engine.frame(&request).unwrap();
    engine.workspace.panels.open_panel(DockPanel::Log);
    for _ in 0..3 {
        let _ = engine.frame(&request).unwrap();
    }
    let widgets = engine.frame(&request).unwrap().accessible_widgets;
    let tab = |name: &str| {
        let is_tab = |it: &&crate::GuiAccessibleWidget| {
            it.role == crate::GuiAccessibleRole::Tab && it.label == name
        };
        let found: Vec<_> = widgets.iter().filter(is_tab).collect();
        assert_eq!(found.len(), 1, "{name}: expected one tab, got {found:?}");
        (found[0].checked, found[0].bounds)
    };
    let [(model, left), (log, right)] = ["Model", "Log"].map(tab);
    assert_eq!([model, log], [Some(false), Some(true)]);
    assert!(left[2] <= right[0] + 1., "{left:?} {right:?}");
}
