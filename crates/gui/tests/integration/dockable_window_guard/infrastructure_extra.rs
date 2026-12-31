// SPDX-License-Identifier: GPL-2.0-only
//! Additional reviewed transient modals, pickers, and mini-toolbars for Sketch3D, Sketch2D, and loading overlays.
pub(super) const INFRASTRUCTURE_EXTRA: &[(&str, &str)] = &[
    (
        "application/model-browser/geometry_properties.rs",
        "modal:WARNING_TITLE",
    ),
    // 3D Sketch transient pickers, toolbars, and error modals.
    // Document-loading progress modal and backdrop (#4217).
    ("loading_modal.rs", "##document_loading_backdrop"),
    ("loading_modal.rs", "<unknown>"),
    // 2D Sketch transient modals, pickers, diagnostics, and mini-toolbars.
    ("sketch_delete.rs", "modal:DELETE_SKETCH_TITLE"),
    // Compact non-modal viewport display overlay bar for surfacing HUD toggles (#4248, #4260).
    // The open drawing sheet fills the view, or a window of the desktop that has only the sheet.
    (
        "application/document-creation/workspaces.rs",
        "SHEET_WINDOW",
    ),
    ("declarative/detached_drawing.rs", "##detached-drawing"),
    // Cards and notices at a fixed place of the view, without a title bar (#4389, #4411).
    ("declarative/viewport_legends.rs", "<dynamic>"),
    // The bar with the feature and its source sketch (feature-properties:156, #4405).
    ("declarative/source_breadcrumb.rs", "BAR"),
    ("declarative/addin_panels/mini_toolbar.rs", "<dynamic>"),
    ("declarative/addin_panels/notices.rs", "name"),
    // An add-in pane is a fixed tab of the browser column; the add-in closes it, not the user.
    ("declarative/addin_panels/browser_pane.rs", "<unknown>"),
    // The modal dialog of an add-in; the second call closes the one before it.
    ("declarative/addin_panels/front_modal.rs", "modal:<unknown>"),
    ("declarative/addin_panels/front_modal.rs", "modal:old"),
    // The list of items below the pointer closes after one choice.
    ("declarative/select_other.rs", "WINDOW"),
    // The pages of Sketch Doctor wait for one answer. They stand at the left border, because the
    // user must see the marked curves (#4430).
    (
        "declarative/operation_dialogs/sketch_doctor.rs",
        "modal:title",
    ),
    // The message about a refused value of the Geometry-Text window (#4430).
    (
        "declarative/operation_dialogs/format_text/path_text/follow_fields.rs",
        "modal:NOTICE",
    ),
    // The file window of a sketch image waits for one answer. The properties stay in front until
    // the user accepts them, because each of their controls changes the image (#4430).
    (
        "declarative/operation_dialogs/file_chooser.rs",
        "modal:self.title",
    ),
    (
        "declarative/operation_dialogs/sketch_image/properties.rs",
        "modal:WINDOW",
    ),
    // The windows of an import wait for one answer before the sketch changes (#4430).
    (
        "declarative/operation_dialogs/sketch_import/mod.rs",
        "modal:REFUSED",
    ),
    (
        "declarative/operation_dialogs/sketch_import/point_options.rs",
        "modal:WINDOW",
    ),
    (
        "declarative/operation_dialogs/sketch_import/drawing_options.rs",
        "modal:WINDOW",
    ),
    // The question about unapplied changes and the picture chooser wait for one answer (#4429).
    (
        "declarative/operation_dialogs/appearance/picture_chooser.rs",
        "modal:WINDOW",
    ),
    (
        "declarative/operation_dialogs/appearance/question.rs",
        "modal:QUESTION",
    ),
    // The new name of an appearance waits for OK or Cancel.
    (
        "declarative/operation_dialogs/appearance/rename.rs",
        "modal:TITLE",
    ),
    // Questions, warnings, and choosers of the assembly wait for one answer (#4433).
    (
        "declarative/operation_dialogs/component_creation/location_chooser.rs",
        "modal:WINDOW",
    ),
    (
        "declarative/operation_dialogs/component_creation/mod.rs",
        "modal:NAME_MESSAGE",
    ),
    (
        "declarative/operation_dialogs/component_creation/template_browser.rs",
        "modal:WINDOW",
    ),
    (
        "declarative/operation_dialogs/place_component.rs",
        "modal:WINDOW",
    ),
    // A message that the user confirms before the work goes on.
    (
        "declarative/operation_dialogs/sheet_notice.rs",
        "modal:title",
    ),
    (
        "declarative/operation_dialogs/close_loop_notice.rs",
        "modal:TITLE",
    ),
    (
        "declarative/operation_dialogs/suppression_notice.rs",
        "modal:TITLE",
    ),
    (
        "declarative/operation_dialogs/relationship_window/conflict.rs",
        "WARNING",
    ),
    (
        "declarative/operation_dialogs/relationship_window/joint.rs",
        "QUESTION",
    ),
    // The dialogs of the Bill of Materials and of the Table Editor wait for OK or Cancel.
    (
        "declarative/operation_dialogs/modal_frame.rs",
        "modal:self.title",
    ),
    // This one opens no dialog: it closes the dialog that the host took back.
    (
        "declarative/operation_dialogs/modal_frame.rs",
        "modal:title",
    ),
    // Edit Dimension and Modify Joint are one small prompt for the values of one relationship.
    (
        "declarative/operation_dialogs/motion_windows/mod.rs",
        "title",
    ),
    // The question of Dimension Properties about changes that the user did not apply.
    (
        "declarative/operation_dialogs/dimension_properties/mod.rs",
        "modal:CHANGE",
    ),
    // The frame of one document in Arrange and Tile, not a tool (#4422).
    ("declarative/window_tiles/mod.rs", "name"),
    // Curvature Settings, the question of Simplify, and the name of a new style need an answer.
    (
        "declarative/operation_dialogs/curvature_settings.rs",
        "modal:TITLE",
    ),
    (
        "declarative/operation_dialogs/spline_tension.rs",
        "modal:TITLE",
    ),
    (
        "declarative/operation_dialogs/simplify_window/mod.rs",
        "modal:Simplify",
    ),
    (
        "declarative/operation_dialogs/style_editor.rs",
        "modal:NEW_STYLE",
    ),
    // A panel stays behind the warning about a value that is not possible.
    ("declarative/property_panel/left_field.rs", "modal:title"),
];
