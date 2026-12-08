// SPDX-License-Identifier: GPL-2.0-only
//! Additional reviewed transient modals, pickers, and mini-toolbars for Sketch3D, Sketch2D, and loading overlays.
pub(super) const INFRASTRUCTURE_EXTRA: &[(&str, &str)] = &[
    (
        "application/model-browser/geometry_properties.rs",
        "modal:WARNING_TITLE",
    ),
    // 3D Sketch transient pickers, toolbars, and error modals.
    (
        "helical_curve_dialog/curve_on_face_ui.rs",
        "modal:CURVE_ON_FACE_ERROR_TITLE",
    ),
    (
        "helical_curve_dialog/equation_curve_ui.rs",
        "EQUATION_TOOLBAR_WINDOW",
    ),
    (
        "helical_curve_dialog/include_geometry_ui.rs",
        "##spatial-include-plus",
    ),
    (
        "helical_curve_dialog/intersection_curve_ui.rs",
        "INTERSECTION_CURVE_DIALOG_TITLE",
    ),
    (
        "helical_curve_dialog/intersection_curve_ui.rs",
        "modal:INTERSECTION_CURVE_ERROR_TITLE",
    ),
    (
        "helical_curve_dialog/project_to_surface_ui.rs",
        "PROJECT_TO_SURFACE_WINDOW",
    ),
    (
        "helical_curve_dialog/silhouette_ui.rs",
        "SILHOUETTE_DIALOG_TITLE",
    ),
    (
        "helical_curve_dialog/silhouette_ui.rs",
        "modal:SILHOUETTE_ERROR_TITLE",
    ),
    ("helical_curve_dialog/spline_ui.rs", "COMPLETE_WINDOW"),
    (
        "helical_curve_dialog/transform_ui.rs",
        "TRANSFORM_INLINE_WINDOW",
    ),
    (
        "helical_curve_dialog/transform_ui.rs",
        "TRANSFORM_TOOLBAR_WINDOW",
    ),
    // Document-loading progress modal and backdrop (#4217).
    ("loading_modal.rs", "##document_loading_backdrop"),
    ("loading_modal.rs", "<unknown>"),
    // 2D Sketch transient modals, pickers, diagnostics, and mini-toolbars.
    ("sketch/acad_import/dialog.rs", "modal:OPTIONS_DIALOG_TITLE"),
    (
        "sketch/circular_pattern_tool.rs",
        "modal:RANGE_WARNING_POPUP",
    ),
    ("sketch/create_block.rs", "Create Block Failure"),
    ("sketch/equation_curve.rs", "Equation Curve Warning"),
    ("sketch/equation_curve.rs", "Equation Curve"),
    ("sketch/geometry_text.rs", "NESTED_FORMAT_TITLE"),
    ("sketch/image_dialog.rs", "Insert Image"),
    ("sketch/image_dialog.rs", "Open"),
    ("sketch/image_dialog.rs", "Resolve Link"),
    ("sketch/image_properties.rs", "Color"),
    ("sketch/image_properties.rs", "Image Properties"),
    ("sketch/move_tool.rs", "modal:DIM_RELAX_POPUP"),
    ("sketch/points_import_dialog.rs", "modal:OPTIONS_TITLE"),
    ("sketch/points_import_dialog.rs", "modal:PICKER_TITLE"),
    ("sketch/points_import_dialog.rs", "modal:WARNING_TITLE"),
    ("sketch/project_dwg.rs", "PROJECT_DWG_MINI_TOOLBAR_TITLE"),
    ("sketch/project_geometry.rs", "<unknown>"),
    ("sketch/project_to_3d.rs", "PROJECT_TO_3D_DIALOG_TITLE"),
    (
        "sketch/rectangular_pattern/controls.rs",
        "##pattern-boundary-ctx",
    ),
    (
        "sketch/rectangular_pattern/controls.rs",
        "RANGE_WARNING_TITLE",
    ),
    ("sketch/sketch_doctor/panel.rs", "Close Loop"),
    ("sketch/sketch_doctor/panel.rs", "Diagnose Sketch"),
    (
        "sketch/sketch_doctor/panel.rs",
        "Return To Sketch Environment",
    ),
    ("sketch/spline_cv.rs", "##insert-vertex-chooser"),
    ("sketch/spline_cv.rs", "CLOSE_LOOP_MODAL"),
    ("sketch/spline_cv.rs", "Geometry Properties"),
    ("sketch/text_box_controls.rs", "modal:FILL_COLOR_TITLE"),
    ("sketch_delete.rs", "modal:DELETE_SKETCH_TITLE"),
    (
        "sketch_geometry_format/line_type_dialogs.rs",
        "BROWSE_TITLE",
    ),
    ("sketch_geometry_format/line_type_dialogs.rs", "LOAD_TITLE"),
    (
        "sketch_geometry_format/line_type_dialogs.rs",
        "SELECT_TITLE",
    ),
    // Compact non-modal viewport display overlay bar for surfacing HUD toggles (#4248, #4260).
    (
        "surfacing_viewport_bar.rs",
        "##surfacing-viewport-display-bar",
    ),
    // Declarative M50 desktop shell fixed chrome regions and transient Customize dialog (#4273).
    ("declarative/desktop_shell.rs", "##declarative-status-bar"),
    ("declarative/desktop_shell.rs", "##declarative-top-chrome"),
    (
        "declarative/desktop_shell.rs",
        "##declarative-workspace-host",
    ),
    ("declarative/desktop_shell.rs", "Customize Commands"),
    // Consolidated shared transient modal helpers.
    (
        "application/document-creation/drawing-sheets/mod.rs",
        "modal:title",
    ),
    ("feature_properties/feature_controls.rs", "modal:title"),
    ("feature_properties/feature_controls.rs", "modal:title"),
    ("feature_properties/feature_controls.rs", "modal:title"),
    ("feature_properties/file_picker.rs", "modal:title"),
    ("feature_properties/part_dialog.rs", "modal:title"),
    ("sketch/constraint_prompts.rs", "modal:popup_title"),
    ("sketch/constraint_prompts.rs", "modal:popup_title"),
    ("sketch/constraint_prompts.rs", "modal:popup_title"),
];
