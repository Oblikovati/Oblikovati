// SPDX-License-Identifier: GPL-2.0-only
//! The states of the application for which the rules of the actions are recorded.

use super::{
    super::{component_copies_tests, component_menu_tests},
    samples::{FEATURE, SKETCH},
};
use crate::view_models::drawing::GuiDrawingGeneralTableDefinition as Table;
use crate::*;
use oblikovati_api::{types, wire};
use oblikovati_command_core::{ColorSchemeRegistry, ThemeLibrary};

pub(super) fn all() -> Vec<GuiCommandState> {
    vec![
        GuiCommandState::default(),
        part(),
        changed(part(), |state| state.transaction_open = true),
        changed(part(), |state| state.documents[0].express = true),
        changed(part(), |state| state.document = Some(2)),
        changed(part(), |state| state.browser = None),
        sketch(),
        changed(sketch(), |state| state.transaction_open = true),
        running_tool(),
        spatial_sketch(),
        assembly(),
        changed(assembly(), |state| state.transaction_open = true),
        drawing(),
        changed(drawing(), |state| state.drawing_updates_deferred = true),
    ]
}

fn changed(
    mut state: GuiCommandState,
    change: impl FnOnce(&mut GuiCommandState),
) -> GuiCommandState {
    change(&mut state);
    state
}

/// A document with everything that the host can offer in each environment.
fn document(document_type: types::DocumentType) -> GuiCommandState {
    let row = |id| wire::DocumentInfo {
        id,
        visible: true,
        ..Default::default()
    };
    let stored = GuiDocumentStorage {
        // A path without a drive is not absolute on Windows.
        path: Some(
            if cfg!(windows) {
                r"C:\work\one"
            } else {
                "/work/one"
            }
            .into(),
        ),
        unsaved_edits: false,
    };
    let history = wire::TransactionHistory {
        document: 1,
        ..Default::default()
    };
    GuiCommandState {
        document: Some(1),
        document_type: Some(document_type),
        documents: vec![row(1), row(2)],
        document_storage: [(1, stored)].into(),
        undo_label: Some("Edit".into()),
        redo_label: Some("Edit".into()),
        histories: vec![history],
        look_at_available: true,
        ..application()
    }
}

fn application() -> GuiCommandState {
    let mut themes = ThemeLibrary::new(Vec::new(), "Dark").unwrap();
    themes.duplicate("Dark", "Workshop").unwrap();
    let theme = GuiThemeState::from_library(&themes)
        .with_custom_save_available(true)
        .with_lifecycle_available(true, true);
    let schemes = ColorSchemeRegistry::default();
    GuiCommandState {
        theme: Some(theme),
        color_scheme: Some(GuiColorSchemeState::from_registry(&schemes).unwrap()),
        ui_scale: Some(Default::default()),
        sketch_options: Some(Default::default()),
        part_options: Some(Default::default()),
        ..Default::default()
    }
}

fn part() -> GuiCommandState {
    GuiCommandState {
        authoring: GuiAuthoringContext::Part,
        browser: Some(browser()),
        document_sketch_settings: Some(Default::default()),
        extrude_available: true,
        appearance: Some(Default::default()),
        material_editor: Some(Default::default()),
        ..document(types::DOCUMENT_PART)
    }
}

fn browser() -> GuiModelBrowser {
    GuiModelBrowser {
        features: vec![GuiBrowserFeature {
            id: FEATURE,
            name: "Extrusion1".into(),
            suppressed: false,
            extended: None,
            kind: "Extrusion",
            perf_summary: None,
        }],
        sketches: vec![GuiBrowserSketch {
            id: SKETCH,
            inspection: Ok(Default::default()),
            name: "Sketch1".into(),
            visible: true,
            consumed_by: None,
            line_style: Default::default(),
            dimensions_shown: false,
        }],
        ..Default::default()
    }
}

/// An open sketch without a running tool.
fn sketch() -> GuiCommandState {
    GuiCommandState {
        authoring: GuiAuthoringContext::Sketch,
        active_sketch: Some(SKETCH),
        sketch_at_ready: true,
        sketch_format_available: true,
        sketch_delete_available: true,
        sketch_inference_scope: Some(Default::default()),
        dimension_properties: Some(Default::default()),
        ..part()
    }
}

fn running_tool() -> GuiCommandState {
    let mut state = GuiCommandState {
        sketch_at_ready: false,
        dimension_tool_active: true,
        dimension_properties: None,
        ..sketch()
    };
    state.sketch_formats.construction = true;
    state
}

fn spatial_sketch() -> GuiCommandState {
    GuiCommandState {
        active_spatial_sketch: Some(SKETCH),
        ..part()
    }
}

/// An assembly whose windows are all open. Real sessions have one of them at a time.
fn assembly() -> GuiCommandState {
    GuiCommandState {
        authoring: GuiAuthoringContext::OtherDocument,
        in_place_returns: GuiInPlaceReturns {
            parent: true,
            top: false,
        },
        component_creation: Some(Default::default()),
        relationship_window: Some(Default::default()),
        motion_window: Some(GuiMotionWindow::Drive(Default::default())),
        conflict_analysis: Some(Default::default()),
        bill_window: Some(Default::default()),
        pattern_window: Some(Default::default()),
        copy_window: Some(component_copies_tests::window(GuiCopyKind::Copy)),
        component_properties: Some(component_menu_tests::properties(false)),
        simplify_needs_file: true,
        ..document(types::DOCUMENT_ASSEMBLY)
    }
}

fn drawing() -> GuiCommandState {
    let mut state = GuiCommandState {
        authoring: GuiAuthoringContext::OtherDocument,
        style_editor: Some(Default::default()),
        table_editor: Some(GuiTableEditor {
            table: Table::empty("TABLE", [80., 220.], 4, 10).into(),
            folder: String::new(),
        }),
        table_source_folder: Some("/work".into()),
        ..document(types::DOCUMENT_DRAWING)
    };
    state.sheet_tool.styles.can_assign = true;
    state
}
